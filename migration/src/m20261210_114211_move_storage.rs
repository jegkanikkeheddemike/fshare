use std::{env, path::PathBuf};

use aws_config::meta::region::RegionProviderChain;
use aws_sdk_s3::primitives::ByteStream;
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
            .endpoint_url(endpoint)
            .load()
            .await;

        let client = aws_sdk_s3::Client::new(&config);

        let bucket = env::var("S3_BUCKET").unwrap();

        let conn = manager.get_connection();
        let entries = conn
            .query_all_raw(raw_sql!(
                Postgres,
                "select storage_path, thumbnail_path from entries"
            ))
            .await?;

        let data_dir = &data_dir;
        let bucket = &bucket;
        let client = &client;

        println!("ENTRIES: {}",entries.len());

        futures::future::join_all(entries.into_iter().map(|e| async move {
            let storage_path: String = e.try_get("storage_path", "").unwrap();
            let thumbnail_path: Option<String> = e.try_get_nullable("thumbnail_path", "").unwrap();
            
            println!("ENTRY: {storage_path}");

            let mut file_path = PathBuf::new();
            file_path.push(data_dir);
            file_path.push(&storage_path);

            client
                .put_object()
                .bucket(bucket)
                .body(ByteStream::from_path(file_path).await.unwrap())
                .key(&storage_path)
                .send()
                .await
                .unwrap();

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
