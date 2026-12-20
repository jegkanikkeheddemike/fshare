use axum::{
    Extension, Json,
    extract::{Query, State},
};
use axum_anyhow::ApiResult;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
use tracing::error;

use crate::{
    AppState, access_key_utils,
    db::entries,
    entries::{AuthStatus, EntryInfo, OWNERTYPE_PUBLIC, get_ownerlist},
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

    let mut query = String::from("%");
    for part in query_str.split_whitespace() {
        query.push_str(part);
        query.push('%');
    }

    let ownerlist = get_ownerlist(&auth);

    let entry_models = entries::Entity::find()
        .filter(ownerlist)
        .filter(entries::Column::Name.ilike(query))
        .all(&appstate.db)
        .await?;

    let entry_results: Vec<ApiResult<EntryInfo>> =
        futures::future::join_all(entry_models.into_iter().map(|e| async {
            if e.owner_type == OWNERTYPE_PUBLIC {
                return Ok(e.into());
            }
            let key = access_key_utils::get_or_create(&e.reference_id, None, &appstate.db).await?;
            let mut entryinfo: EntryInfo = e.into();
            entryinfo.access_key = Some(key);
            Ok(entryinfo)
        }))
        .await;

    let entries = entry_results
        .into_iter()
        .filter_map(|res| match res {
            Ok(e) => Some(e),
            Err(err) => {
                error!("Failed to get or create access key for search result with err: {err:?}");
                None
            }
        })
        .collect();

    Ok(Json(SearchResult { entries }))
}
