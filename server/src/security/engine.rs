use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use chrono::{DateTime, Timelike, Utc};
use uuid::Uuid;

use crate::approvals::ApprovalService;
use crate::config::AppConfig;
use crate::database::MongoStore;
use crate::errors::{AgamottoError, AppResult};
use crate::models::{
    Agent, AgentCounts, AgentStatus, AgentStatusSummary, ApprovalCounts, ApprovalRecord,
    ApprovalStatus, AuditCategory, AuditEvent, CreateSessionRequest, CreateSourceRequest,
    DashboardOverview, DecisionAction, DecisionCounts, DecisionRecord, DecisionTimelinePoint,
    EvaluateDecisionRequest, FileDeleteRequest, FileRecord, FileRenameRequest, IntegrationRecord,
    IntegrationStatus, LineageFilter, LineageGraph, LineageNodeType, LineageRelationship,
    OperationType, PolicyRule, RegisterAgentRequest, RegisterIntegrationRequest, RiskLevel,
    SecurityEventCounts, Session, SessionCounts, SessionStatus, SourceRecord, TaintState,
};
use crate::security::audit::AuditService;
use crate::security::blast_radius::BlastRadiusClassifier;
use crate::security::lineage::LineageBuilder;
use crate::security::path_guard::WorkspacePathGuard;
use crate::security::policy_engine::{PolicyEngine, POLICY_CLEAN_HIGH};
use crate::security::redaction::redact_json_value;
use crate::security::source_classifier::SourceClassifier;
use crate::security::taint_tracker::{merge_unique, TaintTracker};
use crate::storage::LocalLedger;
use crate::websocket::EventBroadcaster;

/// Central deterministic security engine orchestrating:
/// - Local authoritative redb ledger
/// - Deterministic blast radius & policy engine
/// - Cross-agent taint propagation & lineage
/// - Atomic human approvals
/// - Tamper-evident append-only audit chain
/// - Live WebSocket event broadcasting
/// - Optional MongoDB Atlas async mirror (never blocks local enforcement)
pub struct SecurityEngine {
    pub config: AppConfig,
    pub ledger: Arc<LocalLedger>,
    pub mongo: Option<Arc<MongoStore>>,
    pub broadcaster: EventBroadcaster,
    pub path_guard: WorkspacePathGuard,
    policy_engine: RwLock<PolicyEngine>,
}

impl SecurityEngine {
    pub fn new(
        config: AppConfig,
        ledger: Arc<LocalLedger>,
        mongo: Option<Arc<MongoStore>>,
        broadcaster: EventBroadcaster,
    ) -> AppResult<Self> {
        let path_guard = WorkspacePathGuard::new(config.allowed_workspaces.clone());
        let policy_engine = PolicyEngine::default_with_version(&config.policy_version);

        // Seed built-in deterministic policy rules into redb if absent.
        for rule in policy_engine.rules() {
            if ledger.get_policy(&rule.policy_id)?.is_none() {
                ledger.upsert_policy(rule)?;
            }
        }

        let engine = Self {
            config,
            ledger,
            mongo,
            broadcaster,
            path_guard,
            policy_engine: RwLock::new(policy_engine),
        };
        Ok(engine)
    }

    pub fn is_healthy(&self) -> bool {
        self.ledger.is_healthy() && self.policy_engine.read().is_ok()
    }

    /// Replaces the in-memory policy rules (primarily used for fail-closed missing-policy tests).
    #[doc(hidden)]
    pub fn set_policy_engine_for_test(&self, engine: PolicyEngine) {
        if let Ok(mut guard) = self.policy_engine.write() {
            *guard = engine;
        }
    }

    // ---- Agents ----
    pub fn register_agent(&self, req: RegisterAgentRequest) -> AppResult<Agent> {
        let name = req.name.trim();
        if name.is_empty() {
            return Err(AgamottoError::Validation(
                "Agent name cannot be empty".into(),
            ));
        }
        let workspace_id = WorkspacePathGuard::validate_workspace_id(&req.workspace_id)?;
        let now = Utc::now();
        let agent_id = match req.agent_id {
            Some(ref id) if !id.trim().is_empty() => validate_id("agent_id", id)?,
            _ => format!("agt_{}", Uuid::new_v4().simple()),
        };

        let existing = self.ledger.get_agent(&agent_id)?;
        let registered_at = existing.as_ref().map(|a| a.registered_at).unwrap_or(now);

        let agent = Agent {
            agent_id: agent_id.clone(),
            name: name.to_string(),
            agent_type: req.agent_type,
            version: req.version,
            workspace_id: workspace_id.clone(),
            status: AgentStatus::Active,
            capabilities: req.capabilities,
            registered_at,
            last_seen_at: now,
        };

        self.ledger.upsert_agent(&agent)?;
        AuditService::record(
            &self.ledger,
            AuditCategory::Agent,
            "agent.connected",
            Some(agent.agent_id.clone()),
            None,
            Some(workspace_id),
            None,
            None,
            None,
            &self.config.policy_version,
            vec![],
            format!("Agent '{}' ({:?}) registered", agent.name, agent.agent_type),
            serde_json::json!({ "agent_type": agent.agent_type, "name": agent.name }),
        )?;

        self.broadcaster.emit(
            "agent.connected",
            serde_json::to_value(&agent).unwrap_or_default(),
        );
        Ok(agent)
    }

    pub fn ensure_agent_exists(
        &self,
        agent_id: &str,
        workspace_id: &str,
        default_type: crate::models::AgentType,
    ) -> AppResult<Agent> {
        if let Some(mut agent) = self.ledger.get_agent(agent_id)? {
            agent.last_seen_at = Utc::now();
            agent.status = AgentStatus::Active;
            self.ledger.upsert_agent(&agent)?;
            return Ok(agent);
        }
        self.register_agent(RegisterAgentRequest {
            agent_id: Some(agent_id.to_string()),
            name: agent_id.to_string(),
            agent_type: default_type,
            version: None,
            workspace_id: workspace_id.to_string(),
            capabilities: vec!["hooks".to_string()],
        })
    }

    // ---- Sessions ----
    pub fn create_session(&self, req: CreateSessionRequest) -> AppResult<Session> {
        let agent_id = validate_id("agent_id", &req.agent_id)?;
        let workspace_id = WorkspacePathGuard::validate_workspace_id(&req.workspace_id)?;

        // Ensure agent exists.
        if self.ledger.get_agent(&agent_id)?.is_none() {
            return Err(AgamottoError::NotFound(format!(
                "Agent '{agent_id}' is not registered"
            )));
        }

        let session_id = match req.session_id {
            Some(ref id) if !id.trim().is_empty() => validate_id("session_id", id)?,
            _ => format!("ses_{}", Uuid::new_v4().simple()),
        };

        if self.ledger.get_session(&session_id)?.is_some() {
            return Err(AgamottoError::Conflict(format!(
                "Session '{session_id}' already exists"
            )));
        }

        let now = Utc::now();
        let session = Session {
            session_id: session_id.clone(),
            agent_id: agent_id.clone(),
            workspace_id: workspace_id.clone(),
            taint_state: TaintState::Clean,
            source_ids: Vec::new(),
            parent_file_ids: Vec::new(),
            status: SessionStatus::Active,
            started_at: now,
            updated_at: now,
            ended_at: None,
        };
        self.ledger.upsert_session(&session)?;

        AuditService::record(
            &self.ledger,
            AuditCategory::Session,
            "session.started",
            Some(agent_id.clone()),
            Some(session_id.clone()),
            Some(workspace_id),
            None,
            None,
            None,
            &self.config.policy_version,
            vec![],
            format!("Session '{session_id}' started for agent '{agent_id}'"),
            serde_json::json!({ "taint_state": session.taint_state }),
        )?;

        self.broadcaster.emit(
            "session.started",
            serde_json::to_value(&session).unwrap_or_default(),
        );
        Ok(session)
    }

    pub fn ensure_session_exists(
        &self,
        agent_id: &str,
        session_id: &str,
        workspace_id: &str,
    ) -> AppResult<Session> {
        if let Some(session) = self.ledger.get_session(session_id)? {
            return Ok(session);
        }
        self.create_session(CreateSessionRequest {
            session_id: Some(session_id.to_string()),
            agent_id: agent_id.to_string(),
            workspace_id: workspace_id.to_string(),
        })
    }

    // ---- Sources ----
    pub fn register_source(&self, req: CreateSourceRequest) -> AppResult<SourceRecord> {
        let source = SourceClassifier::classify_and_build(&req, &self.path_guard)?;

        let mut session = self
            .ledger
            .get_session(&source.session_id)?
            .ok_or_else(|| {
                AgamottoError::NotFound(format!("Session '{}' not found", source.session_id))
            })?;

        self.ledger.upsert_source(&source)?;

        let newly_tainted = TaintTracker::apply_to_session(
            &mut session,
            source.trust_classification,
            std::slice::from_ref(&source.source_id),
            &[],
        );
        self.ledger.upsert_session(&session)?;

        let lineage = LineageBuilder::edge(
            &source.workspace_id,
            &source.source_id,
            LineageNodeType::Source,
            format!("{:?}: {}", source.source_type, source.source_identifier),
            &session.session_id,
            LineageNodeType::Session,
            format!("session:{}", session.session_id),
            LineageRelationship::Ingested,
            source.trust_classification,
            Some(source.agent_id.clone()),
            Some(session.session_id.clone()),
            vec![source.source_id.clone()],
            None,
            serde_json::json!({
                "source_type": source.source_type,
                "source_identifier": source.source_identifier,
                "verified": source.verified,
            }),
        );
        self.ledger.insert_lineage(&lineage)?;

        AuditService::record(
            &self.ledger,
            AuditCategory::Source,
            "source.ingested",
            Some(source.agent_id.clone()),
            Some(source.session_id.clone()),
            Some(source.workspace_id.clone()),
            Some(OperationType::FetchExternalSource),
            None,
            None,
            &self.config.policy_version,
            vec![source.source_id.clone()],
            format!(
                "Source '{}' classified as {:?}",
                source.source_identifier, source.trust_classification
            ),
            serde_json::json!({
                "source_id": source.source_id,
                "source_type": source.source_type,
                "trust_classification": source.trust_classification,
                "verified": source.verified,
            }),
        )?;

        if newly_tainted {
            self.emit_session_tainted(&session, &source.source_id, "Untrusted source ingested");
        }

        Ok(source)
    }

    // ---- Decision Evaluation (Core Deterministic Security Path) ----
    pub fn evaluate_decision(&self, req: EvaluateDecisionRequest) -> AppResult<DecisionRecord> {
        // Fail closed immediately if the local ledger is unavailable.
        if !self.ledger.is_healthy() {
            return Err(AgamottoError::Storage(
                "Local security ledger unavailable; refusing operation (fail-closed)".into(),
            ));
        }

        let workspace_id = WorkspacePathGuard::validate_workspace_id(&req.workspace_id)?;
        let agent_id = validate_id("agent_id", &req.agent_id)?;
        let session_id = validate_id("session_id", &req.session_id)?;

        // Expire any stale pending approvals before evaluating.
        let expired = ApprovalService::expire_overdue(&self.ledger, Utc::now())?;
        for exp in expired {
            self.record_approval_expired(&exp)?;
        }

        // Validate and normalize workspace-relative paths before doing anything else.
        let target_rel = match req.target_resource.as_deref() {
            Some(raw) if !raw.trim().is_empty() => {
                Some(self.path_guard.normalize_relative_path(raw)?)
            }
            _ => None,
        };
        let source_rel = match req.source_resource.as_deref() {
            Some(raw) if !raw.trim().is_empty() => {
                // Only normalize as workspace path if it does not look like an external URL.
                let lower = raw.trim().to_ascii_lowercase();
                if lower.starts_with("http://")
                    || lower.starts_with("https://")
                    || lower.starts_with("github:")
                    || lower.starts_with("ext:")
                {
                    Some(raw.trim().to_string())
                } else {
                    Some(self.path_guard.normalize_relative_path(raw)?)
                }
            }
            _ => None,
        };

        let mut session = self
            .ledger
            .get_session(&session_id)?
            .ok_or_else(|| AgamottoError::NotFound(format!("Session '{session_id}' not found")))?;

        if session.agent_id != agent_id {
            return Err(AgamottoError::Forbidden(
                "Session does not belong to the specified agent".into(),
            ));
        }
        if session.workspace_id != workspace_id {
            return Err(AgamottoError::Forbidden(
                "Session does not belong to the specified workspace".into(),
            ));
        }

        // Collect effective taint & lineage from:
        // 1. Existing session state
        // 2. Any explicitly referenced source IDs
        // 3. Any source file being read/renamed/copied
        // 4. Target file if reading
        let mut effective_taint = session.taint_state;
        let mut source_lineage = session.source_ids.clone();
        let mut parent_file_ids = session.parent_file_ids.clone();
        let mut session_newly_tainted = false;

        // 2. Explicit source IDs
        for sid in &req.source_ids {
            if let Some(src) = self.ledger.get_source(sid)? {
                effective_taint = effective_taint.combine(src.trust_classification);
                source_lineage =
                    merge_unique(&source_lineage, std::slice::from_ref(&src.source_id));
            } else {
                // Unknown source ID fails conservatively to TAINTED.
                effective_taint = TaintState::Tainted;
                source_lineage = merge_unique(&source_lineage, std::slice::from_ref(sid));
            }
        }

        // 2b. External source type provided inline
        if let Some(src_type) = req.source_type {
            let intrinsic = src_type.intrinsic_trust();
            effective_taint = effective_taint.combine(intrinsic);
        }

        // 3. Reading a file propagates taint & provenance into the consuming session!
        let mut read_file_record: Option<FileRecord> = None;
        if req.operation == OperationType::ReadFile {
            let path_opt = target_rel.as_deref().or(source_rel.as_deref());
            if let Some(rel_path) = path_opt {
                if let Some(file) = self.ledger.get_file_by_path(&workspace_id, rel_path)? {
                    if file.taint_state.is_tainted() {
                        effective_taint = TaintState::Tainted;
                        source_lineage = merge_unique(&source_lineage, &file.source_ids);
                        parent_file_ids =
                            merge_unique(&parent_file_ids, std::slice::from_ref(&file.file_id));
                    }
                    read_file_record = Some(file);
                }
            }
        } else if let Some(ref src_path) = source_rel {
            if let Some(file) = self.ledger.get_file_by_path(&workspace_id, src_path)? {
                if file.taint_state.is_tainted() {
                    effective_taint = TaintState::Tainted;
                    source_lineage = merge_unique(&source_lineage, &file.source_ids);
                    parent_file_ids =
                        merge_unique(&parent_file_ids, std::slice::from_ref(&file.file_id));
                }
                read_file_record = Some(file);
            }
        }

        // Deterministic blast-radius classification (never uses an LLM).
        let blast = BlastRadiusClassifier::classify(
            req.operation,
            target_rel.as_deref(),
            source_rel.as_deref(),
            req.command.as_deref(),
            req.destination.as_deref(),
        );

        // Evaluate deterministic policy matrix.
        let policy_outcome = {
            let engine = self.policy_engine.read().map_err(|_| {
                AgamottoError::PolicyUnavailable("Policy engine lock poisoned".into())
            })?;
            engine.evaluate(
                effective_taint,
                blast.blast_radius,
                &blast.reasons,
                source_lineage.len(),
            )?
        };

        let mut final_action = policy_outcome.action;
        let mut final_risk = policy_outcome.risk_level;
        let mut final_explanation = policy_outcome.explanation.clone();
        let mut used_approval_id: Option<String> = None;

        // If the operation requires human approval (CLEAN + HIGH -> ASK):
        // check if caller supplied a valid, unconsumed, matching single-use approval_id.
        if policy_outcome.requires_human_approval {
            if let Some(ref apr_id) = req.approval_id {
                let expected_fp = ApprovalService::compute_fingerprint(
                    &agent_id,
                    &session_id,
                    &workspace_id,
                    req.operation,
                    target_rel.as_deref(),
                    source_rel.as_deref(),
                );
                let consumed = ApprovalService::consume_if_valid(
                    &self.ledger,
                    apr_id,
                    &expected_fp,
                    Utc::now(),
                )?;
                final_action = DecisionAction::Act;
                final_risk = RiskLevel::High;
                final_explanation = format!(
                    "CLEAN + HIGH -> ACT (approved once by '{}' via approval '{}').",
                    consumed.reviewer.unwrap_or_else(|| "unknown".into()),
                    consumed.approval_id
                );
                used_approval_id = Some(consumed.approval_id);
            }
        }

        let decision_id = format!("dec_{}", Uuid::new_v4().simple());
        let now = Utc::now();

        // Create pending human approval record when returning ASK.
        let created_approval = if final_action == DecisionAction::Ask {
            let apr = ApprovalService::create_request(
                &self.ledger,
                decision_id.clone(),
                agent_id.clone(),
                session_id.clone(),
                workspace_id.clone(),
                req.operation,
                target_rel.clone(),
                source_rel.clone(),
                effective_taint,
                blast.blast_radius,
                self.config.approval_ttl_seconds,
            )?;
            used_approval_id = Some(apr.approval_id.clone());
            Some(apr)
        } else {
            None
        };

        let decision = DecisionRecord {
            decision_id: decision_id.clone(),
            action: final_action,
            risk_level: final_risk,
            taint_state: effective_taint,
            blast_radius: blast.blast_radius,
            policy_id: policy_outcome.policy_id,
            policy_version: policy_outcome.policy_version,
            explanation: final_explanation,
            source_lineage: source_lineage.clone(),
            propagate_taint: policy_outcome.propagate_taint,
            agent_id: agent_id.clone(),
            session_id: session_id.clone(),
            workspace_id: workspace_id.clone(),
            operation: req.operation,
            target_resource: target_rel.clone(),
            source_resource: source_rel.clone(),
            approval_id: used_approval_id,
            timestamp: now,
        };
        self.ledger.insert_decision(&decision)?;

        // Update session & file taint lineage ONLY when reading or when ACT is permitted.
        // Never allow a refused operation to masquerade as executed, while still preserving
        // taint acquired by reading tainted inputs!
        if req.operation == OperationType::ReadFile {
            if let Some(ref file) = read_file_record {
                if final_action == DecisionAction::Act || file.taint_state.is_tainted() {
                    if TaintTracker::apply_to_session(
                        &mut session,
                        file.taint_state,
                        &file.source_ids,
                        std::slice::from_ref(&file.file_id),
                    ) {
                        session_newly_tainted = true;
                    }
                    self.ledger.upsert_session(&session)?;

                    let lin = LineageBuilder::edge(
                        &workspace_id,
                        &file.file_id,
                        LineageNodeType::File,
                        &file.relative_path,
                        &session.session_id,
                        LineageNodeType::Session,
                        format!("session:{}", session.session_id),
                        LineageRelationship::Read,
                        file.taint_state,
                        Some(agent_id.clone()),
                        Some(session_id.clone()),
                        file.source_ids.clone(),
                        Some(file.file_id.clone()),
                        serde_json::json!({ "decision_id": decision_id }),
                    );
                    self.ledger.insert_lineage(&lin)?;
                }
            } else if effective_taint.is_tainted() {
                if TaintTracker::apply_to_session(
                    &mut session,
                    effective_taint,
                    &source_lineage,
                    &[],
                ) {
                    session_newly_tainted = true;
                }
                self.ledger.upsert_session(&session)?;
            }
        } else if final_action == DecisionAction::Act {
            if matches!(
                req.operation,
                OperationType::WriteFile | OperationType::EditFile
            ) {
                if let Some(ref rel_path) = target_rel {
                    let existing = self.ledger.get_file_by_path(&workspace_id, rel_path)?;
                    let relationship = if existing.is_some() {
                        LineageRelationship::Modified
                    } else {
                        LineageRelationship::Wrote
                    };
                    let (updated_file, file_newly_tainted) = TaintTracker::propagate_to_file(
                        existing,
                        &workspace_id,
                        rel_path,
                        &session,
                        &parent_file_ids,
                        &source_lineage,
                    );
                    self.ledger.upsert_file(&updated_file)?;

                    let lin = LineageBuilder::edge(
                        &workspace_id,
                        &session.session_id,
                        LineageNodeType::Session,
                        format!("session:{}", session.session_id),
                        &updated_file.file_id,
                        LineageNodeType::File,
                        &updated_file.relative_path,
                        relationship,
                        updated_file.taint_state,
                        Some(agent_id.clone()),
                        Some(session_id.clone()),
                        updated_file.source_ids.clone(),
                        Some(updated_file.file_id.clone()),
                        serde_json::json!({
                            "decision_id": decision_id,
                            "revision": updated_file.revision,
                        }),
                    );
                    self.ledger.insert_lineage(&lin)?;

                    if file_newly_tainted {
                        AuditService::record(
                            &self.ledger,
                            AuditCategory::Taint,
                            "file.tainted",
                            Some(agent_id.clone()),
                            Some(session_id.clone()),
                            Some(workspace_id.clone()),
                            Some(req.operation),
                            Some(final_action),
                            Some(decision_id.clone()),
                            &self.config.policy_version,
                            updated_file.source_ids.clone(),
                            format!(
                                "File '{}' inherited TAINTED lineage from session '{}'",
                                updated_file.relative_path, session_id
                            ),
                            serde_json::json!({
                                "file_id": updated_file.file_id,
                                "relative_path": updated_file.relative_path,
                                "revision": updated_file.revision,
                            }),
                        )?;
                        self.broadcaster.emit(
                            "file.tainted",
                            serde_json::to_value(&updated_file).unwrap_or_default(),
                        );
                    }
                }
            } else if req.operation == OperationType::RenameFile {
                if let (Some(from_path), Some(to_path)) =
                    (source_rel.as_deref(), target_rel.as_deref())
                {
                    let _ = self.apply_file_rename_internal(
                        &workspace_id,
                        &agent_id,
                        &session_id,
                        from_path,
                        to_path,
                    );
                }
            } else if req.operation == OperationType::DeleteFile {
                if let Some(ref rel_path) = target_rel {
                    let _ = self.apply_file_delete_internal(
                        &workspace_id,
                        &agent_id,
                        &session_id,
                        rel_path,
                    );
                }
            }
        }

        // Record decision node edge in lineage graph for traceability.
        let decision_parent = target_rel
            .as_deref()
            .and_then(|p| {
                self.ledger
                    .get_file_by_path(&workspace_id, p)
                    .ok()
                    .flatten()
            })
            .map(|f| (f.file_id, LineageNodeType::File, f.relative_path))
            .unwrap_or_else(|| {
                (
                    session_id.clone(),
                    LineageNodeType::Session,
                    format!("session:{session_id}"),
                )
            });

        let dec_edge = LineageBuilder::edge(
            &workspace_id,
            decision_parent.0,
            decision_parent.1,
            decision_parent.2,
            &decision_id,
            LineageNodeType::Decision,
            format!("{:?}: {:?}", decision.action, decision.operation),
            LineageRelationship::Decided,
            decision.taint_state,
            Some(agent_id.clone()),
            Some(session_id.clone()),
            decision.source_lineage.clone(),
            None,
            serde_json::json!({
                "action": decision.action,
                "risk_level": decision.risk_level,
                "blast_radius": decision.blast_radius,
            }),
        );
        self.ledger.insert_lineage(&dec_edge)?;

        // Update agent last_seen_at timestamp.
        if let Some(mut agent) = self.ledger.get_agent(&agent_id)? {
            agent.last_seen_at = now;
            agent.status = AgentStatus::Active;
            self.ledger.upsert_agent(&agent)?;
        }

        // Append tamper-evident audit record (redacted metadata).
        let sanitized_meta = redact_json_value(&serde_json::json!({
            "target_resource": decision.target_resource,
            "source_resource": decision.source_resource,
            "blast_radius": decision.blast_radius,
            "taint_state": decision.taint_state,
            "risk_level": decision.risk_level,
            "policy_id": decision.policy_id,
            "caller_metadata": req.metadata,
        }));

        AuditService::record(
            &self.ledger,
            if final_action == DecisionAction::Refuse {
                AuditCategory::Security
            } else {
                AuditCategory::Decision
            },
            match final_action {
                DecisionAction::Refuse => "security.operation.refused",
                DecisionAction::Ask => "security.approval.requested",
                DecisionAction::Act => "security.decision.created",
            },
            Some(agent_id.clone()),
            Some(session_id.clone()),
            Some(workspace_id),
            Some(req.operation),
            Some(final_action),
            Some(decision_id.clone()),
            &self.config.policy_version,
            decision.source_lineage.clone(),
            decision.explanation.clone(),
            sanitized_meta,
        )?;

        if session_newly_tainted {
            let reason = if let Some(ref f) = read_file_record {
                format!("Read tainted file '{}'", f.relative_path)
            } else {
                "Inherited taint during operation evaluation".to_string()
            };
            self.emit_session_tainted(
                &session,
                source_lineage
                    .first()
                    .map(String::as_str)
                    .unwrap_or("unknown"),
                &reason,
            );
        }

        // Broadcast WebSocket events.
        self.broadcaster.emit(
            "security.decision.created",
            serde_json::to_value(&decision).unwrap_or_default(),
        );
        if final_action == DecisionAction::Refuse {
            self.broadcaster.emit(
                "security.operation.refused",
                serde_json::to_value(&decision).unwrap_or_default(),
            );
        }
        if let Some(apr) = created_approval {
            self.broadcaster.emit(
                "approval.requested",
                serde_json::to_value(&apr).unwrap_or_default(),
            );
        }

        Ok(decision)
    }

    // ---- File rename & delete lineage helpers ----
    pub fn rename_file(&self, req: FileRenameRequest) -> AppResult<FileRecord> {
        let workspace_id = WorkspacePathGuard::validate_workspace_id(&req.workspace_id)?;
        let from_rel = self.path_guard.normalize_relative_path(&req.from_path)?;
        let to_rel = self.path_guard.normalize_relative_path(&req.to_path)?;
        self.apply_file_rename_internal(
            &workspace_id,
            &req.agent_id,
            &req.session_id,
            &from_rel,
            &to_rel,
        )
    }

    fn apply_file_rename_internal(
        &self,
        workspace_id: &str,
        agent_id: &str,
        session_id: &str,
        from_rel: &str,
        to_rel: &str,
    ) -> AppResult<FileRecord> {
        let old_file = self
            .ledger
            .get_file_by_path(workspace_id, from_rel)?
            .ok_or_else(|| {
                AgamottoError::NotFound(format!("Source file '{from_rel}' not found in ledger"))
            })?;
        let existing_dest = self.ledger.get_file_by_path(workspace_id, to_rel)?;
        let (updated_old, new_file) = TaintTracker::apply_rename(
            old_file,
            existing_dest,
            workspace_id,
            to_rel,
            agent_id,
            session_id,
        );
        self.ledger.upsert_file(&updated_old)?;
        self.ledger.upsert_file(&new_file)?;

        let lin = LineageBuilder::edge(
            workspace_id,
            &updated_old.file_id,
            LineageNodeType::File,
            &updated_old.relative_path,
            &new_file.file_id,
            LineageNodeType::File,
            &new_file.relative_path,
            LineageRelationship::RenamedTo,
            new_file.taint_state,
            Some(agent_id.to_string()),
            Some(session_id.to_string()),
            new_file.source_ids.clone(),
            Some(new_file.file_id.clone()),
            serde_json::json!({ "from": from_rel, "to": to_rel }),
        );
        self.ledger.insert_lineage(&lin)?;

        AuditService::record(
            &self.ledger,
            AuditCategory::Lineage,
            "file.renamed",
            Some(agent_id.to_string()),
            Some(session_id.to_string()),
            Some(workspace_id.to_string()),
            Some(OperationType::RenameFile),
            None,
            None,
            &self.config.policy_version,
            new_file.source_ids.clone(),
            format!("File renamed '{from_rel}' -> '{to_rel}' (lineage & taint preserved)"),
            serde_json::json!({
                "old_file_id": updated_old.file_id,
                "new_file_id": new_file.file_id,
                "taint_state": new_file.taint_state,
            }),
        )?;

        Ok(new_file)
    }

    pub fn delete_file(&self, req: FileDeleteRequest) -> AppResult<FileRecord> {
        let workspace_id = WorkspacePathGuard::validate_workspace_id(&req.workspace_id)?;
        let rel = self.path_guard.normalize_relative_path(&req.path)?;
        self.apply_file_delete_internal(&workspace_id, &req.agent_id, &req.session_id, &rel)
    }

    fn apply_file_delete_internal(
        &self,
        workspace_id: &str,
        agent_id: &str,
        session_id: &str,
        rel: &str,
    ) -> AppResult<FileRecord> {
        let file = self
            .ledger
            .get_file_by_path(workspace_id, rel)?
            .ok_or_else(|| AgamottoError::NotFound(format!("File '{rel}' not found in ledger")))?;
        let deleted = TaintTracker::apply_delete(file, agent_id, session_id);
        self.ledger.upsert_file(&deleted)?;

        let lin = LineageBuilder::edge(
            workspace_id,
            session_id,
            LineageNodeType::Session,
            format!("session:{session_id}"),
            &deleted.file_id,
            LineageNodeType::File,
            &deleted.relative_path,
            LineageRelationship::Deleted,
            deleted.taint_state,
            Some(agent_id.to_string()),
            Some(session_id.to_string()),
            deleted.source_ids.clone(),
            Some(deleted.file_id.clone()),
            serde_json::json!({ "tombstoned": true }),
        );
        self.ledger.insert_lineage(&lin)?;

        Ok(deleted)
    }

    // ---- Approvals ----
    pub fn approve_request(
        &self,
        approval_id: &str,
        reviewer: &str,
        note: Option<String>,
    ) -> AppResult<ApprovalRecord> {
        let record = ApprovalService::approve_once(&self.ledger, approval_id, reviewer, note)?;
        AuditService::record(
            &self.ledger,
            AuditCategory::Approval,
            "approval.approved",
            Some(record.agent_id.clone()),
            Some(record.session_id.clone()),
            Some(record.workspace_id.clone()),
            Some(record.operation),
            Some(DecisionAction::Act),
            Some(record.decision_id.clone()),
            &self.config.policy_version,
            vec![],
            format!(
                "Approval '{}' approved once by '{}'",
                record.approval_id,
                record.reviewer.as_deref().unwrap_or("unknown")
            ),
            serde_json::json!({
                "approval_id": record.approval_id,
                "status": record.status,
                "reviewer": record.reviewer,
            }),
        )?;
        self.broadcaster.emit(
            "approval.resolved",
            serde_json::to_value(&record).unwrap_or_default(),
        );
        Ok(record)
    }

    pub fn reject_request(
        &self,
        approval_id: &str,
        reviewer: &str,
        note: Option<String>,
    ) -> AppResult<ApprovalRecord> {
        let record = ApprovalService::reject(&self.ledger, approval_id, reviewer, note)?;
        AuditService::record(
            &self.ledger,
            AuditCategory::Approval,
            "approval.rejected",
            Some(record.agent_id.clone()),
            Some(record.session_id.clone()),
            Some(record.workspace_id.clone()),
            Some(record.operation),
            Some(DecisionAction::Refuse),
            Some(record.decision_id.clone()),
            &self.config.policy_version,
            vec![],
            format!(
                "Approval '{}' rejected by '{}'",
                record.approval_id,
                record.reviewer.as_deref().unwrap_or("unknown")
            ),
            serde_json::json!({
                "approval_id": record.approval_id,
                "status": record.status,
                "reviewer": record.reviewer,
            }),
        )?;
        self.broadcaster.emit(
            "approval.resolved",
            serde_json::to_value(&record).unwrap_or_default(),
        );
        Ok(record)
    }

    fn record_approval_expired(&self, record: &ApprovalRecord) -> AppResult<()> {
        AuditService::record(
            &self.ledger,
            AuditCategory::Approval,
            "approval.expired",
            Some(record.agent_id.clone()),
            Some(record.session_id.clone()),
            Some(record.workspace_id.clone()),
            Some(record.operation),
            Some(DecisionAction::Refuse),
            Some(record.decision_id.clone()),
            &self.config.policy_version,
            vec![],
            format!(
                "Approval '{}' expired without response; defaulting to REFUSE",
                record.approval_id
            ),
            serde_json::json!({ "approval_id": record.approval_id }),
        )?;
        self.broadcaster.emit(
            "approval.resolved",
            serde_json::to_value(record).unwrap_or_default(),
        );
        Ok(())
    }

    // ---- Integrations ----
    pub fn register_integration(
        &self,
        req: RegisterIntegrationRequest,
    ) -> AppResult<IntegrationRecord> {
        let workspace_id = WorkspacePathGuard::validate_workspace_id(&req.workspace_id)?;
        let integration_id = match req.integration_id {
            Some(ref id) if !id.trim().is_empty() => validate_id("integration_id", id)?,
            _ => format!("int_{}", Uuid::new_v4().simple()),
        };

        let (hook_mechanism, default_events, default_ops, default_limits, guarantees) =
            match req.agent_type {
                crate::models::AgentType::ClaudeCode => (
                    "Claude Code settings.json PreToolUse / PostToolUse command hook".to_string(),
                    vec!["PreToolUse".into(), "PostToolUse".into(), "SessionStart".into()],
                    vec![
                        "Read".into(),
                        "Write".into(),
                        "Edit".into(),
                        "MultiEdit".into(),
                        "Bash".into(),
                        "WebFetch".into(),
                    ],
                    vec![
                        "Only intercepts tools executed through Claude Code's hook lifecycle; does not provide kernel/OS-level syscall interception.".into(),
                        "Processes spawned directly outside Claude Code are out of scope.".into(),
                    ],
                    "Returns exit code 2 + stderr AND permissionDecision='deny' JSON to halt execution before the tool runs.".to_string(),
                ),
                crate::models::AgentType::Antigravity => (
                    "Antigravity .agents/hooks.json PreToolUse / PostToolUse command hook".to_string(),
                    vec![
                        "SessionStart".into(),
                        "PreToolUse".into(),
                        "PostToolUse".into(),
                        "Stop".into(),
                    ],
                    vec![
                        "read_file".into(),
                        "write_file".into(),
                        "edit_file".into(),
                        "run_command".into(),
                        "search_web".into(),
                    ],
                    vec![
                        "User/workspace hooks.json failures (non-zero exit, timeout, invalid JSON) fail open in the Antigravity host; always emit exit 0 with explicit JSON decision='deny'.".into(),
                        "Organization-required PreToolUse hooks remain fail-closed.".into(),
                        "Does not intercept OS processes launched outside Antigravity tool calls.".into(),
                    ],
                    "Returns exit 0 with strict camelCase protojson {'decision': 'deny' | 'ask' | 'allow', 'reason': '...'}.".to_string(),
                ),
                crate::models::AgentType::Custom => (
                    "Agamotto REST /api/v1/hooks/event adapter".to_string(),
                    vec!["PreOperation".into()],
                    vec!["Declared by integration caller".into()],
                    vec!["Enforcement strength depends on caller honoring REFUSE before execution.".into()],
                    "Caller must enforce ACT/ASK/REFUSE synchronously before executing operations.".to_string(),
                ),
            };

        let now = Utc::now();
        let existing = self.ledger.get_integration(&integration_id)?;
        let record = IntegrationRecord {
            integration_id: integration_id.clone(),
            name: req.name.trim().to_string(),
            agent_type: req.agent_type,
            workspace_id: workspace_id.clone(),
            status: IntegrationStatus::Active,
            hook_mechanism,
            supported_events: if req.supported_events.is_empty() {
                default_events
            } else {
                req.supported_events
            },
            supported_operations: if req.supported_operations.is_empty() {
                default_ops
            } else {
                req.supported_operations
            },
            known_limitations: if req.known_limitations.is_empty() {
                default_limits
            } else {
                req.known_limitations
            },
            fail_closed_guarantees: guarantees,
            registered_at: existing.map(|e| e.registered_at).unwrap_or(now),
            updated_at: now,
        };
        self.ledger.upsert_integration(&record)?;

        AuditService::record(
            &self.ledger,
            AuditCategory::Integration,
            "integration.registered",
            None,
            None,
            Some(workspace_id),
            None,
            None,
            None,
            &self.config.policy_version,
            vec![],
            format!(
                "Integration '{}' ({:?}) registered",
                record.name, record.agent_type
            ),
            serde_json::json!({ "integration_id": record.integration_id, "agent_type": record.agent_type }),
        )?;

        Ok(record)
    }

    // ---- Lineage & Dashboard Queries ----
    pub fn get_lineage_graph(&self, filter: &LineageFilter) -> AppResult<LineageGraph> {
        let records = self.ledger.list_lineage()?;
        let filtered = LineageBuilder::filter_records(records, filter);
        Ok(LineageBuilder::to_graph(&filtered))
    }

    pub fn get_file_lineage_graph(&self, file_id: &str) -> AppResult<LineageGraph> {
        if self.ledger.get_file(file_id)?.is_none() {
            return Err(AgamottoError::NotFound(format!(
                "File '{file_id}' not found"
            )));
        }
        let all = self.ledger.list_lineage()?;
        let subgraph = LineageBuilder::subgraph_for_node(&all, file_id);
        Ok(LineageBuilder::to_graph(&subgraph))
    }

    pub fn get_dashboard_overview(&self) -> AppResult<DashboardOverview> {
        let _ = ApprovalService::expire_overdue(&self.ledger, Utc::now());

        let agents = self.ledger.list_agents()?;
        let sessions = self.ledger.list_sessions()?;
        let decisions = self.ledger.list_decisions()?;
        let approvals = self.ledger.list_approvals()?;
        let mut audit_events = self.ledger.list_audit_events_ascending()?;
        audit_events.reverse();

        let active_agents = agents
            .iter()
            .filter(|a| a.status == AgentStatus::Active)
            .count() as u64;
        let clean_sessions = sessions
            .iter()
            .filter(|s| s.taint_state == TaintState::Clean)
            .count() as u64;
        let tainted_sessions = sessions
            .iter()
            .filter(|s| s.taint_state == TaintState::Tainted)
            .count() as u64;

        let mut act = 0u64;
        let mut ask = 0u64;
        let mut refuse = 0u64;
        let mut buckets: BTreeMap<String, (u64, u64, u64)> = BTreeMap::new();

        for d in &decisions {
            let bucket = format_hour_bucket(d.timestamp);
            let entry = buckets.entry(bucket).or_insert((0, 0, 0));
            match d.action {
                DecisionAction::Act => {
                    act += 1;
                    entry.0 += 1;
                }
                DecisionAction::Ask => {
                    ask += 1;
                    entry.1 += 1;
                }
                DecisionAction::Refuse => {
                    refuse += 1;
                    entry.2 += 1;
                }
            }
        }

        let pending_approvals = approvals
            .iter()
            .filter(|a| a.status == ApprovalStatus::Pending)
            .count() as u64;

        let blocked_events = audit_events
            .iter()
            .filter(|e| e.decision_action == Some(DecisionAction::Refuse))
            .count() as u64;

        let decision_timeline = buckets
            .into_iter()
            .map(|(bucket, (a, k, r))| DecisionTimelinePoint {
                bucket,
                act: a,
                ask: k,
                refuse: r,
            })
            .collect();

        let agent_status = agents
            .iter()
            .map(|a| AgentStatusSummary {
                agent_id: a.agent_id.clone(),
                name: a.name.clone(),
                agent_type: a.agent_type,
                status: a.status,
                workspace_id: a.workspace_id.clone(),
                last_seen_at: a.last_seen_at,
            })
            .collect();

        let recent_events: Vec<AuditEvent> = audit_events.iter().take(15).cloned().collect();

        Ok(DashboardOverview {
            agents: AgentCounts {
                total: agents.len() as u64,
                active: active_agents,
            },
            sessions: SessionCounts {
                total: sessions.len() as u64,
                clean: clean_sessions,
                tainted: tainted_sessions,
            },
            decisions: DecisionCounts { act, ask, refuse },
            approvals: ApprovalCounts {
                pending: pending_approvals,
            },
            security_events: SecurityEventCounts {
                total: audit_events.len() as u64,
                blocked: blocked_events,
            },
            recent_events,
            decision_timeline,
            agent_status,
        })
    }

    pub fn list_policies(&self) -> AppResult<Vec<PolicyRule>> {
        self.ledger.list_policies()
    }

    pub fn get_policy(&self, id: &str) -> AppResult<Option<PolicyRule>> {
        self.ledger.get_policy(id)
    }

    /// Reference helper for constructing the default policy IDs.
    pub fn default_ask_policy_id() -> &'static str {
        POLICY_CLEAN_HIGH
    }

    fn emit_session_tainted(&self, session: &Session, source_id: &str, reason: &str) {
        let _ = AuditService::record(
            &self.ledger,
            AuditCategory::Taint,
            "session.tainted",
            Some(session.agent_id.clone()),
            Some(session.session_id.clone()),
            Some(session.workspace_id.clone()),
            None,
            None,
            None,
            &self.config.policy_version,
            session.source_ids.clone(),
            format!("Session '{}' became TAINTED: {reason}", session.session_id),
            serde_json::json!({ "source_id": source_id, "reason": reason }),
        );
        self.broadcaster.emit(
            "session.tainted",
            serde_json::to_value(session).unwrap_or_default(),
        );
    }
}

fn validate_id(field: &str, raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AgamottoError::Validation(format!(
            "{field} cannot be empty"
        )));
    }
    if trimmed.len() > 160 {
        return Err(AgamottoError::Validation(format!(
            "{field} exceeds maximum length of 160 characters"
        )));
    }
    if trimmed.contains('\0') {
        return Err(AgamottoError::Validation(format!(
            "{field} contains invalid null byte"
        )));
    }
    Ok(trimmed.to_string())
}

fn format_hour_bucket(dt: DateTime<Utc>) -> String {
    format!(
        "{}-{:02}-{:02}T{:02}:00:00Z",
        dt.format("%Y"),
        dt.format("%m"),
        dt.format("%d"),
        dt.hour()
    )
}
