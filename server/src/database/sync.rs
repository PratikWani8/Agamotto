use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinHandle;

use crate::database::MongoStore;
use crate::security::redaction::redact_json_value;
use crate::storage::LocalLedger;

const SYNC_BATCH_SIZE: usize = 50;

/// Spawns a background worker that asynchronously mirrors permitted, secret-redacted
/// metadata from the authoritative local redb ledger to MongoDB Atlas.
///
/// Design invariant: security enforcement NEVER waits on MongoDB Atlas.
/// If MongoDB is temporarily offline, entries remain safely queued in the redb outbox.
pub fn spawn_mongo_sync_worker(
    ledger: Arc<LocalLedger>,
    mongo: Option<Arc<MongoStore>>,
    interval_seconds: u64,
) -> Option<JoinHandle<()>> {
    let mongo = mongo?;
    let interval = Duration::from_secs(interval_seconds.max(1));

    Some(tokio::spawn(async move {
        let mut ticker = tokio::time::interval(interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

        loop {
            ticker.tick().await;
            if let Err(err) = sync_once(&ledger, &mongo).await {
                tracing::warn!(error = %err, "background MongoDB sync cycle encountered error");
            }
        }
    }))
}

pub async fn sync_once(ledger: &LocalLedger, mongo: &MongoStore) -> Result<usize, String> {
    if !ledger.is_healthy() {
        return Ok(0);
    }

    let entries = ledger
        .list_outbox_entries(SYNC_BATCH_SIZE)
        .map_err(|e| e.to_string())?;
    if entries.is_empty() {
        return Ok(0);
    }

    let mut acked_keys = Vec::new();
    for entry in entries {
        // Defense in depth: redact any accidental secret patterns before leaving loopback.
        let sanitized = redact_json_value(&entry.payload);
        match mongo
            .sync_document(&entry.collection, &entry.document_id, &sanitized)
            .await
        {
            Ok(()) => acked_keys.push(entry.outbox_key),
            Err(e) => {
                tracing::warn!(
                    collection = %entry.collection,
                    document_id = %entry.document_id,
                    error = %e,
                    "deferring MongoDB sync entry until connectivity recovers"
                );
                break;
            }
        }
    }

    let synced_count = acked_keys.len();
    if !acked_keys.is_empty() {
        ledger
            .remove_outbox_entries(&acked_keys)
            .map_err(|e| e.to_string())?;
    }
    Ok(synced_count)
}
