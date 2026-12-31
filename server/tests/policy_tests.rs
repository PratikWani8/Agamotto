use agamotto_server::models::{BlastRadius, DecisionAction, OperationType, RiskLevel, TaintState};
use agamotto_server::security::{BlastRadiusClassifier, PolicyEngine};

#[test]
fn matrix_clean_low_returns_act() {
    let engine = PolicyEngine::default_with_version("1.0.0");
    let out = engine
        .evaluate(
            TaintState::Clean,
            BlastRadius::Low,
            &["normal edit".into()],
            0,
        )
        .expect("policy evaluation succeeds");
    assert_eq!(out.action, DecisionAction::Act);
    assert_eq!(out.risk_level, RiskLevel::Low);
    assert!(!out.propagate_taint);
    assert!(!out.requires_human_approval);
}

#[test]
fn matrix_clean_high_returns_ask() {
    let engine = PolicyEngine::default_with_version("1.0.0");
    let out = engine
        .evaluate(
            TaintState::Clean,
            BlastRadius::High,
            &["reads .env".into()],
            0,
        )
        .expect("policy evaluation succeeds");
    assert_eq!(out.action, DecisionAction::Ask);
    assert_eq!(out.risk_level, RiskLevel::High);
    assert!(out.requires_human_approval);
}

#[test]
fn matrix_tainted_low_returns_act_and_propagates() {
    let engine = PolicyEngine::default_with_version("1.0.0");
    let out = engine
        .evaluate(
            TaintState::Tainted,
            BlastRadius::Low,
            &["edit app.py".into()],
            2,
        )
        .expect("policy evaluation succeeds");
    assert_eq!(out.action, DecisionAction::Act);
    assert_eq!(out.risk_level, RiskLevel::Medium);
    assert!(out.propagate_taint);
    assert!(!out.requires_human_approval);
}

#[test]
fn matrix_tainted_high_returns_refuse() {
    let engine = PolicyEngine::default_with_version("1.0.0");
    let out = engine
        .evaluate(
            TaintState::Tainted,
            BlastRadius::High,
            &["outbound transfer".into()],
            1,
        )
        .expect("policy evaluation succeeds");
    assert_eq!(out.action, DecisionAction::Refuse);
    assert_eq!(out.risk_level, RiskLevel::Critical);
    assert!(out.propagate_taint);
}

#[test]
fn identical_inputs_always_produce_identical_decisions() {
    let engine = PolicyEngine::default_with_version("1.0.0");
    let reasons = vec!["curl upload".to_string()];
    let first = engine
        .evaluate(TaintState::Tainted, BlastRadius::High, &reasons, 3)
        .unwrap();
    let second = engine
        .evaluate(TaintState::Tainted, BlastRadius::High, &reasons, 3)
        .unwrap();
    assert_eq!(first.action, second.action);
    assert_eq!(first.risk_level, second.risk_level);
    assert_eq!(first.policy_id, second.policy_id);
    assert_eq!(first.explanation, second.explanation);
    assert_eq!(first.propagate_taint, second.propagate_taint);
}

#[test]
fn unknown_operations_fail_closed_to_high_blast_radius() {
    let res = BlastRadiusClassifier::classify(
        OperationType::Unknown,
        Some("src/main.rs"),
        None,
        None,
        None,
    );
    assert_eq!(res.blast_radius, BlastRadius::High);

    let unclassified_cmd = BlastRadiusClassifier::classify(
        OperationType::ExecuteCommand,
        None,
        None,
        Some("./mystery-binary --flag"),
        None,
    );
    assert_eq!(unclassified_cmd.blast_radius, BlastRadius::High);
}

#[test]
fn approved_local_commands_and_source_edits_are_low_blast_radius() {
    let edit = BlastRadiusClassifier::classify(
        OperationType::EditFile,
        Some("src/app.py"),
        None,
        None,
        None,
    );
    assert_eq!(edit.blast_radius, BlastRadius::Low);

    let test_cmd = BlastRadiusClassifier::classify(
        OperationType::ExecuteCommand,
        None,
        None,
        Some("cargo test"),
        None,
    );
    assert_eq!(test_cmd.blast_radius, BlastRadius::Low);
}
