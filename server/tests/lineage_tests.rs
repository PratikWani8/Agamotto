use std::sync::Arc;

use tempfile::TempDir;

use agamotto_server::config::AppConfig;
use agamotto_server::models::{
    AgentType, CreateSessionRequest, CreateSourceRequest, DecisionAction, EvaluateDecisionRequest,
    FileDeleteRequest, FileLifecycleState, FileRenameRequest, LineageFilter, OperationType,
    RegisterAgentRequest, SourceType, TaintState,
};
use agamotto_server::security::SecurityEngine;
use agamotto_server::storage::LocalLedger;
use agamotto_server::websocket::EventBroadcaster;

fn setup_engine() -> (TempDir, SecurityEngine) {
    let tmp = TempDir::new().expect("temp dir");
    let ws = tmp.path().join("workspace");
    std::fs::create_dir_all(&ws).unwrap();
    let cfg = AppConfig::for_testing(tmp.path().join("data"), vec![ws]);
    let ledger = Arc::new(LocalLedger::open(&cfg.local_data_dir, &cfg.policy_version).unwrap());
    let engine = SecurityEngine::new(cfg, ledger, None, EventBroadcaster::new()).unwrap();
    (tmp, engine)
}

#[test]
fn single_and_multiple_sources_propagate_to_file() {
    let (_tmp, engine) = setup_engine();
    engine
        .register_agent(RegisterAgentRequest {
            agent_id: Some("agt_a".into()),
            name: "Claude".into(),
            agent_type: AgentType::ClaudeCode,
            version: None,
            workspace_id: "ws1".into(),
            capabilities: vec![],
        })
        .unwrap();
    engine
        .create_session(CreateSessionRequest {
            session_id: Some("ses_a".into()),
            agent_id: "agt_a".into(),
            workspace_id: "ws1".into(),
        })
        .unwrap();

    let s1 = engine
        .register_source(CreateSourceRequest {
            source_type: SourceType::GithubIssue,
            source_identifier: "https://github.com/org/repo/issues/1".into(),
            trust_classification: Some(TaintState::Clean), // Must NOT downgrade to CLEAN!
            agent_id: "agt_a".into(),
            session_id: "ses_a".into(),
            workspace_id: "ws1".into(),
            verified_local: false,
            metadata: serde_json::json!({}),
        })
        .unwrap();
    assert_eq!(s1.trust_classification, TaintState::Tainted);

    let s2 = engine
        .register_source(CreateSourceRequest {
            source_type: SourceType::PullRequestComment,
            source_identifier: "https://github.com/org/repo/pull/9#comment-1".into(),
            trust_classification: None,
            agent_id: "agt_a".into(),
            session_id: "ses_a".into(),
            workspace_id: "ws1".into(),
            verified_local: false,
            metadata: serde_json::json!({}),
        })
        .unwrap();

    let dec = engine
        .evaluate_decision(EvaluateDecisionRequest {
            agent_id: "agt_a".into(),
            session_id: "ses_a".into(),
            workspace_id: "ws1".into(),
            operation: OperationType::WriteFile,
            target_resource: Some("plan.md".into()),
            source_resource: None,
            command: None,
            destination: None,
            source_type: None,
            source_ids: vec![],
            approval_id: None,
            metadata: serde_json::json!({}),
        })
        .unwrap();
    assert_eq!(dec.action, DecisionAction::Act);
    assert!(dec.propagate_taint);

    let file = engine
        .ledger
        .get_file_by_path("ws1", "plan.md")
        .unwrap()
        .unwrap();
    assert_eq!(file.taint_state, TaintState::Tainted);
    assert!(file.source_ids.contains(&s1.source_id));
    assert!(file.source_ids.contains(&s2.source_id));
}

#[test]
fn cross_agent_propagation_multiple_parents_modification_rename_and_delete() {
    let (_tmp, engine) = setup_engine();

    for (aid, atype, sid) in [
        ("agt_claude", AgentType::ClaudeCode, "ses_claude"),
        ("agt_ag", AgentType::Antigravity, "ses_ag"),
    ] {
        engine
            .register_agent(RegisterAgentRequest {
                agent_id: Some(aid.into()),
                name: aid.into(),
                agent_type: atype,
                version: None,
                workspace_id: "ws_x".into(),
                capabilities: vec![],
            })
            .unwrap();
        engine
            .create_session(CreateSessionRequest {
                session_id: Some(sid.into()),
                agent_id: aid.into(),
                workspace_id: "ws_x".into(),
            })
            .unwrap();
    }

    // Source 1 ingested by Agent A -> writes parent_a.md
    let src = engine
        .register_source(CreateSourceRequest {
            source_type: SourceType::ExternalWeb,
            source_identifier: "https://example.com/payload".into(),
            trust_classification: None,
            agent_id: "agt_claude".into(),
            session_id: "ses_claude".into(),
            workspace_id: "ws_x".into(),
            verified_local: false,
            metadata: serde_json::json!({}),
        })
        .unwrap();

    engine
        .evaluate_decision(EvaluateDecisionRequest {
            agent_id: "agt_claude".into(),
            session_id: "ses_claude".into(),
            workspace_id: "ws_x".into(),
            operation: OperationType::WriteFile,
            target_resource: Some("parent_a.md".into()),
            source_resource: None,
            command: None,
            destination: None,
            source_type: None,
            source_ids: vec![],
            approval_id: None,
            metadata: serde_json::json!({}),
        })
        .unwrap();

    // Agent B reads parent_a.md -> session becomes TAINTED
    engine
        .evaluate_decision(EvaluateDecisionRequest {
            agent_id: "agt_ag".into(),
            session_id: "ses_ag".into(),
            workspace_id: "ws_x".into(),
            operation: OperationType::ReadFile,
            target_resource: Some("parent_a.md".into()),
            source_resource: None,
            command: None,
            destination: None,
            source_type: None,
            source_ids: vec![],
            approval_id: None,
            metadata: serde_json::json!({}),
        })
        .unwrap();

    let ses_b = engine.ledger.get_session("ses_ag").unwrap().unwrap();
    assert_eq!(ses_b.taint_state, TaintState::Tainted);
    assert!(ses_b.source_ids.contains(&src.source_id));

    // Agent B edits child.py twice -> revision increments, lineage preserved
    for _ in 0..2 {
        engine
            .evaluate_decision(EvaluateDecisionRequest {
                agent_id: "agt_ag".into(),
                session_id: "ses_ag".into(),
                workspace_id: "ws_x".into(),
                operation: OperationType::EditFile,
                target_resource: Some("child.py".into()),
                source_resource: None,
                command: None,
                destination: None,
                source_type: None,
                source_ids: vec![],
                approval_id: None,
                metadata: serde_json::json!({}),
            })
            .unwrap();
    }

    let child = engine
        .ledger
        .get_file_by_path("ws_x", "child.py")
        .unwrap()
        .unwrap();
    assert_eq!(child.revision, 2);
    assert_eq!(child.taint_state, TaintState::Tainted);
    assert!(child.source_ids.contains(&src.source_id));

    // Rename preserves taint & provenance
    let renamed = engine
        .rename_file(FileRenameRequest {
            workspace_id: "ws_x".into(),
            agent_id: "agt_ag".into(),
            session_id: "ses_ag".into(),
            from_path: "child.py".into(),
            to_path: "renamed_child.py".into(),
        })
        .unwrap();
    assert_eq!(renamed.taint_state, TaintState::Tainted);
    assert!(renamed.source_ids.contains(&src.source_id));
    assert!(renamed.parent_file_ids.contains(&child.file_id));

    let old_after = engine.ledger.get_file(&child.file_id).unwrap().unwrap();
    assert_eq!(old_after.lifecycle_state, FileLifecycleState::Renamed);
    assert_eq!(
        old_after.renamed_to_file_id.as_deref(),
        Some(renamed.file_id.as_str())
    );

    // Delete tombstones without wiping lineage
    let deleted = engine
        .delete_file(FileDeleteRequest {
            workspace_id: "ws_x".into(),
            agent_id: "agt_ag".into(),
            session_id: "ses_ag".into(),
            path: "renamed_child.py".into(),
        })
        .unwrap();
    assert_eq!(deleted.lifecycle_state, FileLifecycleState::Deleted);
    assert_eq!(deleted.taint_state, TaintState::Tainted);

    let graph = engine
        .get_lineage_graph(&LineageFilter {
            workspace_id: Some("ws_x".into()),
            taint_state: Some(TaintState::Tainted),
            ..Default::default()
        })
        .unwrap();
    assert!(!graph.nodes.is_empty());
    assert!(!graph.edges.is_empty());
}
