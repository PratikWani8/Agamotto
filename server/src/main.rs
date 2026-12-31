use std::net::SocketAddr;
use std::sync::Arc;

use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use agamotto_server::api::{build_router, AppState};
use agamotto_server::config::AppConfig;
use agamotto_server::database::{spawn_mongo_sync_worker, MongoStore};
use agamotto_server::security::SecurityEngine;
use agamotto_server::storage::LocalLedger;
use agamotto_server::websocket::EventBroadcaster;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,agamotto_server=info"));
    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(false)
        .init();

    let config = AppConfig::from_env()?;
    tracing::info!(summary = %config.redacted_summary(), "starting Agamotto security engine");

    // 1. Open authoritative local redb ledger (required for fail-closed operation).
    let ledger = Arc::new(LocalLedger::open(
        &config.local_data_dir,
        &config.policy_version,
    )?);
    tracing::info!(path = %ledger.path().display(), "local authoritative redb ledger ready");

    // 2. Connect to MongoDB Atlas asynchronously if configured; never block local security if offline.
    let mongo = match config.mongodb_uri.as_deref() {
        Some(uri) => match MongoStore::connect(uri, &config.mongodb_database).await {
            Ok(store) => {
                tracing::info!(db = %config.mongodb_database, "connected to MongoDB Atlas");
                Some(Arc::new(store))
            }
            Err(err) => {
                tracing::warn!(
                    error = %err,
                    "MongoDB Atlas unreachable at startup; continuing in offline local-enforcement mode"
                );
                None
            }
        },
        None => {
            tracing::info!("MONGODB_URI not configured; running in offline local-enforcement mode");
            None
        }
    };

    // 3. Start background MongoDB metadata sync worker if Atlas connected.
    let sync_handle = spawn_mongo_sync_worker(
        Arc::clone(&ledger),
        mongo.clone(),
        config.mongo_sync_interval_seconds,
    );

    // 4. Construct core deterministic SecurityEngine and WebSocket broadcaster.
    let broadcaster = EventBroadcaster::new();
    let engine = Arc::new(SecurityEngine::new(
        config.clone(),
        Arc::clone(&ledger),
        mongo,
        broadcaster,
    )?);

    // 5. Build AppState and provision initial admin account if configured & ledger has no users.
    let state = AppState::new(engine);
    state.auth.bootstrap_initial_admin()?;

    // 6. Build Axum router with auth, RBAC, CSRF, rate limiting, CORS, body limits, timeouts, and security headers.
    let app = build_router(state);
    let addr = SocketAddr::new(config.host, config.port);
    let listener = TcpListener::bind(addr).await?;
    tracing::info!(
        listen = %addr,
        api_base = %format!("http://{addr}/api/v1"),
        ws_url = %format!("ws://{addr}/ws"),
        openapi = %format!("http://{addr}/api/v1/openapi.json"),
        "Agamotto server listening"
    );

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    if let Some(handle) = sync_handle {
        handle.abort();
    }

    tracing::info!("Agamotto server shut down cleanly");
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        let mut sig = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler");
        sig.recv().await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
