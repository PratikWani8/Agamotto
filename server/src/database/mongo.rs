use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use mongodb::bson::{doc, Document};
use mongodb::options::{ClientOptions, IndexOptions, ReplaceOptions};
use mongodb::{Client, Collection, Database, IndexModel};

use crate::errors::{AgamottoError, AppResult};

pub const COLLECTIONS: &[&str] = &[
    "agents",
    "sessions",
    "sources",
    "files",
    "lineage",
    "decisions",
    "approvals",
    "audit_events",
    "policies",
    "integrations",
];

/// Optional hosted MongoDB Atlas metadata mirror.
/// Never stores source code, `.env` contents, or secret values.
/// Local enforcement continues unaffected if Atlas is unreachable.
pub struct MongoStore {
    client: Client,
    db: Database,
    connected: AtomicBool,
}

impl MongoStore {
    pub async fn connect(uri: &str, database_name: &str) -> AppResult<Self> {
        let mut opts = ClientOptions::parse(uri)
            .await
            .map_err(|e| AgamottoError::Database(format!("Invalid MONGODB_URI: {e}")))?;
        opts.app_name = Some("agamotto-server".to_string());
        opts.server_selection_timeout = Some(Duration::from_secs(5));
        opts.connect_timeout = Some(Duration::from_secs(5));

        let client = Client::with_options(opts)
            .map_err(|e| AgamottoError::Database(format!("MongoDB client init failed: {e}")))?;
        let db = client.database(database_name);

        let store = Self {
            client,
            db,
            connected: AtomicBool::new(false),
        };
        store.ping().await?;
        store.ensure_schema_and_indexes().await?;
        Ok(store)
    }

    pub async fn ping(&self) -> AppResult<()> {
        let result = self.db.run_command(doc! { "ping": 1 }).await;
        match result {
            Ok(_) => {
                self.connected.store(true, Ordering::SeqCst);
                Ok(())
            }
            Err(e) => {
                self.connected.store(false, Ordering::SeqCst);
                Err(AgamottoError::Database(format!("MongoDB ping failed: {e}")))
            }
        }
    }

    pub fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn database(&self) -> &Database {
        &self.db
    }

    /// Creates collections with lightweight JSON Schema validators (Atlas M0 compatible)
    /// and all required indexes. Does not rely on multi-document transaction topologies.
    pub async fn ensure_schema_and_indexes(&self) -> AppResult<()> {
        let existing = self.db.list_collection_names().await.unwrap_or_default();

        for name in COLLECTIONS {
            if !existing.iter().any(|c| c == name) {
                let validator = collection_validator(name);
                let cmd = doc! {
                    "create": *name,
                    "validator": validator,
                    "validationLevel": "moderate",
                    "validationAction": "error",
                };
                if let Err(e) = self.db.run_command(cmd).await {
                    tracing::warn!(collection = %name, error = %e, "could not create validated collection; falling back to plain create");
                    let _ = self.db.create_collection(*name).await;
                }
            }
        }

        // Unique agent_id
        self.create_index(
            "agents",
            doc! { "agent_id": 1 },
            Some(IndexOptions::builder().unique(true).build()),
        )
        .await?;

        // Unique session_id
        self.create_index(
            "sessions",
            doc! { "session_id": 1 },
            Some(IndexOptions::builder().unique(true).build()),
        )
        .await?;

        // Workspace + relative_path unique file identity
        self.create_index(
            "files",
            doc! { "workspace_id": 1, "relative_path": 1 },
            Some(IndexOptions::builder().unique(true).build()),
        )
        .await?;
        self.create_index(
            "files",
            doc! { "file_id": 1 },
            Some(IndexOptions::builder().unique(true).build()),
        )
        .await?;

        // Source identifiers
        self.create_index(
            "sources",
            doc! { "source_id": 1 },
            Some(IndexOptions::builder().unique(true).build()),
        )
        .await?;
        self.create_index("sources", doc! { "source_identifier": 1 }, None)
            .await?;

        // Lineage parent & child identifiers
        self.create_index("lineage", doc! { "parent_id": 1, "child_id": 1 }, None)
            .await?;
        self.create_index("lineage", doc! { "workspace_id": 1, "timestamp": -1 }, None)
            .await?;

        // Decision timestamps
        self.create_index(
            "decisions",
            doc! { "decision_id": 1 },
            Some(IndexOptions::builder().unique(true).build()),
        )
        .await?;
        self.create_index("decisions", doc! { "timestamp": -1 }, None)
            .await?;

        // Pending approval status
        self.create_index(
            "approvals",
            doc! { "approval_id": 1 },
            Some(IndexOptions::builder().unique(true).build()),
        )
        .await?;
        self.create_index("approvals", doc! { "status": 1, "expires_at": 1 }, None)
            .await?;

        // Audit event sequence numbers
        self.create_index(
            "audit_events",
            doc! { "sequence": 1 },
            Some(IndexOptions::builder().unique(true).build()),
        )
        .await?;
        self.create_index(
            "audit_events",
            doc! { "event_id": 1 },
            Some(IndexOptions::builder().unique(true).build()),
        )
        .await?;

        // Policies & integrations
        self.create_index(
            "policies",
            doc! { "policy_id": 1 },
            Some(IndexOptions::builder().unique(true).build()),
        )
        .await?;
        self.create_index(
            "integrations",
            doc! { "integration_id": 1 },
            Some(IndexOptions::builder().unique(true).build()),
        )
        .await?;

        Ok(())
    }

    async fn create_index(
        &self,
        collection_name: &str,
        keys: Document,
        options: Option<IndexOptions>,
    ) -> AppResult<()> {
        let coll: Collection<Document> = self.db.collection(collection_name);
        let model = IndexModel::builder().keys(keys).options(options).build();
        coll.create_index(model).await.map_err(|e| {
            AgamottoError::Database(format!(
                "Failed to create index on '{collection_name}': {e}"
            ))
        })?;
        Ok(())
    }

    /// Upserts a metadata document into MongoDB Atlas.
    /// Audit events are insert-only at the application layer to protect append-only semantics.
    pub async fn sync_document(
        &self,
        collection_name: &str,
        document_id: &str,
        payload: &serde_json::Value,
    ) -> AppResult<()> {
        let mut doc = mongodb::bson::to_document(payload).map_err(|e| {
            AgamottoError::Database(format!("Failed to convert payload to BSON: {e}"))
        })?;
        doc.insert("_id", document_id);

        let coll: Collection<Document> = self.db.collection(collection_name);

        if collection_name == "audit_events" {
            match coll.insert_one(doc).await {
                Ok(_) => {
                    self.connected.store(true, Ordering::SeqCst);
                    Ok(())
                }
                Err(e) => {
                    // Duplicate key means the immutable audit event was already synced.
                    if e.to_string().contains("E11000") {
                        self.connected.store(true, Ordering::SeqCst);
                        return Ok(());
                    }
                    self.connected.store(false, Ordering::SeqCst);
                    Err(AgamottoError::Database(format!(
                        "Audit event sync failed: {e}"
                    )))
                }
            }
        } else {
            let options = ReplaceOptions::builder().upsert(true).build();
            coll.replace_one(doc! { "_id": document_id }, doc)
                .with_options(options)
                .await
                .map_err(|e| {
                    self.connected.store(false, Ordering::SeqCst);
                    AgamottoError::Database(format!("Sync to '{collection_name}' failed: {e}"))
                })?;
            self.connected.store(true, Ordering::SeqCst);
            Ok(())
        }
    }
}

fn collection_validator(name: &str) -> Document {
    let required: Vec<&str> = match name {
        "agents" => vec!["agent_id", "name", "agent_type", "workspace_id"],
        "sessions" => vec!["session_id", "agent_id", "workspace_id", "taint_state"],
        "sources" => vec![
            "source_id",
            "source_type",
            "source_identifier",
            "trust_classification",
        ],
        "files" => vec!["file_id", "workspace_id", "relative_path", "taint_state"],
        "lineage" => vec!["lineage_id", "workspace_id", "parent_id", "child_id"],
        "decisions" => vec!["decision_id", "action", "taint_state", "blast_radius"],
        "approvals" => vec!["approval_id", "decision_id", "status", "expires_at"],
        "audit_events" => vec!["event_id", "sequence", "previous_hash", "current_hash"],
        "policies" => vec!["policy_id", "version", "taint_state", "blast_radius"],
        "integrations" => vec!["integration_id", "agent_type", "workspace_id"],
        _ => vec![],
    };
    doc! {
        "$jsonSchema": {
            "bsonType": "object",
            "required": required,
        }
    }
}
