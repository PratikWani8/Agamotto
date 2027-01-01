# Data Flow

This document traces the key runtime flows through Agamotto.

## Frontend / Backend Communication

```mermaid
sequenceDiagram
    participant U as Browser (React)
    participant API as Axum Server (:8000)
    participant DB as redb Ledger

    U->>API: GET /api/v1/auth/me (HttpOnly cookie)
    API->>DB: Lookup SHA-256(session token)
    DB-->>API: AuthSession + UserRecord
    API-->>U: 200 { authenticated, user, csrf_token }
    U->>API: POST /api/v1/approvals/:id/approve (Cookie + X-CSRF-Token)
    API->>API: Verify CSRF + RBAC + Step-Up TTL
    API->>DB: Atomic transition PENDING -> APPROVED
    API-->>U: 200 { success: true, data: ApprovalRecord }
```

## Security Decision Lifecycle

```mermaid
sequenceDiagram
    participant A as Agent / Hook
    participant E as SecurityEngine
    participant P as WorkspacePathGuard
    participant C as BlastRadiusClassifier
    participant PE as PolicyEngine
    participant L as redb Ledger
    participant WS as EventBroadcaster

    A->>E: evaluate_decision(req)
    E->>P: validate_workspace_id + normalize_relative_path
    E->>L: Load session & referenced file/source lineage
    E->>C: classify(operation, target, source, cmd, dest)
    E->>PE: evaluate(taint_state, blast_radius, reasons)
    PE-->>E: PolicyOutcome (ACT | ASK | REFUSE)
    opt ASK
        E->>L: insert_approval(PENDING, fingerprint, expires_at)
        E->>WS: emit("approval.requested")
    end
    opt TAINTED + LOW (write/edit)
        E->>L: Propagate taint monotonically to file & lineage
        E->>WS: emit("file.tainted")
    end
    E->>L: Persist decision + append SHA-256 audit event + enqueue outbox
    E->>WS: emit("security.decision.created")
    E-->>A: DecisionRecord
```

## Human Approval Workflow

```mermaid
stateDiagram-v2
    [*] --> PENDING: CLEAN + HIGH -> ASK
    PENDING --> APPROVED: Approve once (valid step-up / approval token)
    PENDING --> REJECTED: Reject (defaults to REFUSE)
    PENDING --> EXPIRED: TTL exceeded (defaults to REFUSE)
    APPROVED --> CONSUMED: consume_if_valid(matching fingerprint)
    CONSUMED --> [*]
    REJECTED --> [*]
    EXPIRED --> [*]
```

## Local Storage & MongoDB Synchronization

```mermaid
flowchart LR
    W["Local Write (redb txn)"] --> T["Authoritative Tables"]
    W --> O["sync_outbox Table"]
    O -->|"poll every MONGO_SYNC_INTERVAL_SECONDS"| SW["sync_once() Worker"]
    SW --> R["redact_json_value()"]
    R --> M[("MongoDB Atlas (10 collections)")]
    M -->|"ack on success"| DEL["Remove from sync_outbox"]
    M -.->|"error / offline"| KEEP["Retain in sync_outbox"]
```

Auth tables (`auth_*`) **never** enter `sync_outbox`.

## Related Documentation

- [System Architecture](./system-architecture.md)
- [Hook Bridge](../05-integrations/hook-bridge.md)
- [Synchronization](../09-database/synchronization.md)
