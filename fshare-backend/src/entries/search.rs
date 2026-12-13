use std::time::Duration;

use axum::{
    Extension, Json,
    extract::{Query, State},
};
use axum_anyhow::ApiResult;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use tracing::info;

use crate::{
    AppState,
    db::entries,
    entries::{AuthStatus, EntryInfo, get_ownerlist},
};

#[derive(Debug, serde::Deserialize)]
pub struct SearchQuery {
    q: String,
}

#[derive(Debug, serde::Serialize)]
pub struct SearchResult {
    entries: Vec<EntryInfo>,
}

pub async fn search_entries(
    State(appstate): State<AppState>,
    Query(SearchQuery { q: query }): Query<SearchQuery>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<Json<SearchResult>> {
    let query_str = query.trim();
    if query_str.is_empty() {
        return Ok(Json(SearchResult { entries: vec![] }));
    }

    info!("raw query: {query_str}");

    let mut query = String::from("%");
    for part in query_str.split_whitespace() {
        query.push_str(part);
        query.push('%');
    }
    info!("parsed query: {query}");

    let ownerlist = get_ownerlist(&auth);


    tokio::time::sleep(Duration::from_secs(1)).await;

    let entries = entries::Entity::find()
        .filter(ownerlist)
        .filter(entries::Column::Name.ilike(query))
        .all(&appstate.db)
        .await?
        .into_iter()
        .map(|e| e.into())
        .collect();
    Ok(Json(SearchResult { entries }))
}
