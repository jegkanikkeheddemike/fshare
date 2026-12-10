use std::{env, ops::Deref, sync::Arc};

use aws_config::{SdkConfig, meta::region::RegionProviderChain};
use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post},
};
use axum_anyhow::ApiError;
use axum_keycloak_auth::{
    PassthroughMode, Url,
    instance::{KeycloakAuthInstance, KeycloakConfig},
    layer::KeycloakAuthLayer,
};
use migration::MigratorTrait;
use sea_orm::{Database, DatabaseConnection};
use tower_http::trace::TraceLayer;
use tracing::error;

mod access_key_utils;
mod db;
mod entry_data;
mod storage;

#[derive(Debug, Clone)]
pub struct AppState {
    db: DatabaseConnection,
    s3_client: aws_sdk_s3::Client,
    s3_bucket: &'static str,
}

pub fn not_found() -> ApiError {
    return axum_anyhow::not_found("Not found", "No item or directory at this path");
}

#[tokio::main]
async fn main() {
    #[cfg(debug_assertions)]
    {
        tracing_subscriber::fmt()
            .pretty()
            .with_level(true)
            .with_env_filter(tracing_subscriber::EnvFilter::new("info,sqlx=off"))
            .init();
    }
    #[cfg(not(debug_assertions))]
    {
        tracing_subscriber::fmt()
            .with_file(true)
            .with_level(true)
            .with_line_number(true)
            .with_env_filter(tracing_subscriber::EnvFilter::new("info,sqlx=off"))
            .init();
    }
    axum_anyhow::on_error(|err| {
        if err.status().is_server_error() {
            error!("Internal error: {err:#?}");
        }
    });
    let endpoint = env::var("S3_ENDPOINT").unwrap();
    let s3_region_provider = RegionProviderChain::default_provider().or_else("us-east-1");
    let s3_client_fut = tokio::spawn(async move {
        let config = aws_config::from_env()
            .region(s3_region_provider)
            .endpoint_url(endpoint)
            .load()
            .await;
        aws_sdk_s3::Client::new(&config)
    });

    let db_fut = tokio::spawn(async {
        Database::connect(env::var("DATABASE_URL").unwrap().deref())
            .await
            .unwrap()
    });

    let keycloak_auth_instance_fut = tokio::spawn(async {
        Arc::new(KeycloakAuthInstance::new(
            KeycloakConfig::builder()
                .server(Url::parse("https://auth.f-skipper.com/").unwrap())
                .realm(String::from("skippernet"))
                .build(),
        ))
    });

    let db = db_fut.await.unwrap();
    let s3_client = s3_client_fut.await.unwrap();
    let s3_bucket: &'static str = env::var("S3_BUCKET").unwrap().leak();

    #[cfg(not(debug_assertions))]
    {
        migration::Migrator::up(&db, None).await.unwrap();
    }

    #[cfg(debug_assertions)]
    {
        let pending = migration::Migrator::get_pending_migrations(&db)
            .await
            .unwrap();
        for m in pending {
            use tracing::warn;
            warn!("Missing migration {}", m.name());
        }
    }

    let keycloak_auth_instance = keycloak_auth_instance_fut.await.unwrap();

    let appstate = AppState {
        db,
        s3_client,
        s3_bucket,
    };

    let app = Router::new()
        .route("/upload/{*path}", post(entry_data::upload))
        .layer(DefaultBodyLimit::max(2_000_000_000))
        .route("/mkdir/{*path}", post(entry_data::mkdir))
        .route("/delete/{*path}", post(entry_data::delete))
        .route("/rename/{*path}", post(entry_data::rename))
        .route("/move/{*path}", post(entry_data::move_entry))
        // .route("/access_key/{*path}", post(access_keys::new_access_key))
        .layer(
            KeycloakAuthLayer::<String>::builder()
                .instance(keycloak_auth_instance.clone())
                .passthrough_mode(PassthroughMode::Block)
                .expected_audiences(vec!["account".to_string()])
                .build(),
        )
        .route("/thumbnail/{*path}", get(entry_data::get_thumbnail))
        .route("/file/{*path}", get(entry_data::get_file))
        .route("/dir/", get(entry_data::get_root_dir))
        .route("/dir/{*path}", get(entry_data::get_dir))
        .layer(
            KeycloakAuthLayer::<String>::builder()
                .instance(keycloak_auth_instance.clone())
                .passthrough_mode(PassthroughMode::Pass)
                .expected_audiences(vec!["account".to_string()])
                .build(),
        )
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &axum::http::Request<_>| {
                    tracing::info_span!(
                        "http_request",
                        method = %request.method(),
                        uri = %request.uri(),
                    )
                })
                .on_response(
                    tower_http::trace::DefaultOnResponse::new().level(tracing::Level::INFO),
                ),
        )
        .with_state(appstate);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:9300").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
