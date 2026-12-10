pub use sea_orm_migration::prelude::*;

mod m20220101_000001_create_table;
mod m20261031_080034_access_keys;
mod m20261210_114211_move_storage;
mod m20261210_164040_upload_status;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_create_table::Migration),
            Box::new(m20261031_080034_access_keys::Migration),
            Box::new(m20261210_114211_move_storage::Migration),
            Box::new(m20261210_164040_upload_status::Migration),
        ]
    }
}
