use std::{collections::HashMap, time::Duration};

use aws_sdk_s3::presigning::PresigningConfig;
use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::IntoResponse,
};
use axum_anyhow::ApiResult;
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::{self},
    ColumnTrait, EntityTrait, QueryFilter, SqlErr,
    sqlx::types::chrono,
};
use thumbnails::Thumbnailer;
use tracing::{error, info};
use uuid::Uuid;

use crate::{
    AppState, access_key_utils,
    db::entries,
    entries::{
        AuthStatus, STATUS_PENDING, STATUS_READY, assert_logged_in, dir::get_dir_info,
        get_ownerlist, split_name,
    },
    not_found, storage,
};

#[derive(Debug, serde::Deserialize)]
pub struct MaybeAccessKey {
    access_key: Option<String>,
}

pub async fn head_file(
    State(appstate): State<AppState>,
    Path(path): Path<String>,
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

    let storage_path = file_entry.storage_path.as_deref().unwrap();

    let head_resp = appstate
        .s3_client
        .head_object()
        .bucket(appstate.s3_bucket)
        .key(storage_path)
        .send()
        .await?;

    let mut headers = HeaderMap::new();
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_str("max-age=0, must-revalidate").unwrap(),
    );
    headers.insert(
        header::ETAG,
        HeaderValue::from_str(file_entry.reference_id.as_str()).unwrap(),
    );

    if let Some(content_type) = head_resp.content_type() {
        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_str(content_type).unwrap(),
        );
    }
    if let Some(content_length) = head_resp.content_length() {
        headers.insert(
            header::CONTENT_LENGTH,
            HeaderValue::from_str(&content_length.to_string()).unwrap(),
        );
    }
    if let Some(accept_ranges) = head_resp.accept_ranges() {
        headers.insert(
            header::ACCEPT_RANGES,
            HeaderValue::from_str(accept_ranges).unwrap(),
        );
    }

    Ok(headers)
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
    if let Some(tag) = headers.get(header::IF_NONE_MATCH) {
        if tag.as_bytes() == file_entry.reference_id.as_bytes() {
            return Ok(StatusCode::NOT_MODIFIED.into_response());
        }
    }

    let range_header = headers.get(header::RANGE);

    let resp = storage::get_storage_response(
        &storage_path,
        &file_entry.reference_id,
        range_header,
        &appstate,
    )
    .await?;

    Ok(resp)
}

pub async fn get_thumbnail(
    State(appstate): State<AppState>,
    Path(path): Path<String>,
    headers: HeaderMap,
    Query(maybe_access_key): Query<MaybeAccessKey>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<impl IntoResponse> {
    let (dir, name) = split_name(&path);

    let file_entry = match maybe_access_key.access_key {
        Some(access_key) => access_key_utils::get_entry_from_key(&path, &access_key, &appstate.db)
            .await
            .map_err(|err| {
                info!("Provided access key failed to match thumbnail: {err:?}");
                err
            })?,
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
    if let Some(tag) = headers.get(header::IF_NONE_MATCH) {
        if tag.as_bytes() == file_entry.reference_id.as_bytes() {
            return Ok(StatusCode::NOT_MODIFIED.into_response());
        }
    }

    let Some(thumbnail_path) = file_entry.thumbnail_path else {
        return Err(not_found());
    };

    let resp =
        storage::get_storage_response(&thumbnail_path, &file_entry.reference_id, None, &appstate)
            .await?;

    Ok(resp)
}

#[derive(Debug, serde::Serialize)]
pub struct UploadInfo {
    upload_url: String,
    upload_headers: HashMap<String, String>,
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

    if let Err(err) = (entries::ActiveModel {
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
    .await)
    {
        let Some(sql_err) = err.sql_err() else {
            return Err(err.into());
        };
        match sql_err {
            SqlErr::UniqueConstraintViolation(_) => {
                return Err(axum_anyhow::conflict(
                    "File already exists",
                    "A file with this name already exists in this directory",
                ));
            }
            _ => {}
        }
        return Err(err.into());
    };

    let signature = appstate
        .s3_public_client
        .put_object()
        .bucket(appstate.s3_bucket)
        .key(storage_path)
        .presigned(
            PresigningConfig::builder()
                .expires_in(Duration::from_mins(10))
                .build()
                .unwrap(),
        )
        .await?;

    Ok(Json(UploadInfo {
        upload_url: signature.uri().to_string(),
        reference_id,
        upload_headers: signature
            .headers()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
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

    let storage_path = entry.storage_path.clone().unwrap();

    let temp_path = format!("/tmp/{}", storage_path);
    let temp_path_clone = temp_path.clone();

    storage::download_to_disk(&storage_path, &appstate, &temp_path).await?;

    let thumbnail_name = format!("{storage_path}.thumbnail.png");
    let thumbnail_path = format!("/tmp/{thumbnail_name}");
    let thumbnail_path_clone = thumbnail_path.clone();

    let mut thumbnailer = Thumbnailer::new(THUMBNAIL_MAX_WH.0, THUMBNAIL_MAX_WH.1);
    thumbnailer.allow_any_rotation();

    let thumb_res: anyhow::Result<()> = tokio::task::spawn_blocking(move || {
        let thumb = thumbnailer.get(&temp_path_clone)?;
        thumb.save(thumbnail_path_clone)?;

        Ok(())
    })
    .await
    .unwrap();

    tokio::fs::remove_file(&temp_path).await?;

    let mut active_model = entries::ActiveModel::from(entry);
    active_model.status = ActiveValue::Set(STATUS_READY.to_string());

    match thumb_res {
        Ok(_) => {
            storage::upload_file(&thumbnail_name, &appstate, &thumbnail_path).await?;

            tokio::fs::remove_file(&thumbnail_path).await?;
            active_model.thumbnail_path = ActiveValue::Set(Some(thumbnail_name));
        }
        Err(err) => info!("Failed to create or save thumbnail for {dir}/{name} with {err}"),
    }
    active_model.update(&appstate.db).await?;

    Ok(())
}
