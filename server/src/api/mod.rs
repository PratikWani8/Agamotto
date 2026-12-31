pub mod handlers;
pub mod middleware;
pub mod openapi;
pub mod routes;

use std::sync::Arc;
use std::time::Duration;

use axum::http::{header, HeaderName, HeaderValue, Method};
use axum::middleware as axum_mw;
use axum::Router;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::api::middleware::{rate_limit_middleware, security_headers_middleware, RateLimiter};
use crate::api::routes::build_api_routes;
use crate::auth::middleware::auth_and_rbac_middleware;
use crate::auth::AuthService;
use crate::security::SecurityEngine;

#[derive(Clone)]
pub struct AppState {
    pub engine: Arc<SecurityEngine>,
    pub auth: Arc<AuthService>,
    pub rate_limiter: RateLimiter,
}

impl AppState {
    pub fn new(engine: Arc<SecurityEngine>) -> Self {
        let rate_limiter = RateLimiter::new(engine.config.rate_limit_per_minute);
        let auth = Arc::new(AuthService::new(
            engine.config.auth.clone(),
            Arc::clone(&engine.ledger),
            engine.config.policy_version.clone(),
        ));
        Self {
            engine,
            auth,
            rate_limiter,
        }
    }
}

pub fn build_router(state: AppState) -> Router {
    let cors_origins: Vec<HeaderValue> = state
        .engine
        .config
        .cors_origins
        .iter()
        .filter_map(|origin| origin.parse::<HeaderValue>().ok())
        .collect();

    let allowed_headers = [
        header::AUTHORIZATION,
        header::CONTENT_TYPE,
        header::ACCEPT,
        HeaderName::from_static("x-api-key"),
        HeaderName::from_static("x-csrf-token"),
    ];
    let allowed_methods = [
        Method::GET,
        Method::POST,
        Method::PUT,
        Method::PATCH,
        Method::DELETE,
        Method::OPTIONS,
    ];

    let cors = if state.engine.config.cors_origins.iter().any(|o| o == "*")
        && !state.engine.config.auth.enabled
    {
        CorsLayer::new()
            .allow_origin(AllowOrigin::any())
            .allow_methods(allowed_methods)
            .allow_headers(allowed_headers)
    } else {
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(cors_origins))
            .allow_methods(allowed_methods)
            .allow_headers(allowed_headers)
            .allow_credentials(true)
    };

    let body_limit = state.engine.config.max_request_body_bytes;
    let request_timeout = Duration::from_secs(state.engine.config.hook_timeout_seconds.max(15));

    build_api_routes()
        .layer(axum_mw::from_fn_with_state(
            state.clone(),
            auth_and_rbac_middleware,
        ))
        .layer(axum_mw::from_fn_with_state(
            state.clone(),
            rate_limit_middleware,
        ))
        .layer(axum_mw::from_fn(security_headers_middleware))
        .layer(RequestBodyLimitLayer::new(body_limit))
        .layer(TimeoutLayer::with_status_code(
            axum::http::StatusCode::REQUEST_TIMEOUT,
            request_timeout,
        ))
        .layer(cors)
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
