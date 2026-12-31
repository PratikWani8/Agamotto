// Strict TypeScript contract mirrored from the Agamotto Rust Axum backend (`origin/server`).

export interface ResponseMeta {
  timestamp: string;
}

export interface PaginatedMeta {
  page: number;
  limit: number;
  total: number;
  timestamp: string;
}

export interface ApiResponse<T> {
  success: boolean;
  data: T;
  meta: ResponseMeta;
}

export interface PaginatedResponse<T> {
  success: boolean;
  data: T[];
  meta: PaginatedMeta;
}

export interface ApiErrorBody {
  code: string;
  message: string;
}

export interface ApiErrorResponse {
  success: false;
  error: ApiErrorBody;
}

export interface HealthResponse {
  status: 'ok' | 'degraded' | 'unhealthy' | string;
  service: string;
  database: 'connected' | 'disconnected' | 'offline_local_only' | string;
  security_engine: 'running' | 'unavailable' | string;
}

// Enums
export type AgentType = 'CLAUDE_CODE' | 'ANTIGRAVITY' | 'CUSTOM';
export type AgentStatus = 'ACTIVE' | 'IDLE' | 'DISCONNECTED';

export type TaintState = 'CLEAN' | 'TAINTED';
export type SessionStatus = 'ACTIVE' | 'COMPLETED' | 'TERMINATED';

export type SourceType =
  | 'LOCAL_REPOSITORY'
  | 'WORKSPACE_METADATA'
  | 'GITHUB_ISSUE'
  | 'PULL_REQUEST_COMMENT'
  | 'EXTERNAL_WEB'
  | 'EXTERNAL_API'
  | 'UNKNOWN_EXTERNAL';

export type FileLifecycleState = 'ACTIVE' | 'RENAMED' | 'DELETED';

export type LineageNodeType = 'source' | 'agent' | 'session' | 'file' | 'decision';

export type LineageRelationship =
  | 'INGESTED'
  | 'READ'
  | 'WROTE'
  | 'MODIFIED'
  | 'RENAMED_TO'
  | 'DELETED'
  | 'PROPAGATED_TO'
  | 'DECIDED';

export type DecisionAction = 'ACT' | 'ASK' | 'REFUSE';
export type BlastRadius = 'LOW' | 'HIGH';
export type RiskLevel = 'LOW' | 'MEDIUM' | 'HIGH' | 'CRITICAL';

export type OperationType =
  | 'READ_FILE'
  | 'WRITE_FILE'
  | 'EDIT_FILE'
  | 'DELETE_FILE'
  | 'RENAME_FILE'
  | 'EXECUTE_COMMAND'
  | 'NETWORK_REQUEST'
  | 'EXFILTRATE_DATA'
  | 'INSTALL_DEPENDENCY'
  | 'EXECUTE_SCRIPT'
  | 'MODIFY_SECURITY_CONFIG'
  | 'FETCH_EXTERNAL_SOURCE'
  | 'UNKNOWN';

export type ApprovalStatus = 'PENDING' | 'APPROVED' | 'REJECTED' | 'EXPIRED';

export type AuditCategory =
  | 'AGENT'
  | 'SESSION'
  | 'SOURCE'
  | 'TAINT'
  | 'LINEAGE'
  | 'DECISION'
  | 'APPROVAL'
  | 'SECURITY'
  | 'INTEGRATION'
  | 'SYSTEM';

export type IntegrationStatus = 'ACTIVE' | 'DISABLED' | 'DEGRADED';

// Domain Models
export interface Agent {
  agent_id: string;
  name: string;
  agent_type: AgentType;
  version: string | null;
  workspace_id: string;
  status: AgentStatus;
  capabilities: string[];
  registered_at: string;
  last_seen_at: string;
}

export interface Session {
  session_id: string;
  agent_id: string;
  workspace_id: string;
  taint_state: TaintState;
  source_ids: string[];
  parent_file_ids: string[];
  status: SessionStatus;
  started_at: string;
  updated_at: string;
  ended_at: string | null;
}

export interface SourceRecord {
  source_id: string;
  source_type: SourceType;
  source_identifier: string;
  trust_classification: TaintState;
  agent_id: string;
  session_id: string;
  workspace_id: string;
  verified: boolean;
  timestamp: string;
  metadata: Record<string, unknown>;
}

export interface FileRecord {
  file_id: string;
  workspace_id: string;
  relative_path: string;
  taint_state: TaintState;
  source_ids: string[];
  parent_file_ids: string[];
  contributing_agent_ids: string[];
  contributing_session_ids: string[];
  sensitive: boolean;
  lifecycle_state: FileLifecycleState;
  renamed_to_file_id: string | null;
  revision: number;
  created_at: string;
  updated_at: string;
}

export interface LineageRecord {
  lineage_id: string;
  workspace_id: string;
  parent_id: string;
  parent_type: LineageNodeType;
  parent_label: string;
  child_id: string;
  child_type: LineageNodeType;
  child_label: string;
  relationship: LineageRelationship;
  taint_state: TaintState;
  agent_id: string | null;
  session_id: string | null;
  source_ids: string[];
  file_id: string | null;
  timestamp: string;
  metadata: Record<string, unknown>;
}

export interface LineageNode {
  id: string;
  type: LineageNodeType;
  label: string;
  taint_state: TaintState;
  timestamp: string;
  metadata: Record<string, unknown>;
}

export interface LineageEdge {
  id: string;
  source: string;
  target: string;
  relationship: LineageRelationship;
  timestamp: string;
}

export interface LineageGraph {
  nodes: LineageNode[];
  edges: LineageEdge[];
}

export interface LineageFilter {
  workspace_id?: string;
  agent_id?: string;
  session_id?: string;
  file_id?: string;
  source_id?: string;
  taint_state?: TaintState;
}

export interface DecisionRecord {
  decision_id: string;
  action: DecisionAction;
  risk_level: RiskLevel;
  taint_state: TaintState;
  blast_radius: BlastRadius;
  policy_id: string;
  policy_version: string;
  explanation: string;
  source_lineage: string[];
  propagate_taint: boolean;
  agent_id: string;
  session_id: string;
  workspace_id: string;
  operation: OperationType;
  target_resource: string | null;
  source_resource: string | null;
  approval_id: string | null;
  timestamp: string;
}

export interface ApprovalRecord {
  approval_id: string;
  decision_id: string;
  agent_id: string;
  session_id: string;
  workspace_id: string;
  operation: OperationType;
  target_resource: string | null;
  source_resource: string | null;
  operation_fingerprint: string;
  taint_state: TaintState;
  blast_radius: BlastRadius;
  status: ApprovalStatus;
  consumed: boolean;
  consumed_at: string | null;
  reviewer: string | null;
  review_note: string | null;
  final_decision: DecisionAction | null;
  requested_at: string;
  expires_at: string;
  resolved_at: string | null;
}

export interface ApprovalActionRequest {
  reviewer: string;
  note?: string;
}

export interface AuditEvent {
  event_id: string;
  sequence: number;
  previous_hash: string;
  current_hash: string;
  category: AuditCategory;
  event_type: string;
  agent_id: string | null;
  session_id: string | null;
  workspace_id: string | null;
  operation: OperationType | null;
  decision_action: DecisionAction | null;
  decision_id: string | null;
  policy_version: string;
  source_lineage: string[];
  summary: string;
  metadata: Record<string, unknown>;
  timestamp: string;
}

export interface AuditIntegrityReport {
  valid: boolean;
  tamper_evident_note: string;
  total_events: number;
  last_sequence: number;
  head_hash: string;
  broken_at_sequence: number | null;
  error: string | null;
  verified_at: string;
}

export interface AuditQuery {
  page?: number;
  limit?: number;
  agent_id?: string;
  session_id?: string;
  decision?: DecisionAction;
  category?: AuditCategory;
  from?: string;
  to?: string;
}

export interface PolicyRule {
  policy_id: string;
  name: string;
  version: string;
  description: string;
  taint_state: TaintState;
  blast_radius: BlastRadius;
  action: DecisionAction;
  risk_level: RiskLevel;
  propagate_taint: boolean;
  requires_human_approval: boolean;
  enabled: boolean;
  created_at: string;
}

export interface IntegrationRecord {
  integration_id: string;
  name: string;
  agent_type: AgentType;
  workspace_id: string;
  status: IntegrationStatus;
  hook_mechanism: string;
  supported_events: string[];
  supported_operations: string[];
  known_limitations: string[];
  fail_closed_guarantees: string;
  registered_at: string;
  updated_at: string;
}

// Dashboard Overview
export interface AgentCounts {
  total: number;
  active: number;
}

export interface SessionCounts {
  total: number;
  clean: number;
  tainted: number;
}

export interface DecisionCounts {
  act: number;
  ask: number;
  refuse: number;
}

export interface ApprovalCounts {
  pending: number;
}

export interface SecurityEventCounts {
  total: number;
  blocked: number;
}

export interface DecisionTimelinePoint {
  bucket: string;
  act: number;
  ask: number;
  refuse: number;
}

export interface AgentStatusSummary {
  agent_id: string;
  name: string;
  agent_type: AgentType;
  status: AgentStatus;
  workspace_id: string;
  last_seen_at: string;
}

export interface DashboardOverview {
  agents: AgentCounts;
  sessions: SessionCounts;
  decisions: DecisionCounts;
  approvals: ApprovalCounts;
  security_events: SecurityEventCounts;
  recent_events: AuditEvent[];
  decision_timeline: DecisionTimelinePoint[];
  agent_status: AgentStatusSummary[];
}

// WebSocket events emitted by `server/src/websocket/mod.rs` and `security/engine.rs`
export type WsEventName =
  | 'system.connected'
  | 'system.pong'
  | 'system.lagged'
  | 'agent.connected'
  | 'session.started'
  | 'session.tainted'
  | 'file.tainted'
  | 'security.decision.created'
  | 'security.operation.refused'
  | 'approval.requested'
  | 'approval.resolved'
  | string;

export interface WsEvent<T = Record<string, unknown>> {
  event: WsEventName;
  timestamp: string;
  data: T;
}

export interface PaginationParams {
  page?: number;
  limit?: number;
}
