use axum::{
    Extension, Json,
    extract::{Path, State},
};
use axum_anyhow::ApiResult;
use axum_keycloak_auth::KeycloakAuthStatus;
use futures::StreamExt;
use migration::Expr;
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::{self},
    ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
    sqlx::types::chrono,
};
use tracing::warn;
use uuid::Uuid;

use crate::{
    AppState, access_key_utils,
    db::entries,
    entries::{
        AuthStatus, DirInfo, EntryInfo, OWNERTYPE_OIDC_GROUP, OWNERTYPE_PUBLIC, OWNERTYPE_USER,
        STATUS_READY, assert_logged_in, get_groups, get_ownerlist, split_name,
    },
    not_found,
};

const MY_FILES: &'static str = "My Files";
const MY_GROUPS: &'static str = "My Groups";

pub async fn get_root_dir(
    appstate: State<AppState>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<Json<DirInfo>> {
    let Json(mut dir) = get_dir(appstate, Path("".into()), Extension(auth.clone())).await?;

    if let KeycloakAuthStatus::Success(token) = auth {
        dir.entries.push(EntryInfo {
            relative_name: MY_FILES.to_string(),
            parent_dir: "".to_string(),
            is_dir: true,
            mime: None,
            access_key: None,
            has_thumbnail: false,
            is_pending: false,
            is_private_root: true,
            reference_id: MY_FILES.to_string(),
        });
        if token.extra.groups.is_some() {
            dir.entries.push(EntryInfo {
                relative_name: MY_GROUPS.to_string(),
                parent_dir: "".to_string(),
                is_dir: true,
                mime: None,
                access_key: None,
                has_thumbnail: false,
                is_pending: false,
                is_private_root: true,
                reference_id: MY_GROUPS.to_string(),
            });
        }
    }

    dir.entries.sort();

    return Ok(Json(dir));
}

pub async fn get_dir_entries(
    appstate: &AppState,
    dir_name: &str,
    auth: &AuthStatus,
) -> ApiResult<Vec<entries::Model>> {
    entries::Entity::find()
        .filter(entries::Column::Dir.eq(dir_name))
        .filter(get_ownerlist(auth))
        .order_by_asc(entries::Column::Name)
        .all(&appstate.db)
        .await
        .map_err(|err| axum_anyhow::internal_error("Internal error", &err.to_string()))
}

pub async fn get_dir(
    State(appstate): State<AppState>,
    Path(dir_name): Path<String>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<Json<DirInfo>> {
    let dir_name = dir_name.trim_matches('/');
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    if dir_name == MY_GROUPS {
        return Ok(Json(DirInfo {
            entries: get_groups(&auth)
                .into_iter()
                .map(|g| EntryInfo {
                    relative_name: g.clone(),
                    parent_dir: "My Groups".to_string(),
                    is_dir: true,
                    mime: None,
                    access_key: None,
                    has_thumbnail: false,
                    is_pending: false,
                    is_private_root: true,
                    reference_id: g,
                })
                .collect(),
        }));
    }

    let db_entries = get_dir_entries(&appstate, dir_name, &auth).await?;

    let db = &appstate.db;

    let dir: Vec<ApiResult<_>> =
        futures::future::join_all(db_entries.into_iter().map(|e| async move {
            let (mime, access_key) = if e.is_dir {
                (None, None)
            } else {
                let mime = mime_guess::from_path(&e.name)
                    .first()
                    .map(|m| m.essence_str().to_owned());

                if e.owner_type != OWNERTYPE_PUBLIC {
                    // Create access keuy
                    let key = access_key_utils::get_or_create(&e.reference_id, None, db).await?;
                    (mime, Some(key))
                } else {
                    (mime, None)
                }
            };

            Ok(EntryInfo {
                relative_name: e.name,
                parent_dir: e.dir,
                is_dir: e.is_dir,
                mime,
                access_key,
                has_thumbnail: e.thumbnail_path.is_some(),
                is_pending: e.status != STATUS_READY,
                is_private_root: false,
                reference_id: e.reference_id,
            })
        }))
        .await;

    let dir = dir.into_iter().collect::<ApiResult<Vec<_>>>()?;

    return Ok(Json(DirInfo { entries: dir }));
}

pub async fn get_dir_info(
    path: &str,
    appstate: &AppState,
    auth: &AuthStatus,
) -> ApiResult<(String, String)> {
    let mut paths_parts = path.split('/');
    match paths_parts.next().expect("Will always have minimum 1 item") {
        "" => Ok((OWNERTYPE_PUBLIC.to_string(), OWNERTYPE_PUBLIC.to_string())),
        MY_FILES => {
            let token = assert_logged_in(auth)?;
            Ok((token.subject.clone(), OWNERTYPE_USER.to_string()))
        }
        MY_GROUPS => {
            let Some(group_name) = paths_parts.next() else {
                return Err(axum_anyhow::forbidden(
                    "Cannot write to this dir.",
                    "The 'My Groups' directory cannot be directly written to. You must write to a sub-dir.",
                ));
            };
            let groups = get_groups(auth);
            let Some(group) = groups.into_iter().find(|g| g == group_name) else {
                return Err(not_found());
            };
            Ok((group, OWNERTYPE_OIDC_GROUP.to_string()))
        }
        _ => {
            let (parent_dir, parent_name) = split_name(path);

            let dir_entry = entries::Entity::find()
                .filter(get_ownerlist(&auth))
                .filter(entries::Column::Dir.eq(parent_dir))
                .filter(entries::Column::Name.eq(parent_name))
                .filter(entries::Column::IsDir.eq(true))
                .one(&appstate.db)
                .await?
                .ok_or_else(|| not_found())?;
            Ok((dir_entry.owner, dir_entry.owner_type))
        }
    }
}

pub async fn mkdir(
    State(appstate): State<AppState>,
    Path(file_path): Path<String>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<()> {
    let (dir, name) = split_name(&file_path);

    let token = assert_logged_in(&auth)?;
    let (owner, owner_type) = get_dir_info(dir, &appstate, &auth).await?;

    entries::ActiveModel {
        owner: ActiveValue::Set(owner),
        dir: ActiveValue::Set(dir.to_owned()),
        name: ActiveValue::Set(name.to_owned()),
        owner_type: ActiveValue::Set(owner_type),
        is_dir: ActiveValue::Set(true),
        creator: ActiveValue::Set(token.subject.clone()),
        storage_path: ActiveValue::NotSet,
        thumbnail_path: ActiveValue::NotSet,
        created_at: ActiveValue::Set(chrono::Local::now().naive_local()),
        reference_id: ActiveValue::Set(Uuid::now_v7().to_string()),
        status: ActiveValue::NotSet,
    }
    .insert(&appstate.db)
    .await?;

    Ok(())
}

#[derive(Debug, serde::Serialize)]
pub struct DirTree {
    name: String,
    children: Vec<DirTree>,
}

impl DirTree {
    fn insert(&mut self, name: String) -> &mut DirTree {
        self.children.push(DirTree {
            name,
            children: vec![],
        });
        return self
            .children
            .last_mut()
            .expect("Was just inserted, should very much exist");
    }

    fn find(&mut self, dir: &str) -> Option<&mut DirTree> {
        let mut c = self;
        if c.name == dir {
            return Some(c);
        }

        for p in dir.split('/') {
            c = c.children.iter_mut().find(|d| d.name == p)?;
        }

        Some(c)
    }
}

pub async fn build_tree(
    State(appstate): State<AppState>,
    Extension(auth): Extension<AuthStatus>,
) -> ApiResult<Json<DirTree>> {
    // This method is behind required login. It is ok to assume authenticated.
    let mut root = DirTree {
        name: "".to_string(),
        children: vec![],
    };

    root.insert(MY_FILES.to_string());

    let groups = get_groups(&auth);
    if !groups.is_empty() {
        let group_tree = root.insert(MY_GROUPS.to_string());
        for g in groups {
            group_tree.insert(g);
        }
    }

    let mut dirs = entries::Entity::find()
        .filter(get_ownerlist(&auth))
        .filter(entries::Column::IsDir.eq(true))
        .order_by(Expr::cust("char_length(dir)"), sea_orm::Order::Asc)
        .stream(&appstate.db)
        .await?;

    while let Some(directory) = dirs.next().await {
        let directory = directory?;
        let Some(parent) = root.find(&directory.dir) else {
            warn!(
                "FOUND DISJOINT ENTRY IN TREE: {}/{}",
                directory.dir, directory.name
            );
            continue;
        };
        parent.insert(directory.name);
    }

    Ok(Json(root))
}
