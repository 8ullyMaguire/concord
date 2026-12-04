//! The catalogue reads: project list and one project (step 3, ADR 0014).
//!
//! The POST on `/api/v1/projects` stays with project creation in `lib.rs`;
//! axum merges the methods for the same path (D-20).

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Json, Router,
};
use polaris_core::ApiError;
use crate::pagination::PageQuery;
use serde_json::Value;

use crate::{bearer_user, internal, AppState};

/// `GET /api/v1/projects` — the catalogue, **as the caller may see it**.
///
/// The filter is a store query rather than a post-read `readable()` loop, because a list that is narrowed after
/// it is built is a list that can be returned whole by the next caller who forgets the loop; `readable_for` and
/// `list_readable_projects` express the same rule in the same place. The 2026-12-04 audit measured this route
/// naming a private project to an anonymous caller.
async fn list_projects(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(page_query): Query<PageQuery>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let page = page_query.valid().map_err(ApiError::invalid_request)?;
    let user = bearer_user(&state, &headers).await?;
    let projects = concord_db::projects::list_readable_projects(&state.pool, user.map(|user| user.id))
        .await
        .map_err(internal)?;
    Ok(crate::pagination::catalog_json(projects, &page)?)
}

async fn get_project(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<concord_db::projects::Project>, ApiError> {
    match concord_db::projects::project_by_slug(&state.pool, &slug)
        .await
        .map_err(internal)?
    {
        Some(project) => Ok(Json(project)),
        None => Err(ApiError::not_found(format!("project {slug}"))),
    }
}


/// The two catalogue reads, typed on `AppState` (D-18).
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/v1/projects", axum::routing::get(list_projects))
        .route("/api/v1/projects/{slug}", axum::routing::get(get_project))
}
