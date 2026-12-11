use std::{env, path::PathBuf};

use aws_config::{meta::region::RegionProviderChain, retry::RetryConfig};
use aws_sdk_s3::{Client, primitives::ByteStream};
use sea_orm_migration::{prelude::*, sea_orm::raw_sql};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261210_114211_move_storage"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let data_dir = env::var("DATA_DIR").unwrap_or("/data".to_string());
        let endpoint = env::var("S3_ENDPOINT").unwrap();

        let region_provider = RegionProviderChain::default_provider().or_else("us-east-1");
        let config = aws_config::from_env()
            .region(region_provider)
            .retry_config(RetryConfig::standard().with_max_attempts(1))
            .load()
            .await;
        let mut config_builder = aws_sdk_s3::config::Builder::from(&config);
        config_builder.set_endpoint_url(Some(endpoint));
        config_builder.set_force_path_style(Some(true));

        let config = config_builder.build();
        let client = Client::from_conf(config);

        let bucket = env::var("S3_BUCKET").unwrap();

        println!("USING BUCKET: {bucket}");

        let conn = manager.get_connection();
        let entries = conn
            .query_all_raw(raw_sql!(
                Postgres,
                "select storage_path, thumbnail_path from entries where is_dir = false and storage_path is not null"
            ))
            .await?;

        let data_dir = &data_dir;
        let bucket = &bucket;
        let client = &client;

        println!("ENTRIES: {}", entries.len());

        futures::future::join_all(entries.into_iter().map(|e| async move {
            let storage_path: String = e.try_get("storage_path", "").unwrap();
            let thumbnail_path: Option<String> = e.try_get_nullable("thumbnail_path", "").unwrap();

            println!("ENTRY: {storage_path}");

            let mut file_path = PathBuf::new();
            file_path.push(data_dir);
            file_path.push(&storage_path);

            let stream = ByteStream::from_path(file_path).await;
            let Ok(data) = stream else {
                println!("{storage_path} DOES NOT EXIST ON DISK. SKIPPING");
                return;
            };

            let req = client
                .put_object()
                .bucket(bucket)
                .body(data)
                .key(&storage_path);
            req.send().await.unwrap();

            println!("Uploaded file: {storage_path}");

            if let Some(thumbnail_path) = thumbnail_path {
                let mut thumbnail_file_path = PathBuf::new();
                thumbnail_file_path.push(&data_dir);
                thumbnail_file_path.push(&thumbnail_path);

                client
                    .put_object()
                    .bucket(bucket)
                    .body(ByteStream::from_path(&thumbnail_file_path).await.unwrap())
                    .key(thumbnail_path)
                    .send()
                    .await
                    .unwrap();

                println!("Uploaded thumbnail for {storage_path}");
            }
        }))
        .await;

        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
