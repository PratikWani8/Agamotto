use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ResponseMeta {
    pub timestamp: DateTime<Utc>,
}

impl ResponseMeta {
    pub fn now() -> Self {
        Self {
            timestamp: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PaginatedMeta {
    pub page: u64,
    pub limit: u64,
    pub total: u64,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub data: T,
    pub meta: ResponseMeta,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data,
            meta: ResponseMeta::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PaginatedResponse<T: Serialize> {
    pub success: bool,
    pub data: Vec<T>,
    pub meta: PaginatedMeta,
}

impl<T: Serialize> PaginatedResponse<T> {
    pub fn from_items(all: Vec<T>, page: u64, limit: u64) -> Self {
        let safe_limit = limit.clamp(1, 200);
        let safe_page = page.max(1);
        let total = all.len() as u64;
        let start = ((safe_page - 1) * safe_limit) as usize;
        let items = if start >= all.len() {
            Vec::new()
        } else {
            all.into_iter()
                .skip(start)
                .take(safe_limit as usize)
                .collect()
        };
        Self {
            success: true,
            data: items,
            meta: PaginatedMeta {
                page: safe_page,
                limit: safe_limit,
                total,
                timestamp: Utc::now(),
            },
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct PaginationQuery {
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_limit")]
    pub limit: u64,
}

fn default_page() -> u64 {
    1
}

fn default_limit() -> u64 {
    20
}

impl PaginationQuery {
    pub fn normalized(&self) -> (u64, u64) {
        (self.page.max(1), self.limit.clamp(1, 200))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub database: String,
    pub security_engine: String,
}
