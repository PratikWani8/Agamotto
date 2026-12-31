use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::{DateTime, Utc};
use redb::{Database, ReadableTable, TableDefinition};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::auth::models::{
    AuthSession, MfaChallenge, PasskeyChallenge, PasskeyCredentialRecord, PasswordResetRecord,
    UserRecord,
};
use crate::errors::{AgamottoError, AppResult};
use crate::models::{
    Agent, ApprovalRecord, ApprovalStatus, AuditCategory, AuditEvent, DecisionAction,
    DecisionRecord, FileRecord, IntegrationRecord, LineageRecord, OperationType, PolicyRule,
    Session, SourceRecord,
};

const AGENTS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("agents");
const SESSIONS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("sessions");
const SOURCES_TABLE: TableDefinition<&str, &str> = TableDefinition::new("sources");
const FILES_TABLE: TableDefinition<&str, &str> = TableDefinition::new("files");
const FILE_PATH_INDEX: TableDefinition<&str, &str> = TableDefinition::new("file_path_index");
const LINEAGE_TABLE: TableDefinition<&str, &str> = TableDefinition::new("lineage");
const DECISIONS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("decisions");
const APPROVALS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("approvals");
const AUDIT_SEQ_TABLE: TableDefinition<u64, &str> = TableDefinition::new("audit_events_by_seq");
const AUDIT_ID_INDEX: TableDefinition<&str, u64> = TableDefinition::new("audit_event_id_index");
const POLICIES_TABLE: TableDefinition<&str, &str> = TableDefinition::new("policies");
const INTEGRATIONS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("integrations");
const SYNC_OUTBOX_TABLE: TableDefinition<&str, &str> = TableDefinition::new("sync_outbox");
const META_TABLE: TableDefinition<&str, &str> = TableDefinition::new("meta");

// Local-only authoritative authentication tables (never sync secret fields to MongoDB).
const AUTH_USERS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("auth_users");
const AUTH_EMAIL_INDEX: TableDefinition<&str, &str> = TableDefinition::new("auth_user_email_index");
const AUTH_SESSIONS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("auth_sessions");
const AUTH_SESSION_TOKEN_INDEX: TableDefinition<&str, &str> =
    TableDefinition::new("auth_session_token_index");
const AUTH_MFA_CHALLENGES_TABLE: TableDefinition<&str, &str> =
    TableDefinition::new("auth_mfa_challenges");
const AUTH_PASSWORD_RESETS_TABLE: TableDefinition<&str, &str> =
    TableDefinition::new("auth_password_resets");
const AUTH_PASSKEYS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("auth_passkeys");
const AUTH_PASSKEY_CHALLENGES_TABLE: TableDefinition<&str, &str> =
    TableDefinition::new("auth_passkey_challenges");

const META_POLICY_VERSION: &str = "policy_version";
const META_AUDIT_LAST_SEQ: &str = "audit_last_sequence";
const META_AUDIT_HEAD_HASH: &str = "audit_head_hash";
const META_SCHEMA_VERSION: &str = "schema_version";
const SCHEMA_VERSION: &str = "1";
pub const GENESIS_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncOutboxEntry {
    pub outbox_key: String,
    pub collection: String,
    pub document_id: String,
    pub payload: serde_json::Value,
    pub enqueued_at: DateTime<Utc>,
}

/// Authoritative local security state stored in embedded redb.
/// All security-critical enforcement reads and writes go through this ledger so
/// Agamotto stays fully functional offline and fails closed on corruption/unavailability.
pub struct LocalLedger {
    db: Database,
    path: PathBuf,
    available: AtomicBool,
}

impl LocalLedger {
    pub fn open(data_dir: &Path, policy_version: &str) -> AppResult<Self> {
        std::fs::create_dir_all(data_dir).map_err(|e| {
            AgamottoError::Storage(format!(
                "Failed to create local data directory '{}': {e}",
                data_dir.display()
            ))
        })?;
        let db_path = data_dir.join("agamotto_ledger.redb");
        let db = Database::create(&db_path).map_err(|e| {
            AgamottoError::Storage(format!(
                "Failed to open redb ledger '{}': {e}",
                db_path.display()
            ))
        })?;

        let ledger = Self {
            db,
            path: db_path,
            available: AtomicBool::new(true),
        };
        ledger.initialize_tables(policy_version)?;
        Ok(ledger)
    }

    fn initialize_tables(&self, policy_version: &str) -> AppResult<()> {
        let write_txn = self
            .db
            .begin_write()
            .map_err(|e| AgamottoError::Storage(format!("begin_write failed: {e}")))?;
        {
            let _ = write_txn.open_table(AGENTS_TABLE).map_err(map_storage)?;
            let _ = write_txn.open_table(SESSIONS_TABLE).map_err(map_storage)?;
            let _ = write_txn.open_table(SOURCES_TABLE).map_err(map_storage)?;
            let _ = write_txn.open_table(FILES_TABLE).map_err(map_storage)?;
            let _ = write_txn.open_table(FILE_PATH_INDEX).map_err(map_storage)?;
            let _ = write_txn.open_table(LINEAGE_TABLE).map_err(map_storage)?;
            let _ = write_txn.open_table(DECISIONS_TABLE).map_err(map_storage)?;
            let _ = write_txn.open_table(APPROVALS_TABLE).map_err(map_storage)?;
            let _ = write_txn.open_table(AUDIT_SEQ_TABLE).map_err(map_storage)?;
            let _ = write_txn.open_table(AUDIT_ID_INDEX).map_err(map_storage)?;
            let _ = write_txn.open_table(POLICIES_TABLE).map_err(map_storage)?;
            let _ = write_txn
                .open_table(INTEGRATIONS_TABLE)
                .map_err(map_storage)?;
            let _ = write_txn
                .open_table(SYNC_OUTBOX_TABLE)
                .map_err(map_storage)?;
            let _ = write_txn
                .open_table(AUTH_USERS_TABLE)
                .map_err(map_storage)?;
            let _ = write_txn
                .open_table(AUTH_EMAIL_INDEX)
                .map_err(map_storage)?;
            let _ = write_txn
                .open_table(AUTH_SESSIONS_TABLE)
                .map_err(map_storage)?;
            let _ = write_txn
                .open_table(AUTH_SESSION_TOKEN_INDEX)
                .map_err(map_storage)?;
            let _ = write_txn
                .open_table(AUTH_MFA_CHALLENGES_TABLE)
                .map_err(map_storage)?;
            let _ = write_txn
                .open_table(AUTH_PASSWORD_RESETS_TABLE)
                .map_err(map_storage)?;
            let _ = write_txn
                .open_table(AUTH_PASSKEYS_TABLE)
                .map_err(map_storage)?;
            let _ = write_txn
                .open_table(AUTH_PASSKEY_CHALLENGES_TABLE)
                .map_err(map_storage)?;
            let mut meta = write_txn.open_table(META_TABLE).map_err(map_storage)?;
            meta.insert(META_POLICY_VERSION, policy_version)
                .map_err(map_storage)?;
            meta.insert(META_SCHEMA_VERSION, SCHEMA_VERSION)
                .map_err(map_storage)?;
            if meta
                .get(META_AUDIT_LAST_SEQ)
                .map_err(map_storage)?
                .is_none()
            {
                meta.insert(META_AUDIT_LAST_SEQ, "0").map_err(map_storage)?;
            }
            if meta
                .get(META_AUDIT_HEAD_HASH)
                .map_err(map_storage)?
                .is_none()
            {
                meta.insert(META_AUDIT_HEAD_HASH, GENESIS_HASH)
                    .map_err(map_storage)?;
            }
        }
        write_txn.commit().map_err(map_storage)?;
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn is_healthy(&self) -> bool {
        if !self.available.load(Ordering::SeqCst) {
            return false;
        }
        self.db.begin_read().is_ok()
    }

    /// Marks the ledger unavailable or available (used by health monitoring & fail-closed tests).
    pub fn set_available(&self, available: bool) {
        self.available.store(available, Ordering::SeqCst);
    }

    fn ensure_available(&self) -> AppResult<()> {
        if !self.available.load(Ordering::SeqCst) {
            return Err(AgamottoError::Storage(
                "Local security ledger marked unavailable".into(),
            ));
        }
        Ok(())
    }

    pub fn policy_version(&self) -> AppResult<String> {
        self.ensure_available()?;
        let txn = self.db.begin_read().map_err(map_storage)?;
        let table = txn.open_table(META_TABLE).map_err(map_storage)?;
        let value = table
            .get(META_POLICY_VERSION)
            .map_err(map_storage)?
            .map(|v| v.value().to_string())
            .ok_or_else(|| AgamottoError::Storage("Missing policy_version in ledger".into()))?;
        Ok(value)
    }

    fn file_index_key(workspace_id: &str, relative_path: &str) -> String {
        format!("{workspace_id}::{relative_path}")
    }

    fn enqueue_outbox(
        outbox: &mut redb::Table<'_, &str, &str>,
        collection: &str,
        document_id: &str,
        payload: serde_json::Value,
    ) -> AppResult<()> {
        let outbox_key = format!("{collection}::{document_id}");
        let entry = SyncOutboxEntry {
            outbox_key: outbox_key.clone(),
            collection: collection.to_string(),
            document_id: document_id.to_string(),
            payload,
            enqueued_at: Utc::now(),
        };
        let encoded = serde_json::to_string(&entry).map_err(map_json)?;
        outbox
            .insert(outbox_key.as_str(), encoded.as_str())
            .map_err(map_storage)?;
        Ok(())
    }

    fn put_with_sync<T: Serialize>(
        &self,
        table_def: TableDefinition<&str, &str>,
        collection: &str,
        id: &str,
        item: &T,
    ) -> AppResult<()> {
        self.ensure_available()?;
        let encoded = serde_json::to_string(item).map_err(map_json)?;
        let payload = serde_json::to_value(item).map_err(map_json)?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        {
            let mut table = txn.open_table(table_def).map_err(map_storage)?;
            table.insert(id, encoded.as_str()).map_err(map_storage)?;
            let mut outbox = txn.open_table(SYNC_OUTBOX_TABLE).map_err(map_storage)?;
            Self::enqueue_outbox(&mut outbox, collection, id, payload)?;
        }
        txn.commit().map_err(map_storage)?;
        Ok(())
    }

    fn get_item<T: for<'de> Deserialize<'de>>(
        &self,
        table_def: TableDefinition<&str, &str>,
        id: &str,
    ) -> AppResult<Option<T>> {
        self.ensure_available()?;
        let txn = self.db.begin_read().map_err(map_storage)?;
        let table = txn.open_table(table_def).map_err(map_storage)?;
        match table.get(id).map_err(map_storage)? {
            Some(v) => Ok(Some(serde_json::from_str(v.value()).map_err(map_json)?)),
            None => Ok(None),
        }
    }

    fn list_items<T: for<'de> Deserialize<'de>>(
        &self,
        table_def: TableDefinition<&str, &str>,
    ) -> AppResult<Vec<T>> {
        self.ensure_available()?;
        let txn = self.db.begin_read().map_err(map_storage)?;
        let table = txn.open_table(table_def).map_err(map_storage)?;
        let mut items = Vec::new();
        for entry in table.iter().map_err(map_storage)? {
            let (_, val) = entry.map_err(map_storage)?;
            let parsed: T = serde_json::from_str(val.value()).map_err(map_json)?;
            items.push(parsed);
        }
        Ok(items)
    }

    // ---- Agents ----
    pub fn upsert_agent(&self, agent: &Agent) -> AppResult<()> {
        self.put_with_sync(AGENTS_TABLE, "agents", &agent.agent_id, agent)
    }
    pub fn get_agent(&self, agent_id: &str) -> AppResult<Option<Agent>> {
        self.get_item(AGENTS_TABLE, agent_id)
    }
    pub fn list_agents(&self) -> AppResult<Vec<Agent>> {
        let mut items: Vec<Agent> = self.list_items(AGENTS_TABLE)?;
        items.sort_by(|a, b| b.last_seen_at.cmp(&a.last_seen_at));
        Ok(items)
    }

    // ---- Sessions ----
    pub fn upsert_session(&self, session: &Session) -> AppResult<()> {
        self.put_with_sync(SESSIONS_TABLE, "sessions", &session.session_id, session)
    }
    pub fn get_session(&self, session_id: &str) -> AppResult<Option<Session>> {
        self.get_item(SESSIONS_TABLE, session_id)
    }
    pub fn list_sessions(&self) -> AppResult<Vec<Session>> {
        let mut items: Vec<Session> = self.list_items(SESSIONS_TABLE)?;
        items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(items)
    }

    // ---- Sources ----
    pub fn upsert_source(&self, source: &SourceRecord) -> AppResult<()> {
        self.put_with_sync(SOURCES_TABLE, "sources", &source.source_id, source)
    }
    pub fn get_source(&self, source_id: &str) -> AppResult<Option<SourceRecord>> {
        self.get_item(SOURCES_TABLE, source_id)
    }
    pub fn list_sources(&self) -> AppResult<Vec<SourceRecord>> {
        let mut items: Vec<SourceRecord> = self.list_items(SOURCES_TABLE)?;
        items.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        Ok(items)
    }

    // ---- Files ----
    pub fn upsert_file(&self, file: &FileRecord) -> AppResult<()> {
        self.ensure_available()?;
        let encoded = serde_json::to_string(file).map_err(map_json)?;
        let payload = serde_json::to_value(file).map_err(map_json)?;
        let index_key = Self::file_index_key(&file.workspace_id, &file.relative_path);
        let txn = self.db.begin_write().map_err(map_storage)?;
        {
            let mut files = txn.open_table(FILES_TABLE).map_err(map_storage)?;
            files
                .insert(file.file_id.as_str(), encoded.as_str())
                .map_err(map_storage)?;
            let mut idx = txn.open_table(FILE_PATH_INDEX).map_err(map_storage)?;
            idx.insert(index_key.as_str(), file.file_id.as_str())
                .map_err(map_storage)?;
            let mut outbox = txn.open_table(SYNC_OUTBOX_TABLE).map_err(map_storage)?;
            Self::enqueue_outbox(&mut outbox, "files", &file.file_id, payload)?;
        }
        txn.commit().map_err(map_storage)?;
        Ok(())
    }

    pub fn get_file(&self, file_id: &str) -> AppResult<Option<FileRecord>> {
        self.get_item(FILES_TABLE, file_id)
    }

    pub fn get_file_by_path(
        &self,
        workspace_id: &str,
        relative_path: &str,
    ) -> AppResult<Option<FileRecord>> {
        self.ensure_available()?;
        let index_key = Self::file_index_key(workspace_id, relative_path);
        let txn = self.db.begin_read().map_err(map_storage)?;
        let idx = txn.open_table(FILE_PATH_INDEX).map_err(map_storage)?;
        let file_id = match idx.get(index_key.as_str()).map_err(map_storage)? {
            Some(v) => v.value().to_string(),
            None => return Ok(None),
        };
        let files = txn.open_table(FILES_TABLE).map_err(map_storage)?;
        match files.get(file_id.as_str()).map_err(map_storage)? {
            Some(v) => Ok(Some(serde_json::from_str(v.value()).map_err(map_json)?)),
            None => Ok(None),
        }
    }

    pub fn list_files(&self) -> AppResult<Vec<FileRecord>> {
        let mut items: Vec<FileRecord> = self.list_items(FILES_TABLE)?;
        items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(items)
    }

    // ---- Lineage ----
    pub fn insert_lineage(&self, record: &LineageRecord) -> AppResult<()> {
        self.put_with_sync(LINEAGE_TABLE, "lineage", &record.lineage_id, record)
    }
    pub fn get_lineage(&self, lineage_id: &str) -> AppResult<Option<LineageRecord>> {
        self.get_item(LINEAGE_TABLE, lineage_id)
    }
    pub fn list_lineage(&self) -> AppResult<Vec<LineageRecord>> {
        let mut items: Vec<LineageRecord> = self.list_items(LINEAGE_TABLE)?;
        items.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
        Ok(items)
    }

    // ---- Decisions ----
    pub fn insert_decision(&self, decision: &DecisionRecord) -> AppResult<()> {
        self.put_with_sync(
            DECISIONS_TABLE,
            "decisions",
            &decision.decision_id,
            decision,
        )
    }
    pub fn get_decision(&self, decision_id: &str) -> AppResult<Option<DecisionRecord>> {
        self.get_item(DECISIONS_TABLE, decision_id)
    }
    pub fn list_decisions(&self) -> AppResult<Vec<DecisionRecord>> {
        let mut items: Vec<DecisionRecord> = self.list_items(DECISIONS_TABLE)?;
        items.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        Ok(items)
    }

    // ---- Approvals (with atomic state transitions) ----
    pub fn insert_approval(&self, approval: &ApprovalRecord) -> AppResult<()> {
        self.put_with_sync(
            APPROVALS_TABLE,
            "approvals",
            &approval.approval_id,
            approval,
        )
    }

    pub fn get_approval(&self, approval_id: &str) -> AppResult<Option<ApprovalRecord>> {
        self.get_item(APPROVALS_TABLE, approval_id)
    }

    pub fn list_approvals(&self) -> AppResult<Vec<ApprovalRecord>> {
        let mut items: Vec<ApprovalRecord> = self.list_items(APPROVALS_TABLE)?;
        items.sort_by(|a, b| b.requested_at.cmp(&a.requested_at));
        Ok(items)
    }

    /// Atomically transitions a PENDING approval to APPROVED or REJECTED (or EXPIRED if past TTL).
    pub fn transition_approval(
        &self,
        approval_id: &str,
        target: ApprovalStatus,
        reviewer: &str,
        note: Option<String>,
        now: DateTime<Utc>,
    ) -> AppResult<ApprovalRecord> {
        self.ensure_available()?;
        if !matches!(target, ApprovalStatus::Approved | ApprovalStatus::Rejected) {
            return Err(AgamottoError::ApprovalState(
                "Target status must be APPROVED or REJECTED".into(),
            ));
        }

        let txn = self.db.begin_write().map_err(map_storage)?;
        let updated: ApprovalRecord;
        {
            let mut approvals = txn.open_table(APPROVALS_TABLE).map_err(map_storage)?;
            let current_raw = approvals
                .get(approval_id)
                .map_err(map_storage)?
                .ok_or_else(|| {
                    AgamottoError::NotFound(format!("Approval '{approval_id}' not found"))
                })?
                .value()
                .to_string();

            let mut record: ApprovalRecord =
                serde_json::from_str(&current_raw).map_err(map_json)?;
            if record.status != ApprovalStatus::Pending {
                return Err(AgamottoError::ApprovalState(format!(
                    "Approval '{approval_id}' is already {:?}",
                    record.status
                )));
            }

            if now >= record.expires_at {
                record.status = ApprovalStatus::Expired;
                record.final_decision = Some(DecisionAction::Refuse);
                record.resolved_at = Some(now);
                let encoded = serde_json::to_string(&record).map_err(map_json)?;
                let payload = serde_json::to_value(&record).map_err(map_json)?;
                approvals
                    .insert(approval_id, encoded.as_str())
                    .map_err(map_storage)?;
                let mut outbox = txn.open_table(SYNC_OUTBOX_TABLE).map_err(map_storage)?;
                Self::enqueue_outbox(&mut outbox, "approvals", approval_id, payload)?;
                drop(outbox);
                drop(approvals);
                txn.commit().map_err(map_storage)?;
                return Err(AgamottoError::ApprovalState(format!(
                    "Approval '{approval_id}' has expired and defaults to REFUSE"
                )));
            }

            record.status = target;
            record.reviewer = Some(reviewer.to_string());
            record.review_note = note;
            record.resolved_at = Some(now);
            record.final_decision = Some(match target {
                ApprovalStatus::Approved => DecisionAction::Act,
                _ => DecisionAction::Refuse,
            });

            let encoded = serde_json::to_string(&record).map_err(map_json)?;
            let payload = serde_json::to_value(&record).map_err(map_json)?;
            approvals
                .insert(approval_id, encoded.as_str())
                .map_err(map_storage)?;
            let mut outbox = txn.open_table(SYNC_OUTBOX_TABLE).map_err(map_storage)?;
            Self::enqueue_outbox(&mut outbox, "approvals", approval_id, payload)?;
            updated = record;
        }
        txn.commit().map_err(map_storage)?;
        Ok(updated)
    }

    /// Atomically verifies and consumes a single-use APPROVED approval bound to an exact operation fingerprint.
    pub fn consume_approval(
        &self,
        approval_id: &str,
        expected_fingerprint: &str,
        now: DateTime<Utc>,
    ) -> AppResult<ApprovalRecord> {
        self.ensure_available()?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        let updated: ApprovalRecord;
        {
            let mut approvals = txn.open_table(APPROVALS_TABLE).map_err(map_storage)?;
            let current_raw = approvals
                .get(approval_id)
                .map_err(map_storage)?
                .ok_or_else(|| {
                    AgamottoError::ApprovalState(format!("Approval '{approval_id}' not found"))
                })?
                .value()
                .to_string();

            let mut record: ApprovalRecord =
                serde_json::from_str(&current_raw).map_err(map_json)?;
            if record.consumed {
                return Err(AgamottoError::ApprovalState(format!(
                    "Approval '{approval_id}' has already been consumed (replay prevented)"
                )));
            }
            if record.status != ApprovalStatus::Approved {
                return Err(AgamottoError::ApprovalState(format!(
                    "Approval '{approval_id}' is not approved (status: {:?})",
                    record.status
                )));
            }
            if now >= record.expires_at {
                record.status = ApprovalStatus::Expired;
                record.final_decision = Some(DecisionAction::Refuse);
                record.resolved_at = Some(now);
                let encoded = serde_json::to_string(&record).map_err(map_json)?;
                let payload = serde_json::to_value(&record).map_err(map_json)?;
                approvals
                    .insert(approval_id, encoded.as_str())
                    .map_err(map_storage)?;
                let mut outbox = txn.open_table(SYNC_OUTBOX_TABLE).map_err(map_storage)?;
                Self::enqueue_outbox(&mut outbox, "approvals", approval_id, payload)?;
                drop(outbox);
                drop(approvals);
                txn.commit().map_err(map_storage)?;
                return Err(AgamottoError::ApprovalState(format!(
                    "Approval '{approval_id}' has expired"
                )));
            }
            if record.operation_fingerprint != expected_fingerprint {
                return Err(AgamottoError::Forbidden(
                    "Approval does not match the operation, agent, session, workspace, or resource"
                        .into(),
                ));
            }

            record.consumed = true;
            record.consumed_at = Some(now);
            let encoded = serde_json::to_string(&record).map_err(map_json)?;
            let payload = serde_json::to_value(&record).map_err(map_json)?;
            approvals
                .insert(approval_id, encoded.as_str())
                .map_err(map_storage)?;
            let mut outbox = txn.open_table(SYNC_OUTBOX_TABLE).map_err(map_storage)?;
            Self::enqueue_outbox(&mut outbox, "approvals", approval_id, payload)?;
            updated = record;
        }
        txn.commit().map_err(map_storage)?;
        Ok(updated)
    }

    /// Expires all pending approvals whose `expires_at <= now`. Returns the expired records.
    pub fn expire_overdue_approvals(&self, now: DateTime<Utc>) -> AppResult<Vec<ApprovalRecord>> {
        self.ensure_available()?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        let mut expired = Vec::new();
        {
            let mut approvals = txn.open_table(APPROVALS_TABLE).map_err(map_storage)?;
            let mut to_update: Vec<(String, ApprovalRecord)> = Vec::new();
            for entry in approvals.iter().map_err(map_storage)? {
                let (k, v) = entry.map_err(map_storage)?;
                let mut record: ApprovalRecord =
                    serde_json::from_str(v.value()).map_err(map_json)?;
                if record.status == ApprovalStatus::Pending && now >= record.expires_at {
                    record.status = ApprovalStatus::Expired;
                    record.final_decision = Some(DecisionAction::Refuse);
                    record.resolved_at = Some(now);
                    to_update.push((k.value().to_string(), record));
                }
            }
            let mut outbox = txn.open_table(SYNC_OUTBOX_TABLE).map_err(map_storage)?;
            for (id, record) in to_update {
                let encoded = serde_json::to_string(&record).map_err(map_json)?;
                let payload = serde_json::to_value(&record).map_err(map_json)?;
                approvals
                    .insert(id.as_str(), encoded.as_str())
                    .map_err(map_storage)?;
                Self::enqueue_outbox(&mut outbox, "approvals", &id, payload)?;
                expired.push(record);
            }
        }
        txn.commit().map_err(map_storage)?;
        Ok(expired)
    }

    // ---- Append-only Audit Events (hash-chained inside single write txn) ----
    #[allow(clippy::too_many_arguments)]
    pub fn append_audit_event(
        &self,
        event_id: String,
        category: AuditCategory,
        event_type: String,
        agent_id: Option<String>,
        session_id: Option<String>,
        workspace_id: Option<String>,
        operation: Option<OperationType>,
        decision_action: Option<DecisionAction>,
        decision_id: Option<String>,
        policy_version: String,
        source_lineage: Vec<String>,
        summary: String,
        metadata: serde_json::Value,
        timestamp: DateTime<Utc>,
    ) -> AppResult<AuditEvent> {
        self.ensure_available()?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        let event: AuditEvent;
        {
            let mut meta = txn.open_table(META_TABLE).map_err(map_storage)?;
            let last_seq = meta
                .get(META_AUDIT_LAST_SEQ)
                .map_err(map_storage)?
                .and_then(|v| v.value().parse::<u64>().ok())
                .unwrap_or(0);
            let prev_hash = meta
                .get(META_AUDIT_HEAD_HASH)
                .map_err(map_storage)?
                .map(|v| v.value().to_string())
                .unwrap_or_else(|| GENESIS_HASH.to_string());

            let next_seq = last_seq + 1;
            let mut draft = AuditEvent {
                event_id: event_id.clone(),
                sequence: next_seq,
                previous_hash: prev_hash,
                current_hash: String::new(),
                category,
                event_type,
                agent_id,
                session_id,
                workspace_id,
                operation,
                decision_action,
                decision_id,
                policy_version,
                source_lineage,
                summary,
                metadata,
                timestamp,
            };
            draft.current_hash = compute_audit_event_hash(&draft)?;

            let encoded = serde_json::to_string(&draft).map_err(map_json)?;
            let payload = serde_json::to_value(&draft).map_err(map_json)?;

            let mut seq_table = txn.open_table(AUDIT_SEQ_TABLE).map_err(map_storage)?;
            seq_table
                .insert(next_seq, encoded.as_str())
                .map_err(map_storage)?;
            let mut id_idx = txn.open_table(AUDIT_ID_INDEX).map_err(map_storage)?;
            id_idx
                .insert(event_id.as_str(), next_seq)
                .map_err(map_storage)?;

            let next_seq_str = next_seq.to_string();
            meta.insert(META_AUDIT_LAST_SEQ, next_seq_str.as_str())
                .map_err(map_storage)?;
            meta.insert(META_AUDIT_HEAD_HASH, draft.current_hash.as_str())
                .map_err(map_storage)?;

            let mut outbox = txn.open_table(SYNC_OUTBOX_TABLE).map_err(map_storage)?;
            Self::enqueue_outbox(&mut outbox, "audit_events", &event_id, payload)?;

            event = draft;
        }
        txn.commit().map_err(map_storage)?;
        Ok(event)
    }

    pub fn get_audit_event(&self, event_id: &str) -> AppResult<Option<AuditEvent>> {
        self.ensure_available()?;
        let txn = self.db.begin_read().map_err(map_storage)?;
        let id_idx = txn.open_table(AUDIT_ID_INDEX).map_err(map_storage)?;
        let seq = match id_idx.get(event_id).map_err(map_storage)? {
            Some(v) => v.value(),
            None => return Ok(None),
        };
        let seq_table = txn.open_table(AUDIT_SEQ_TABLE).map_err(map_storage)?;
        match seq_table.get(seq).map_err(map_storage)? {
            Some(v) => Ok(Some(serde_json::from_str(v.value()).map_err(map_json)?)),
            None => Ok(None),
        }
    }

    /// Returns all audit events in strictly ascending sequence order.
    pub fn list_audit_events_ascending(&self) -> AppResult<Vec<AuditEvent>> {
        self.ensure_available()?;
        let txn = self.db.begin_read().map_err(map_storage)?;
        let seq_table = txn.open_table(AUDIT_SEQ_TABLE).map_err(map_storage)?;
        let mut items = Vec::new();
        for entry in seq_table.iter().map_err(map_storage)? {
            let (_, val) = entry.map_err(map_storage)?;
            let parsed: AuditEvent = serde_json::from_str(val.value()).map_err(map_json)?;
            items.push(parsed);
        }
        Ok(items)
    }

    /// Overwrites a raw audit event record strictly for tamper-detection unit tests.
    #[doc(hidden)]
    pub fn tamper_audit_event_for_test(
        &self,
        sequence: u64,
        mutated: &AuditEvent,
    ) -> AppResult<()> {
        let encoded = serde_json::to_string(mutated).map_err(map_json)?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        {
            let mut seq_table = txn.open_table(AUDIT_SEQ_TABLE).map_err(map_storage)?;
            seq_table
                .insert(sequence, encoded.as_str())
                .map_err(map_storage)?;
        }
        txn.commit().map_err(map_storage)?;
        Ok(())
    }

    // ---- Policies ----
    pub fn upsert_policy(&self, policy: &PolicyRule) -> AppResult<()> {
        self.put_with_sync(POLICIES_TABLE, "policies", &policy.policy_id, policy)
    }
    pub fn get_policy(&self, policy_id: &str) -> AppResult<Option<PolicyRule>> {
        self.get_item(POLICIES_TABLE, policy_id)
    }
    pub fn list_policies(&self) -> AppResult<Vec<PolicyRule>> {
        let mut items: Vec<PolicyRule> = self.list_items(POLICIES_TABLE)?;
        items.sort_by(|a, b| a.policy_id.cmp(&b.policy_id));
        Ok(items)
    }

    // ---- Integrations ----
    pub fn upsert_integration(&self, integration: &IntegrationRecord) -> AppResult<()> {
        self.put_with_sync(
            INTEGRATIONS_TABLE,
            "integrations",
            &integration.integration_id,
            integration,
        )
    }
    pub fn get_integration(&self, integration_id: &str) -> AppResult<Option<IntegrationRecord>> {
        self.get_item(INTEGRATIONS_TABLE, integration_id)
    }
    pub fn list_integrations(&self) -> AppResult<Vec<IntegrationRecord>> {
        let mut items: Vec<IntegrationRecord> = self.list_items(INTEGRATIONS_TABLE)?;
        items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(items)
    }

    // ---- Async MongoDB Sync Outbox ----
    pub fn list_outbox_entries(&self, limit: usize) -> AppResult<Vec<SyncOutboxEntry>> {
        self.ensure_available()?;
        let txn = self.db.begin_read().map_err(map_storage)?;
        let outbox = txn.open_table(SYNC_OUTBOX_TABLE).map_err(map_storage)?;
        let mut entries = Vec::new();
        for item in outbox.iter().map_err(map_storage)?.take(limit) {
            let (_, val) = item.map_err(map_storage)?;
            let parsed: SyncOutboxEntry = serde_json::from_str(val.value()).map_err(map_json)?;
            entries.push(parsed);
        }
        Ok(entries)
    }

    pub fn remove_outbox_entries(&self, keys: &[String]) -> AppResult<()> {
        if keys.is_empty() {
            return Ok(());
        }
        self.ensure_available()?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        {
            let mut outbox = txn.open_table(SYNC_OUTBOX_TABLE).map_err(map_storage)?;
            for key in keys {
                outbox.remove(key.as_str()).map_err(map_storage)?;
            }
        }
        txn.commit().map_err(map_storage)?;
        Ok(())
    }

    // ---- Authentication Users (local-only secrets; safe metadata synced) ----
    pub fn insert_user_unique(&self, user: &UserRecord) -> AppResult<()> {
        self.ensure_available()?;
        let email_key = user.email.trim().to_ascii_lowercase();
        let encoded = serde_json::to_string(user).map_err(map_json)?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        {
            let mut email_idx = txn.open_table(AUTH_EMAIL_INDEX).map_err(map_storage)?;
            if email_idx
                .get(email_key.as_str())
                .map_err(map_storage)?
                .is_some()
            {
                return Err(AgamottoError::Conflict(
                    "An account with that email already exists".into(),
                ));
            }
            let mut users = txn.open_table(AUTH_USERS_TABLE).map_err(map_storage)?;
            users
                .insert(user.user_id.as_str(), encoded.as_str())
                .map_err(map_storage)?;
            email_idx
                .insert(email_key.as_str(), user.user_id.as_str())
                .map_err(map_storage)?;
        }
        txn.commit().map_err(map_storage)?;
        Ok(())
    }

    pub fn update_user(&self, user: &UserRecord) -> AppResult<()> {
        self.ensure_available()?;
        let email_key = user.email.trim().to_ascii_lowercase();
        let encoded = serde_json::to_string(user).map_err(map_json)?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        {
            let mut users = txn.open_table(AUTH_USERS_TABLE).map_err(map_storage)?;
            users
                .insert(user.user_id.as_str(), encoded.as_str())
                .map_err(map_storage)?;
            let mut email_idx = txn.open_table(AUTH_EMAIL_INDEX).map_err(map_storage)?;
            email_idx
                .insert(email_key.as_str(), user.user_id.as_str())
                .map_err(map_storage)?;
        }
        txn.commit().map_err(map_storage)?;
        Ok(())
    }

    pub fn get_user(&self, user_id: &str) -> AppResult<Option<UserRecord>> {
        self.get_item(AUTH_USERS_TABLE, user_id)
    }

    pub fn get_user_by_email(&self, email: &str) -> AppResult<Option<UserRecord>> {
        self.ensure_available()?;
        let email_key = email.trim().to_ascii_lowercase();
        let txn = self.db.begin_read().map_err(map_storage)?;
        let idx = txn.open_table(AUTH_EMAIL_INDEX).map_err(map_storage)?;
        let user_id = match idx.get(email_key.as_str()).map_err(map_storage)? {
            Some(v) => v.value().to_string(),
            None => return Ok(None),
        };
        let users = txn.open_table(AUTH_USERS_TABLE).map_err(map_storage)?;
        match users.get(user_id.as_str()).map_err(map_storage)? {
            Some(v) => Ok(Some(serde_json::from_str(v.value()).map_err(map_json)?)),
            None => Ok(None),
        }
    }

    pub fn list_users(&self) -> AppResult<Vec<UserRecord>> {
        let mut items: Vec<UserRecord> = self.list_items(AUTH_USERS_TABLE)?;
        items.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        Ok(items)
    }

    // ---- Auth Sessions (keyed strictly by SHA-256 token_hash; never synced) ----
    pub fn upsert_auth_session(&self, session: &AuthSession) -> AppResult<()> {
        self.ensure_available()?;
        let encoded = serde_json::to_string(session).map_err(map_json)?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        {
            let mut table = txn.open_table(AUTH_SESSIONS_TABLE).map_err(map_storage)?;
            table
                .insert(session.session_id.as_str(), encoded.as_str())
                .map_err(map_storage)?;
            let mut idx = txn
                .open_table(AUTH_SESSION_TOKEN_INDEX)
                .map_err(map_storage)?;
            idx.insert(session.token_hash.as_str(), session.session_id.as_str())
                .map_err(map_storage)?;
        }
        txn.commit().map_err(map_storage)?;
        Ok(())
    }

    pub fn get_auth_session(&self, session_id: &str) -> AppResult<Option<AuthSession>> {
        self.get_item(AUTH_SESSIONS_TABLE, session_id)
    }

    pub fn get_auth_session_by_token_hash(
        &self,
        token_hash: &str,
    ) -> AppResult<Option<AuthSession>> {
        self.ensure_available()?;
        let txn = self.db.begin_read().map_err(map_storage)?;
        let idx = txn
            .open_table(AUTH_SESSION_TOKEN_INDEX)
            .map_err(map_storage)?;
        let sid = match idx.get(token_hash).map_err(map_storage)? {
            Some(v) => v.value().to_string(),
            None => return Ok(None),
        };
        let table = txn.open_table(AUTH_SESSIONS_TABLE).map_err(map_storage)?;
        match table.get(sid.as_str()).map_err(map_storage)? {
            Some(v) => Ok(Some(serde_json::from_str(v.value()).map_err(map_json)?)),
            None => Ok(None),
        }
    }

    pub fn list_auth_sessions_for_user(&self, user_id: &str) -> AppResult<Vec<AuthSession>> {
        let mut sessions: Vec<AuthSession> = self
            .list_items::<AuthSession>(AUTH_SESSIONS_TABLE)?
            .into_iter()
            .filter(|s| s.user_id == user_id)
            .collect();
        sessions.sort_by(|a, b| b.last_activity_at.cmp(&a.last_activity_at));
        Ok(sessions)
    }

    pub fn revoke_auth_session(
        &self,
        session_id: &str,
        now: DateTime<Utc>,
    ) -> AppResult<Option<AuthSession>> {
        self.ensure_available()?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        let mut out = None;
        {
            let mut table = txn.open_table(AUTH_SESSIONS_TABLE).map_err(map_storage)?;
            let existing_raw = table
                .get(session_id)
                .map_err(map_storage)?
                .map(|v| v.value().to_string());
            if let Some(raw) = existing_raw {
                let mut session: AuthSession = serde_json::from_str(&raw).map_err(map_json)?;
                session.revoked = true;
                session.revoked_at = Some(now);
                let encoded = serde_json::to_string(&session).map_err(map_json)?;
                table
                    .insert(session_id, encoded.as_str())
                    .map_err(map_storage)?;
                out = Some(session);
            }
        }
        txn.commit().map_err(map_storage)?;
        Ok(out)
    }

    pub fn revoke_all_user_sessions(
        &self,
        user_id: &str,
        except_session_id: Option<&str>,
        now: DateTime<Utc>,
    ) -> AppResult<usize> {
        self.ensure_available()?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        let mut revoked_count = 0usize;
        {
            let mut table = txn.open_table(AUTH_SESSIONS_TABLE).map_err(map_storage)?;
            let mut updates: Vec<(String, String)> = Vec::new();
            for entry in table.iter().map_err(map_storage)? {
                let (k, v) = entry.map_err(map_storage)?;
                let mut session: AuthSession = serde_json::from_str(v.value()).map_err(map_json)?;
                if session.user_id == user_id
                    && !session.revoked
                    && except_session_id != Some(session.session_id.as_str())
                {
                    session.revoked = true;
                    session.revoked_at = Some(now);
                    updates.push((
                        k.value().to_string(),
                        serde_json::to_string(&session).map_err(map_json)?,
                    ));
                }
            }
            for (k, v) in updates {
                table.insert(k.as_str(), v.as_str()).map_err(map_storage)?;
                revoked_count += 1;
            }
        }
        txn.commit().map_err(map_storage)?;
        Ok(revoked_count)
    }

    // ---- MFA Challenges (local-only) ----
    pub fn upsert_mfa_challenge(&self, challenge: &MfaChallenge) -> AppResult<()> {
        self.ensure_available()?;
        let encoded = serde_json::to_string(challenge).map_err(map_json)?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        {
            let mut table = txn
                .open_table(AUTH_MFA_CHALLENGES_TABLE)
                .map_err(map_storage)?;
            table
                .insert(challenge.token_hash.as_str(), encoded.as_str())
                .map_err(map_storage)?;
        }
        txn.commit().map_err(map_storage)?;
        Ok(())
    }

    pub fn get_mfa_challenge(&self, token_hash: &str) -> AppResult<Option<MfaChallenge>> {
        self.get_item(AUTH_MFA_CHALLENGES_TABLE, token_hash)
    }

    // ---- Password Reset Tokens (local-only, hashed) ----
    pub fn upsert_password_reset(&self, reset: &PasswordResetRecord) -> AppResult<()> {
        self.ensure_available()?;
        let encoded = serde_json::to_string(reset).map_err(map_json)?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        {
            let mut table = txn
                .open_table(AUTH_PASSWORD_RESETS_TABLE)
                .map_err(map_storage)?;
            table
                .insert(reset.token_hash.as_str(), encoded.as_str())
                .map_err(map_storage)?;
        }
        txn.commit().map_err(map_storage)?;
        Ok(())
    }

    pub fn get_password_reset(&self, token_hash: &str) -> AppResult<Option<PasswordResetRecord>> {
        self.get_item(AUTH_PASSWORD_RESETS_TABLE, token_hash)
    }

    // ---- Passkey Credentials & Challenges (local-only) ----
    pub fn upsert_passkey(&self, passkey: &PasskeyCredentialRecord) -> AppResult<()> {
        self.ensure_available()?;
        let encoded = serde_json::to_string(passkey).map_err(map_json)?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        {
            let mut table = txn.open_table(AUTH_PASSKEYS_TABLE).map_err(map_storage)?;
            table
                .insert(passkey.passkey_id.as_str(), encoded.as_str())
                .map_err(map_storage)?;
        }
        txn.commit().map_err(map_storage)?;
        Ok(())
    }

    pub fn get_passkey(&self, passkey_id: &str) -> AppResult<Option<PasskeyCredentialRecord>> {
        self.get_item(AUTH_PASSKEYS_TABLE, passkey_id)
    }

    pub fn list_passkeys_for_user(&self, user_id: &str) -> AppResult<Vec<PasskeyCredentialRecord>> {
        let mut items: Vec<PasskeyCredentialRecord> = self
            .list_items::<PasskeyCredentialRecord>(AUTH_PASSKEYS_TABLE)?
            .into_iter()
            .filter(|p| p.user_id == user_id && !p.revoked)
            .collect();
        items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(items)
    }

    pub fn upsert_passkey_challenge(&self, challenge: &PasskeyChallenge) -> AppResult<()> {
        self.ensure_available()?;
        let encoded = serde_json::to_string(challenge).map_err(map_json)?;
        let txn = self.db.begin_write().map_err(map_storage)?;
        {
            let mut table = txn
                .open_table(AUTH_PASSKEY_CHALLENGES_TABLE)
                .map_err(map_storage)?;
            table
                .insert(challenge.challenge_id.as_str(), encoded.as_str())
                .map_err(map_storage)?;
        }
        txn.commit().map_err(map_storage)?;
        Ok(())
    }

    pub fn get_passkey_challenge(&self, challenge_id: &str) -> AppResult<Option<PasskeyChallenge>> {
        self.get_item(AUTH_PASSKEY_CHALLENGES_TABLE, challenge_id)
    }
}

/// Deterministic SHA-256 hash over an audit event's canonical fields (excluding `current_hash`).
pub fn compute_audit_event_hash(event: &AuditEvent) -> AppResult<String> {
    let canonical = serde_json::json!({
        "event_id": event.event_id,
        "sequence": event.sequence,
        "previous_hash": event.previous_hash,
        "category": event.category,
        "event_type": event.event_type,
        "agent_id": event.agent_id,
        "session_id": event.session_id,
        "workspace_id": event.workspace_id,
        "operation": event.operation,
        "decision_action": event.decision_action,
        "decision_id": event.decision_id,
        "policy_version": event.policy_version,
        "source_lineage": event.source_lineage,
        "summary": event.summary,
        "metadata": event.metadata,
        "timestamp": event.timestamp.to_rfc3339_opts(chrono::SecondsFormat::Nanos, true),
    });
    let bytes = serde_json::to_vec(&canonical).map_err(map_json)?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(hex::encode(hasher.finalize()))
}

fn map_storage<E: std::fmt::Display>(err: E) -> AgamottoError {
    AgamottoError::Storage(err.to_string())
}

fn map_json<E: std::fmt::Display>(err: E) -> AgamottoError {
    AgamottoError::Storage(format!("Ledger serialization error: {err}"))
}
