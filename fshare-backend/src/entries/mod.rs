use axum_anyhow::ApiResult;
use axum_keycloak_auth::{
    KeycloakAuthStatus,
    decode::{KeycloakToken, ProfileAndEmail},
};
use sea_orm::{
    ColumnTrait, Condition ,
};

use crate::{
    db::{ entries},
};


pub mod dir;
pub mod file;
pub mod operations;

const STATUS_PENDING: &'static str = "PENDING";
const STATUS_READY: &'static str = "READY";

const OWNERTYPE_USER: &'static str = "user";
const OWNERTYPE_PUBLIC: &'static str = "public";
#[allow(unused)]
const OWNERTYPE_OIDC_GROUP: &'static str = "oidc_group";
#[allow(unused)]
const OWNERTYPE_SHARED_DIR: &'static str = "shared_dir";

type AuthStatus = KeycloakAuthStatus<String, ProfileAndEmail>;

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

//TODO: Maybe deprecate this and assert access on folder level.
fn assert_logged_in(auth: &AuthStatus) -> ApiResult<&KeycloakToken<String, ProfileAndEmail>> {
    match auth {
        KeycloakAuthStatus::Success(keycloak_token) => Ok(keycloak_token),
        KeycloakAuthStatus::Failure(_) => Err(axum_anyhow::forbidden("Forbidden", "Not logged in")),
    }
}

#[derive(Debug, serde::Serialize)]
pub struct EntryInfo {
    relative_name: String,
    is_dir: bool,
    mime: Option<String>,
    access_key: Option<String>,
    has_thumbnail: bool,
    is_pending: bool,
}

#[derive(Debug, serde::Serialize)]
pub struct DirInfo {
    entries: Vec<EntryInfo>,
}

