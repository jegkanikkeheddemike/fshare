use std::{env, ops::Deref, sync::Arc};

use axum::{
    Router,
    routing::{get, head, post},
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

use crate::entries::UserInfo;

mod access_key_utils;
mod db;
mod entries;
mod storage;

#[derive(Debug, Clone)]
pub struct AppState {
    db: DatabaseConnection,
    s3_bucket: &'static str,
    s3_client: aws_sdk_s3::Client,
    s3_public_client: aws_sdk_s3::Client,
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
    let (s3_client, s3_public_client) = storage::get_clients().await;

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
        s3_public_client,
    };

    let app = Router::new()
        .route("/init-upload/{*path}", post(entries::file::init_upload))
        .route("/finish-upload/{*path}", post(entries::file::finish_upload))
        .route("/mkdir/{*path}", post(entries::dir::mkdir))
        .route("/delete/{*path}", post(entries::operations::delete))
        .route("/rename/{*path}", post(entries::operations::rename))
        .route("/move/{*path}", post(entries::operations::move_entry))
        .route("/tree", get(entries::dir::build_tree))
        // .route("/access_key/{*path}", post(access_keys::new_access_key))
        .layer(
            KeycloakAuthLayer::<String>::builder()
                .instance(keycloak_auth_instance.clone())
                .passthrough_mode(PassthroughMode::Block)
                .expected_audiences(vec!["account".to_string()])
                .build(),
        )
        .route("/search", get(entries::search::search_entries))
        .route("/thumbnail/{*path}", get(entries::file::get_thumbnail))
        .route("/file/{*path}", get(entries::file::get_file))
        .route("/file/{*path}", head(entries::file::head_file))
        .route("/dir/{*path}", get(entries::dir::get_dir))
        .route("/dir/", get(entries::dir::get_root_dir))
        .layer(
            KeycloakAuthLayer::<String, UserInfo>::builder()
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
