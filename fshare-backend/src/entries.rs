use std::time::Duration;

use aws_sdk_s3::presigning::PresigningConfig;
use axum::{
    Extension, Json,
    body::Body,
    extract::{Path, Query, Request, State},
    http::{HeaderMap, HeaderValue, header},
    response::IntoResponse,
};
use axum_anyhow::ApiResult;
use axum_keycloak_auth::{
    KeycloakAuthStatus,
    decode::{KeycloakToken, ProfileAndEmail},
};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::{self, Set},
    ColumnTrait, Condition, EntityTrait, ModelTrait, QueryFilter, QueryOrder,
    sqlx::types::chrono,
};
use thumbnails::Thumbnailer;
use tower::ServiceExt;
use tower_http::services::ServeFile;
use tracing::{error, info};
use uuid::Uuid;

use crate::{
    AppState, access_key_utils,
    db::{access_keys, entries},
    not_found, storage,
};

const STATUS_PENDING: &'static str = "PENDING";
const STATUS_READY: &'static str = "READY";

#[derive(Debug, serde::Serialize)]
pub struct EntryInfo {
    relative_name: String,
    is_dir: bool,
    mime: Option<String>,
    access_key: Option<String>,
}

#[derive(Debug, serde::Serialize)]
pub struct DirInfo {
    entries: Vec<EntryInfo>,
}

pub async fn get_root_dir(
    appstate: State<AppState>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<Json<DirInfo>> {
    let Json(mut dir) = get_dir(appstate, Path("".into()), Extension(auth.clone())).await?;

    if let KeycloakAuthStatus::Success(_) = auth {
        dir.entries.push(EntryInfo {
            relative_name: "My Files".to_string(),
            is_dir: true,
            mime: None,
            access_key: None,
        });
    }

    return Ok(Json(dir));
}

const OWNERTYPE_USER: &'static str = "user";
const OWNERTYPE_PUBLIC: &'static str = "public";
#[allow(unused)]
const OWNERTYPE_OIDC_GROUP: &'static str = "oidc_group";
#[allow(unused)]
const OWNERTYPE_SHARED_DIR: &'static str = "shared_dir";

fn get_ownerlist(auth: &AuthStatus) -> Condition {
    let public_cond = Condition::all()
        .add(entries::Column::Owner.eq(OWNERTYPE_PUBLIC))
        .add(entries::Column::OwnerType.eq(OWNERTYPE_PUBLIC));

    if let KeycloakAuthStatus::Success(auth) = auth {
        let user_cond = Condition::all()
            .add(entries::Column::Owner.eq(&auth.subject))
            .add(entries::Column::OwnerType.eq(OWNERTYPE_USER));

        return Condition::any().add(public_cond).add(user_cond);
    }

    public_cond
}

fn split_name<'a>(path: &'a str) -> (&'a str, &'a str) {
    match path.rsplit_once("/") {
        Some((dir, file)) => (dir, file),
        None => {
            // In root dir
            ("", path.trim_end_matches('/'))
        }
    }
}

fn data_path(path: &str) -> String {
    format!("/data/{path}")
}

async fn get_dir_entries(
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
                is_dir: e.is_dir,
                mime,
                access_key,
            })
        }))
        .await;

    let dir = dir.into_iter().collect::<ApiResult<Vec<_>>>()?;

    return Ok(Json(DirInfo { entries: dir }));
}

#[derive(Debug, serde::Deserialize)]
pub struct MaybeAccessKey {
    access_key: Option<String>,
}

pub async fn get_file(
    State(appstate): State<AppState>,
    Path(path): Path<String>,
    headers: HeaderMap,
    Query(maybe_access_key): Query<MaybeAccessKey>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<impl IntoResponse> {
    let (dir, name) = split_name(&path);

    let file_entry = match maybe_access_key.access_key {
        Some(access_key) => {
            access_key_utils::get_entry_from_key(&path, &access_key, &appstate.db).await?
        }
        None => {
            // Lookup with personal rights
            entries::Entity::find()
                .filter(entries::Column::Dir.eq(dir))
                .filter(entries::Column::Name.eq(name))
                .filter(get_ownerlist(&auth))
                .one(&appstate.db)
                .await?
                .ok_or_else(|| not_found())?
        }
    };

    let storage_path = match (file_entry.is_dir, &file_entry.storage_path) {
        (false, Some(storage_path)) => storage_path,
        (true, None) => {
            // Is dir
            return Err(not_found());
        }
        _ => {
            error!("Inconsisdent data for entry: {file_entry:#?}");
            return Err(axum_anyhow::internal_error(
                "Internal error",
                "Try again later",
            ));
        }
    };

    let range_header = headers.get(header::RANGE);

    let mut resp = storage::get_storage_response(&storage_path, &appstate, range_header).await?;

    resp.headers_mut()
        .insert("Cache-Control", HeaderValue::from_str("no-cache").unwrap());

    Ok(resp)
}

pub async fn get_thumbnail(
    State(appstate): State<AppState>,
    Path(path): Path<String>,
    Extension(auth): Extension<AuthStatus>,
    request: Request,
) -> ApiResult<impl IntoResponse> {
    let (dir, name) = split_name(&path);

    let file = entries::Entity::find()
        .filter(entries::Column::Dir.eq(dir))
        .filter(entries::Column::Name.eq(name))
        .filter(get_ownerlist(&auth))
        .one(&appstate.db)
        .await?;

    let Some(file_entry) = file else {
        return Err(not_found());
    };

    let Some(thumbnail_path) = file_entry.thumbnail_path else {
        return Err(not_found());
    };
    return Ok(ServeFile::new(data_path(&thumbnail_path))
        .oneshot(request)
        .await?);
}

fn assert_logged_in(auth: &AuthStatus) -> ApiResult<&KeycloakToken<String, ProfileAndEmail>> {
    match auth {
        KeycloakAuthStatus::Success(keycloak_token) => Ok(keycloak_token),
        KeycloakAuthStatus::Failure(_) => Err(axum_anyhow::forbidden("Forbidden", "Not logged in")),
    }
}

type AuthStatus = KeycloakAuthStatus<String, ProfileAndEmail>;

async fn get_dir_info(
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

async fn delete_recursive(appstate: &AppState, path: String, auth: &AuthStatus) -> ApiResult<()> {
    let (dir, name) = split_name(&path);

    let entry = entries::Entity::find()
        .filter(entries::Column::Dir.eq(dir))
        .filter(entries::Column::Name.eq(name))
        .filter(get_ownerlist(&auth))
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
        let child_entries = get_dir_entries(appstate, &path, auth).await?;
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
            tokio::fs::remove_file(data_path(&storage_path)).await?;
        }
        if let Some(thumbnail_path) = thumbnail_path {
            tokio::fs::remove_file(data_path(&thumbnail_path)).await?;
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

#[derive(Debug, serde::Serialize)]
pub struct UploadInfo {
    upload_url: String,
    reference_id: String,
}

pub async fn init_upload(
    State(appstate): State<AppState>,
    Path(path): Path<String>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<Json<UploadInfo>> {
    let (dir, name) = split_name(&path);
    let token = assert_logged_in(&auth)?;
    let (owner, owner_type) = get_dir_info(dir, &appstate, &auth).await?;

    let file_ext = name.rfind(".").map(|u| &name[u..]).unwrap_or("");

    let storage_path = format!("{}{}", Uuid::now_v7(), file_ext);

    let reference_id = Uuid::now_v7().to_string();

    //TODO: Upsert
    entries::ActiveModel {
        owner: ActiveValue::Set(owner),
        dir: ActiveValue::Set(dir.into()),
        name: ActiveValue::Set(name.into()),
        owner_type: ActiveValue::Set(owner_type),
        is_dir: ActiveValue::Set(false),
        creator: ActiveValue::Set(token.subject.clone()),
        storage_path: ActiveValue::Set(Some(storage_path.clone())),
        thumbnail_path: ActiveValue::NotSet,
        created_at: ActiveValue::Set(chrono::Local::now().naive_local()),
        reference_id: ActiveValue::Set(reference_id.clone()),
        status: ActiveValue::Set(STATUS_PENDING.to_string()),
    }
    .insert(&appstate.db)
    .await?;

    let signature = appstate
        .s3_public_client
        .put_object()
        .bucket(appstate.s3_bucket)
        .key(storage_path)
        .presigned(
            PresigningConfig::builder()
                .expires_in(Duration::from_mins(1))
                .build()
                .unwrap(),
        )
        .await?;

    Ok(Json(UploadInfo {
        upload_url: signature.uri().to_string(),
        reference_id,
    }))
}

#[allow(unused)]
const THUMBNAIL_MAX_WH: (u32, u32) = (120, 80);

pub async fn finish_upload(
    State(appstate): State<AppState>,
    Path(path): Path<String>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<()> {
    let (dir, name) = split_name(&path);

    let entry = entries::Entity::find()
        .filter(entries::Column::Dir.eq(dir))
        .filter(entries::Column::Name.eq(name))
        .filter(get_ownerlist(&auth))
        .one(&appstate.db)
        .await?
        .ok_or_else(|| not_found())?;

    let mut active_model = entries::ActiveModel::from(entry);
    active_model.status = ActiveValue::Set(STATUS_READY.to_string());
    active_model.update(&appstate.db).await?;

    info!("Thumbnails temp disabled!");

    /*

    let thumbnail_path = format!("{storage_path}.thumbnail.png");
    let thumbnail_path_clone = thumbnail_path.clone();

    let mut thumbnailer = Thumbnailer::new(THUMBNAIL_MAX_WH.0, THUMBNAIL_MAX_WH.1);
    thumbnailer.allow_any_rotation();

    let thumb_res: anyhow::Result<()> = tokio::task::spawn_blocking(move || {
        let thumb = thumbnailer.get(data_path(&storage_path))?;
        info!("Saving thumbnail to {}", data_path(&thumbnail_path_clone));
        thumb.save(data_path(&thumbnail_path_clone))?;

        Ok(())
    })
    .await
    .unwrap();

    match thumb_res {
        Ok(_) => {
            let mut model: entries::ActiveModel = entry.into();
            model.thumbnail_path = Set(Some(thumbnail_path));
            entries::Entity::update(model).exec(&appstate.db).await?;
        }
        Err(err) => {
            info!("Failed to create or save thumbnail for {dir}/{name} with {err}");
        }
    }*/
    Ok(())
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
