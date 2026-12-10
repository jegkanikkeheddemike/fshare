use axum::{
    body::Body,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use tokio_util::io::ReaderStream;

use crate::AppState;

pub async fn get_storage_response(
    key: &str,
    appstate: &AppState,
    range_header: Option<&HeaderValue>,
) -> anyhow::Result<Response> {
    let mut builder = appstate
        .s3_client
        .get_object()
        .bucket(appstate.s3_bucket)
        .key(key);

    if let Some(range_header) = range_header {
        builder = builder.range(range_header.to_str().unwrap());
    }

    let object = builder.send().await?;

    let content_ranges = object.content_range().take().map(|r| r.to_string());
    let length = object.content_length();
    let content_type = object
        .content_type()
        .unwrap_or("application/octet-stream")
        .to_string();


    

    let stream = ReaderStream::new(object.body.into_async_read());

    let mut resp = (StatusCode::OK, Body::from_stream(stream)).into_response();

    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&content_type).unwrap(),
    );

    if let Some(content_ranges) = content_ranges {
        resp.headers_mut().insert(
            header::CONTENT_RANGE,
            HeaderValue::from_str(&content_ranges).unwrap(),
        );
    }

    if let Some(length) = length {
        resp.headers_mut().insert(
            header::CONTENT_LENGTH,
            HeaderValue::from_str(&length.to_string()).unwrap(),
        );
    }

    Ok(resp)
}
