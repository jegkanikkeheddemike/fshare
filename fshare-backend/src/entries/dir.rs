use axum::{
    Extension, Json,
    extract::{Path, State},
};
use axum_anyhow::ApiResult;
use axum_keycloak_auth::KeycloakAuthStatus;
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::{self},
    ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
    sqlx::types::chrono,
};
use uuid::Uuid;

use crate::{
    AppState, access_key_utils, db::entries, entries::{
        AuthStatus, DirInfo, EntryInfo, OWNERTYPE_PUBLIC, OWNERTYPE_USER, STATUS_READY, assert_logged_in, get_ownerlist, split_name,
    }, not_found,
};

pub async fn get_root_dir(
    appstate: State<AppState>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<Json<DirInfo>> {
    let Json(mut dir) = get_dir(appstate, Path("".into()), Extension(auth.clone())).await?;

    if let KeycloakAuthStatus::Success(_) = auth {
        dir.entries.push(EntryInfo {
            relative_name: "My Files".to_string(),
            parent_dir: "".to_string(),
            is_dir: true,
            mime: None,
            access_key: None,
            has_thumbnail: false,
            is_pending: false,
        });
    }

    return Ok(Json(dir));
}

pub async fn get_dir_entries(
    appstate: &AppState,
    dir_name: &str,
    auth: &AuthStatus,
) -> ApiResult<Vec<entries::Model>> {
    entries::Entity::find()
        .filter(entries::Column::Dir.eq(dir_name))
        .filter(get_ownerlist(auth))
        .order_by_asc(entries::Column::Name)
        .all(&appstate.db)
        .await
        .map_err(|err| axum_anyhow::internal_error("Internal error", &err.to_string()))
}

pub async fn get_dir(
    State(appstate): State<AppState>,
    Path(dir_name): Path<String>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<Json<DirInfo>> {
    let dir_name = dir_name.trim_matches('/');

    let db_entries = get_dir_entries(&appstate, dir_name, &auth).await?;

    let db = &appstate.db;

    let dir: Vec<ApiResult<_>> =
        futures::future::join_all(db_entries.into_iter().map(|e| async move {
            let (mime, access_key) = if e.is_dir {
                (None, None)
            } else {
                let mime = mime_guess::from_path(&e.name)
                    .first()
                    .map(|m| m.essence_str().to_owned());

                if e.owner_type != OWNERTYPE_PUBLIC {
                    // Create access keuy
                    let key = access_key_utils::get_or_create(&e.reference_id, None, db).await?;
                    (mime, Some(key))
                } else {
                    (mime, None)
                }
            };

            Ok(EntryInfo {
                relative_name: e.name,
                parent_dir: e.dir,
                is_dir: e.is_dir,
                mime,
                access_key,
                has_thumbnail: e.thumbnail_path.is_some(),
                is_pending: e.status != STATUS_READY,
            })
        }))
        .await;

    let dir = dir.into_iter().collect::<ApiResult<Vec<_>>>()?;

    return Ok(Json(DirInfo { entries: dir }));
}

pub async fn get_dir_info(
    path: &str,
    appstate: &AppState,
    auth: &AuthStatus,
) -> ApiResult<(String, String)> {
    match path {
        "" => Ok((OWNERTYPE_PUBLIC.to_string(), OWNERTYPE_PUBLIC.to_string())),
        "My Files" => {
            let token = assert_logged_in(auth)?;
            Ok((token.subject.clone(), OWNERTYPE_USER.to_string()))
        }
        _ => {
            let (parent_dir, parent_name) = split_name(path);

            let dir_entry = entries::Entity::find()
                .filter(get_ownerlist(&auth))
                .filter(entries::Column::Dir.eq(parent_dir))
                .filter(entries::Column::Name.eq(parent_name))
                .filter(entries::Column::IsDir.eq(true))
                .one(&appstate.db)
                .await?
                .ok_or_else(|| not_found())?;
            Ok((dir_entry.owner, dir_entry.owner_type))
        }
    }
}

pub async fn mkdir(
    State(appstate): State<AppState>,
    Path(file_path): Path<String>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<()> {
    let (dir, name) = split_name(&file_path);

    let token = assert_logged_in(&auth)?;
    let (owner, owner_type) = get_dir_info(dir, &appstate, &auth).await?;

    entries::ActiveModel {
        owner: ActiveValue::Set(owner),
        dir: ActiveValue::Set(dir.to_owned()),
        name: ActiveValue::Set(name.to_owned()),
        owner_type: ActiveValue::Set(owner_type),
        is_dir: ActiveValue::Set(true),
        creator: ActiveValue::Set(token.subject.clone()),
        storage_path: ActiveValue::NotSet,
        thumbnail_path: ActiveValue::NotSet,
        created_at: ActiveValue::Set(chrono::Local::now().naive_local()),
        reference_id: ActiveValue::Set(Uuid::now_v7().to_string()),
        status: ActiveValue::NotSet,
    }
    .insert(&appstate.db)
    .await?;

    Ok(())
}
