use std::env;

use aws_config::meta::region::RegionProviderChain;
use aws_sdk_s3::Client;
use aws_sdk_s3::error::ProvideErrorMetadata;
use aws_sdk_s3::primitives::ByteStream;
use axum::body::Body;
use axum::{
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;

use crate::AppState;

pub async fn get_clients() -> (aws_sdk_s3::Client, aws_sdk_s3::Client) {
    let public_endpoint = env::var("S3_PUBLIC_ENDPOINT").unwrap();

    let endpoint = env::var("S3_ENDPOINT").unwrap();

    // Some object storage use this.
    // Dev and cloudflare R2 use is. Linode does not
    let use_legacy_format =
        env::var("S3_USE_LEGACY_ENDPOINT_FORMAT").unwrap_or("false".to_string()) == "true";

    (
        get_client(endpoint, use_legacy_format).await,
        get_client(public_endpoint, use_legacy_format).await,
    )
}

async fn get_client(endpoint: String, use_legacy_format: bool) -> aws_sdk_s3::Client {
    let s3_region_provider = RegionProviderChain::default_provider().or_else("us-east-1");

    let config = aws_config::from_env()
        .region(s3_region_provider)
        .load()
        .await;
    let mut config_builder = aws_sdk_s3::config::Builder::from(&config);
    config_builder.set_endpoint_url(Some(endpoint));
    if use_legacy_format {
        config_builder.set_force_path_style(Some(true));
    }
    let config = config_builder.build();
    Client::from_conf(config)
}

pub async fn get_storage_response(
    key: &str,
    reference_id: &str,
    range_header: Option<&HeaderValue>,
    appstate: &AppState,
) -> anyhow::Result<Response> {
    let mut builder = appstate
        .s3_client
        .get_object()
        .bucket(appstate.s3_bucket)
        .key(key);

    if let Some(range) = range_header {
        let Ok(range) = range.to_str() else {
            return Ok(StatusCode::BAD_REQUEST.into_response());
        };

        builder = builder.range(range);
    }

    let object = match builder.send().await {
        Ok(object) => object,
        Err(err) => {
            let code = err.as_service_error().and_then(|e| e.code()).unwrap_or("");

            match code {
                "NoSuchKey" | "NoSuchBucket" | "NotFound" => {
                    return Ok(StatusCode::NOT_FOUND.into_response());
                }
                "AccessDenied" => {
                    return Ok(StatusCode::FORBIDDEN.into_response());
                }
                "InvalidRange" => {
                    // Retrieve the object size for Content-Range.
                    let length = appstate
                        .s3_client
                        .head_object()
                        .bucket(appstate.s3_bucket)
                        .key(key)
                        .send()
                        .await
                        .ok()
                        .and_then(|o| o.content_length());

                    let mut response = StatusCode::RANGE_NOT_SATISFIABLE.into_response();

                    if let Some(length) = length {
                        response.headers_mut().insert(
                            header::CONTENT_RANGE,
                            HeaderValue::from_str(&format!("bytes */{length}"))?,
                        );
                    }

                    return Ok(response);
                }
                _ => {
                    tracing::error!("S3 GetObject failed: {err:?}");
                    return Ok(StatusCode::BAD_GATEWAY.into_response());
                }
            }
        }
    };

    let content_range = object.content_range().map(str::to_string);
    let length = object.content_length();
    let content_type = match object.content_type() {
        Some("application/octet-stream") | None => mime_guess::from_path(key)
            .first()
            .map(|g| g.essence_str().to_string())
            .unwrap_or_else(|| "application/octet-stream".to_string()),
        Some(content_type) => content_type.to_string(),
    };

    let status = if content_range.is_some() {
        StatusCode::PARTIAL_CONTENT
    } else {
        StatusCode::OK
    };

    let stream = ReaderStream::new(object.body.into_async_read());

    let mut response = (status, Body::from_stream(stream)).into_response();

    let headers = response.headers_mut();

    headers.insert(header::CONTENT_TYPE, HeaderValue::from_str(&content_type)?);

    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));

    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_str("max-age=0, must-revalidate").unwrap(),
    );
    headers.insert(header::ETAG, HeaderValue::from_str(reference_id).unwrap());

    if let Some(content_range) = content_range {
        headers.insert(
            header::CONTENT_RANGE,
            HeaderValue::from_str(&content_range)?,
        );
    }

    if let Some(length) = length {
        headers.insert(
            header::CONTENT_LENGTH,
            HeaderValue::from_str(&length.to_string())?,
        );
    }

    Ok(response)
}

pub async fn download_to_disk(
    key: &str,
    appstate: &AppState,
    disk_path: &str,
) -> anyhow::Result<()> {
    let resp = appstate
        .s3_client
        .get_object()
        .bucket(appstate.s3_bucket)
        .key(key)
        .send()
        .await?;
    let mut body = resp.body;
    let mut file = tokio::fs::File::create(disk_path).await?;
    while let Some(part) = body.next().await {
        let bytes = part?;
        file.write(&bytes).await?;
    }

    Ok(())
}

pub async fn upload_file(key: &str, appstate: &AppState, disk_path: &str) -> anyhow::Result<()> {
    let mime_type = mime_guess::from_path(disk_path);
    appstate
        .s3_client
        .put_object()
        .bucket(appstate.s3_bucket)
        .key(key)
        .set_content_type(mime_type.first().map(|g| g.essence_str().to_string()))
        .body(ByteStream::from_path(disk_path).await?)
        .send()
        .await?;
    Ok(())
}

pub async fn delete_file(key: &str, appstate: &AppState) -> anyhow::Result<()> {
    appstate
        .s3_client
        .delete_object()
        .bucket(appstate.s3_bucket)
        .key(key)
        .send()
        .await?;
    Ok(())
}
