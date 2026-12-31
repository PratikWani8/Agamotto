use std::sync::Arc;
use std::thread;

use chrono::Utc;
use tempfile::TempDir;

use agamotto_server::approvals::ApprovalService;
use agamotto_server::config::AppConfig;
use agamotto_server::models::{
    AgentType, ApprovalStatus, BlastRadius, CreateSessionRequest, DecisionAction,
    EvaluateDecisionRequest, OperationType, RegisterAgentRequest, TaintState,
};
use agamotto_server::security::SecurityEngine;
use agamotto_server::storage::LocalLedger;
use agamotto_server::websocket::EventBroadcaster;

fn setup() -> (TempDir, Arc<SecurityEngine>) {
    let tmp = TempDir::new().unwrap();
    let ws = tmp.path().join("ws");
    std::fs::create_dir_all(&ws).unwrap();
    let cfg = AppConfig::for_testing(tmp.path().join("data"), vec![ws]);
    let ledger = Arc::new(LocalLedger::open(&cfg.local_data_dir, &cfg.policy_version).unwrap());
    let engine = Arc::new(SecurityEngine::new(cfg, ledger, None, EventBroadcaster::new()).unwrap());

    engine
        .register_agent(RegisterAgentRequest {
            agent_id: Some("agt_1".into()),
            name: "CleanAgent".into(),
            agent_type: AgentType::ClaudeCode,
            version: None,
            workspace_id: "ws".into(),
            capabilities: vec![],
        })
        .unwrap();
    engine
        .create_session(CreateSessionRequest {
            session_id: Some("ses_1".into()),
            agent_id: "agt_1".into(),
            workspace_id: "ws".into(),
        })
        .unwrap();

    (tmp, engine)
}

#[test]
fn approve_once_and_prevent_replay() {
    let (_tmp, engine) = setup();

    // Clean session reading .env -> ASK (creates pending approval)
    let ask = engine
        .evaluate_decision(EvaluateDecisionRequest {
            agent_id: "agt_1".into(),
            session_id: "ses_1".into(),
            workspace_id: "ws".into(),
            operation: OperationType::ReadFile,
            target_resource: Some(".env".into()),
            source_resource: None,
            command: None,
            destination: None,
            source_type: None,
            source_ids: vec![],
            approval_id: None,
            metadata: serde_json::json!({}),
        })
        .unwrap();
    assert_eq!(ask.action, DecisionAction::Ask);
    let apr_id = ask.approval_id.expect("approval created");

    let approved = engine
        .approve_request(&apr_id, "alice@local", Some("one-time inspection".into()))
        .unwrap();
    assert_eq!(approved.status, ApprovalStatus::Approved);
    assert!(!approved.consumed);

    // First use with matching operation -> ACT (consumes approval)
    let allowed = engine
        .evaluate_decision(EvaluateDecisionRequest {
            agent_id: "agt_1".into(),
            session_id: "ses_1".into(),
            workspace_id: "ws".into(),
            operation: OperationType::ReadFile,
            target_resource: Some(".env".into()),
            source_resource: None,
            command: None,
            destination: None,
            source_type: None,
            source_ids: vec![],
            approval_id: Some(apr_id.clone()),
            metadata: serde_json::json!({}),
        })
        .unwrap();
    assert_eq!(allowed.action, DecisionAction::Act);

    // Replay with the SAME approval_id -> MUST FAIL
    let replay = engine.evaluate_decision(EvaluateDecisionRequest {
        agent_id: "agt_1".into(),
        session_id: "ses_1".into(),
        workspace_id: "ws".into(),
        operation: OperationType::ReadFile,
        target_resource: Some(".env".into()),
        source_resource: None,
        command: None,
        destination: None,
        source_type: None,
        source_ids: vec![],
        approval_id: Some(apr_id),
        metadata: serde_json::json!({}),
    });
    assert!(replay.is_err());
}

#[test]
fn approval_bound_to_original_operation() {
    let (_tmp, engine) = setup();
    let apr = ApprovalService::create_request(
        &engine.ledger,
        "dec_bind".into(),
        "agt_1".into(),
        "ses_1".into(),
        "ws".into(),
        OperationType::ReadFile,
        Some(".env.local".into()),
        None,
        TaintState::Clean,
        BlastRadius::High,
        300,
    )
    .unwrap();
    engine
        .approve_request(&apr.approval_id, "reviewer", None)
        .unwrap();

    // Attempting to reuse approval for a DIFFERENT target file must fail!
    let wrong_target = engine.evaluate_decision(EvaluateDecisionRequest {
        agent_id: "agt_1".into(),
        session_id: "ses_1".into(),
        workspace_id: "ws".into(),
        operation: OperationType::ReadFile,
        target_resource: Some(".env.production".into()),
        source_resource: None,
        command: None,
        destination: None,
        source_type: None,
        source_ids: vec![],
        approval_id: Some(apr.approval_id),
        metadata: serde_json::json!({}),
    });
    assert!(wrong_target.is_err());
}

#[test]
fn reject_and_expire_default_to_refuse() {
    let (_tmp, engine) = setup();

    // Reject path
    let apr1 = ApprovalService::create_request(
        &engine.ledger,
        "dec_rej".into(),
        "agt_1".into(),
        "ses_1".into(),
        "ws".into(),
        OperationType::InstallDependency,
        Some("package.json".into()),
        None,
        TaintState::Clean,
        BlastRadius::High,
        300,
    )
    .unwrap();
    let rejected = engine
        .reject_request(&apr1.approval_id, "bob@local", Some("not needed".into()))
        .unwrap();
    assert_eq!(rejected.status, ApprovalStatus::Rejected);
    assert_eq!(rejected.final_decision, Some(DecisionAction::Refuse));

    // Expiration path
    let mut apr2 = ApprovalService::create_request(
        &engine.ledger,
        "dec_exp".into(),
        "agt_1".into(),
        "ses_1".into(),
        "ws".into(),
        OperationType::NetworkRequest,
        None,
        None,
        TaintState::Clean,
        BlastRadius::High,
        10,
    )
    .unwrap();
    apr2.expires_at = Utc::now() - chrono::Duration::seconds(5);
    engine.ledger.insert_approval(&apr2).unwrap();

    let expired = ApprovalService::expire_overdue(&engine.ledger, Utc::now()).unwrap();
    assert_eq!(expired.len(), 1);
    assert_eq!(expired[0].status, ApprovalStatus::Expired);
    assert_eq!(expired[0].final_decision, Some(DecisionAction::Refuse));
}

#[test]
fn concurrent_approval_attempts_only_one_succeeds() {
    let (_tmp, engine) = setup();
    let apr = ApprovalService::create_request(
        &engine.ledger,
        "dec_race".into(),
        "agt_1".into(),
        "ses_1".into(),
        "ws".into(),
        OperationType::ExecuteScript,
        Some("setup.sh".into()),
        None,
        TaintState::Clean,
        BlastRadius::High,
        300,
    )
    .unwrap();

    let mut handles = Vec::new();
    for i in 0..8 {
        let eng = Arc::clone(&engine);
        let id = apr.approval_id.clone();
        handles.push(thread::spawn(move || {
            eng.approve_request(&id, &format!("reviewer_{i}"), None)
                .is_ok()
        }));
    }

    let successes: usize = handles
        .into_iter()
        .filter_map(|h| h.join().ok())
        .filter(|&ok| ok)
        .count();
    assert_eq!(
        successes, 1,
        "exactly one concurrent approval transition may succeed"
    );
}
