use axum::{
    Json, Router,
    extract::{Path, Query},
    routing::get,
};
use dbase_shared::{ArchiveFile, HealthResponse, UpdateCycle};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Pagination {
    pub page: Option<usize>,
    pub limit: Option<usize>,
}

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

pub async fn get_cycles() -> Json<Vec<UpdateCycle>> {
    Json(Vec::new())
}

pub async fn get_cycle_files(Path(cycle_id): Path<String>) -> Json<Vec<ArchiveFile>> {
    Json(Vec::new())
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
    pub limit: Option<usize>,
}

pub async fn search_companies(Query(query): Query<SearchQuery>) -> Json<Vec<serde_json::Value>> {
    Json(Vec::new())
}

pub async fn get_company(Path(cnpj): Path<String>) -> Json<Option<serde_json::Value>> {
    Json(None)
}

pub fn create_router() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/cycles", get(get_cycles))
        .route("/api/cycles/:id/files", get(get_cycle_files))
        .route("/api/companies/search", get(search_companies))
        .route("/api/companies/:id", get(get_company))
}
