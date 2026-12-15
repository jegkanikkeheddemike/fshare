use std::cmp::Ordering;

use axum_anyhow::ApiResult;
use axum_keycloak_auth::{
    KeycloakAuthStatus,
    decode::{KeycloakToken, ProfileAndEmail},
};
use sea_orm::{ColumnTrait, Condition};

use crate::db::entries;

pub mod dir;
pub mod file;
pub mod operations;
pub mod search;

const STATUS_PENDING: &'static str = "PENDING";
const STATUS_READY: &'static str = "READY";

const OWNERTYPE_USER: &'static str = "user";
const OWNERTYPE_PUBLIC: &'static str = "public";
#[allow(unused)]
const OWNERTYPE_OIDC_GROUP: &'static str = "oidc_group";
#[allow(unused)]
const OWNERTYPE_SHARED_DIR: &'static str = "shared_dir";

#[derive(Debug, serde::Deserialize, Clone)]
pub struct UserInfo {
    #[allow(unused)]
    #[serde(flatten)]
    profile_and_email: ProfileAndEmail,
    groups: Option<Vec<String>>,
}

type AuthStatus = KeycloakAuthStatus<String, UserInfo>;

fn get_ownerlist(auth: &AuthStatus) -> Condition {
    let public_cond = Condition::all()
        .add(entries::Column::Owner.eq(OWNERTYPE_PUBLIC))
        .add(entries::Column::OwnerType.eq(OWNERTYPE_PUBLIC));

    if let KeycloakAuthStatus::Success(token) = auth {
        let user_cond = Condition::all()
            .add(entries::Column::Owner.eq(&token.subject))
            .add(entries::Column::OwnerType.eq(OWNERTYPE_USER));

        let group_cond = get_groups(auth)
            .iter()
            .map(|g| {
                Condition::all()
                    .add(entries::Column::Owner.eq(g))
                    .add(entries::Column::OwnerType.eq(OWNERTYPE_OIDC_GROUP))
            })
            .fold(Condition::any(), |ca, cg| ca.add(cg));

        return Condition::any()
            .add(public_cond)
            .add(user_cond)
            .add(group_cond);
    }

    public_cond
}

fn get_groups<'a>(auth: &'a AuthStatus) -> Vec<String> {
    let KeycloakAuthStatus::Success(token) = auth else {
        return vec![];
    };
    let Some(groups) = &token.extra.groups else {
        return vec![];
    };

    return groups
        .iter()
        .map(|g| g.trim_matches('/').replace("/", "-"))
        .collect();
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
fn assert_logged_in(auth: &AuthStatus) -> ApiResult<&KeycloakToken<String, UserInfo>> {
    match auth {
        KeycloakAuthStatus::Success(keycloak_token) => Ok(keycloak_token),
        KeycloakAuthStatus::Failure(_) => Err(axum_anyhow::forbidden("Forbidden", "Not logged in")),
    }
}

#[derive(Debug, serde::Serialize, PartialEq, Eq)]
pub struct EntryInfo {
    relative_name: String,
    parent_dir: String,
    is_dir: bool,
    mime: Option<String>,
    access_key: Option<String>,
    has_thumbnail: bool,
    is_pending: bool,
    is_private_root: bool,
    reference_id: String,
}

impl From<entries::Model> for EntryInfo {
    fn from(value: entries::Model) -> Self {
        EntryInfo {
            relative_name: value.name,
            parent_dir: value.dir,
            is_dir: value.is_dir,
            mime: mime_guess::from_path(value.storage_path.as_deref().unwrap_or("default"))
                .first()
                .map(|g| g.essence_str().to_string()),
            access_key: None,
            has_thumbnail: value.thumbnail_path.is_some(),
            is_pending: value.status != STATUS_READY,
            is_private_root: false,
            reference_id: value.reference_id,
        }
    }
}

#[derive(Debug, serde::Serialize)]
pub struct DirInfo {
    entries: Vec<EntryInfo>,
}

impl Ord for EntryInfo {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.is_private_root.cmp(&other.is_private_root) {
            Ordering::Equal => {}
            o => return o.reverse(),
        };

        match self.is_dir.cmp(&other.is_dir) {
            Ordering::Equal => {}
            o => return o.reverse(),
        };

        self.relative_name.cmp(&other.relative_name)
    }
}

impl PartialOrd for EntryInfo {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        return Some(self.cmp(other));
    }
}
