use axum::{
    Extension, Json,
    extract::{Path, State},
};
use axum_anyhow::ApiResult;

use sea_orm::{
    ActiveValue::{self},
    ColumnTrait, EntityTrait, ModelTrait, QueryFilter,
};

use crate::{
    AppState,
    db::{access_keys, entries},
    entries::{
        AuthStatus,
        dir::{get_dir_entries, get_dir_info},
        get_ownerlist, split_name,
    },
    not_found, storage,
};

async fn delete_recursive(appstate: &AppState, path: String, auth: &AuthStatus) -> ApiResult<()> {
    let (dir, name) = super::split_name(&path);

    let entry = entries::Entity::find()
        .filter(entries::Column::Dir.eq(dir))
        .filter(entries::Column::Name.eq(name))
        .filter(super::get_ownerlist(&auth))
        .one(&appstate.db)
        .await?
        .ok_or_else(|| not_found())?;

    // Delete access_keys
    access_keys::Entity::delete_many()
        .filter(access_keys::Column::EntryReference.eq(&entry.reference_id))
        .exec(&appstate.db)
        .await?;

    let is_dir = entry.is_dir;
    if is_dir {
        // Delete children
        let child_entries = super::dir::get_dir_entries(appstate, &path, auth).await?;
        let results = futures::future::join_all(child_entries.into_iter().map(|e| async move {
            delete_recursive(&appstate, format!("{}/{}", e.dir, e.name), auth).await
        }))
        .await;
        for r in results {
            r?;
        }
    }

    let storage_path = entry.storage_path.clone();
    let thumbnail_path = entry.thumbnail_path.clone();

    entry.delete(&appstate.db).await?;

    if !is_dir {
        if let Some(storage_path) = storage_path {
            storage::delete_file(&storage_path, appstate).await?;
        }
        if let Some(thumbnail_path) = thumbnail_path {
            storage::delete_file(&thumbnail_path, appstate).await?;
        }
    }
    Ok(())
}

pub async fn delete(
    State(appstate): State<AppState>,
    Path(path): Path<String>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<()> {
    delete_recursive(&appstate, path, &auth).await
}

#[derive(Debug, serde::Deserialize)]
pub struct RenameRequest {
    new_name: String,
}

pub async fn rename(
    State(appstate): State<AppState>,
    Path(path): Path<String>,
    Extension(auth): Extension<AuthStatus>,
    Json(RenameRequest { new_name }): Json<RenameRequest>,
) -> ApiResult<()> {
    if new_name.contains('/') {
        return Err(axum_anyhow::bad_request(
            "Invalid filename",
            "New filename cannot contain '/'",
        ));
    }

    let (dir, name) = split_name(&path);

    let entry = entries::Entity::find()
        .filter(entries::Column::Dir.eq(dir))
        .filter(entries::Column::Name.eq(name))
        .filter(get_ownerlist(&auth))
        .one(&appstate.db)
        .await?
        .ok_or_else(|| not_found())?;

    let active_model = entries::ActiveModel {
        name: ActiveValue::Set(new_name),
        ..Default::default()
    };

    entries::Entity::update_many()
        .set(active_model)
        .filter(entries::Column::Dir.eq(entry.dir))
        .filter(entries::Column::Name.eq(entry.name))
        .filter(entries::Column::Owner.eq(entry.owner))
        .exec(&appstate.db)
        .await?;

    Ok(())
}

#[derive(Debug, serde::Deserialize)]
pub struct MoveRequest {
    new_dir: String,
}

pub async fn move_entry(
    State(appstate): State<AppState>,
    Path(path): Path<String>,
    Extension(auth): Extension<AuthStatus>,
    Json(MoveRequest { new_dir }): Json<MoveRequest>,
) -> ApiResult<()> {
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    let (owner, owner_type) = get_dir_info(&new_dir, &appstate, &auth).await?;

    move_recursive(&auth, &appstate, &path, &new_dir, &owner, &owner_type).await
}

async fn move_recursive(
    auth: &AuthStatus,
    appstate: &AppState,
    path: &str,
    new_dir: &str,
    owner: &str,
    owner_type: &str,
) -> ApiResult<()> {
    let (dir, name) = split_name(&path);

    let entry = entries::Entity::find()
        .filter(entries::Column::Dir.eq(dir))
        .filter(entries::Column::Name.eq(name))
        .filter(get_ownerlist(&auth))
        .one(&appstate.db)
        .await?
        .ok_or_else(|| not_found())?;

    let active_model = entries::ActiveModel {
        dir: ActiveValue::Set(new_dir.to_string()),
        owner: ActiveValue::Set(owner.to_string()),
        owner_type: ActiveValue::Set(owner_type.to_string()),
        ..Default::default()
    };

    entries::Entity::update_many()
        .set(active_model)
        .filter(entries::Column::Dir.eq(entry.dir))
        .filter(entries::Column::Name.eq(entry.name))
        .filter(entries::Column::Owner.eq(entry.owner))
        .exec(&appstate.db)
        .await?;

    if !entry.is_dir {
        return Ok(());
    }

    let children = get_dir_entries(appstate, path, auth).await?;

    let results = futures::future::join_all(children.into_iter().map(|c| async move {
        let old_path = format!("{path}/{}", &c.name);
        let new_dir = format!("{new_dir}/{name}");
        move_recursive(auth, appstate, &old_path, &new_dir, owner, owner_type).await
    }))
    .await;

    for r in results {
        r?;
    }

    Ok(())
}
