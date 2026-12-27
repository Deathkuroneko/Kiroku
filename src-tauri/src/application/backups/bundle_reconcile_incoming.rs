use std::collections::{HashMap, HashSet};

use sqlx::SqlitePool;

use super::bundle_models::{BundleIncomingDeletedItem, BundlePayload};
use crate::infrastructure::repositories::tombstones_repo;

fn join_non_empty(parts: &[&str]) -> String {
    parts
        .iter()
        .copied()
        .filter(|p| !p.trim().is_empty())
        .collect::<Vec<_>>()
        .join(" › ")
}

fn non_empty_opt(val: &str) -> Option<String> {
    let trimmed = val.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

async fn load_local_deleted_map(
    pool: &SqlitePool,
    include_vault: bool,
) -> Result<HashMap<(String, String), String>, String> {
    let modules: &[&str] = if include_vault {
        &["tech", "media", "vault", "links", "notes"]
    } else {
        &["tech", "media", "links", "notes"]
    };

    let mut deleted_map: HashMap<(String, String), String> = HashMap::new();
    for t in tombstones_repo::list_tombstones_for_modules(pool, modules).await? {
        deleted_map.insert((t.module, t.entity_id), t.deleted_at);
    }

    let tech_trash: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, deleted_at FROM tech_snippets WHERE deleted_at IS NOT NULL",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error leyendo papelera Tech local: {}", e))?;
    for (id, del_at) in tech_trash {
        deleted_map.entry(("tech".into(), id)).or_insert(del_at);
    }

    let media_trash: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, deleted_at FROM media_items WHERE deleted_at IS NOT NULL",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error leyendo papelera Media local: {}", e))?;
    for (id, del_at) in media_trash {
        deleted_map.entry(("media".into(), id)).or_insert(del_at);
    }

    let links_trash: Vec<(String, String)> =
        sqlx::query_as("SELECT id, deleted_at FROM links WHERE deleted_at IS NOT NULL")
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Error leyendo papelera Recursos local: {}", e))?;
    for (id, del_at) in links_trash {
        deleted_map.entry(("links".into(), id)).or_insert(del_at);
    }

    let notes_trash: Vec<(String, String)> =
        sqlx::query_as("SELECT id, deleted_at FROM notes WHERE deleted_at IS NOT NULL")
            .fetch_all(pool)
            .await
            .map_err(|e| format!("Error leyendo papelera Notas local: {}", e))?;
    for (id, del_at) in notes_trash {
        deleted_map.entry(("notes".into(), id)).or_insert(del_at);
    }

    if include_vault {
        let vault_trash: Vec<(String, String)> = sqlx::query_as(
            "SELECT id, deleted_at FROM vault_items WHERE deleted_at IS NOT NULL",
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error leyendo papelera Vault local: {}", e))?;
        for (id, del_at) in vault_trash {
            deleted_map.entry(("vault".into(), id)).or_insert(del_at);
        }
    }

    Ok(deleted_map)
}

async fn load_active_ids(pool: &SqlitePool, table: &str) -> Result<HashSet<String>, String> {
    let sql = format!("SELECT id FROM {} WHERE deleted_at IS NULL", table);
    let rows: Vec<(String,)> = sqlx::query_as(&sql)
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error consultando IDs activos de {}: {}", table, e))?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

/// Cross-checks incoming active records from a `.dsbundle` payload against local active IDs
/// and local deletions (`deletion_tombstones` + local Trash) to compute:
/// - `new_items_count`: active bundle records that neither exist locally nor were deleted locally.
/// - `incoming_locally_deleted`: active bundle records that were previously deleted on this PC.
pub(crate) async fn analyze_incoming_items(
    pool: &SqlitePool,
    payload: &BundlePayload,
    include_vault: bool,
) -> Result<(u64, Vec<BundleIncomingDeletedItem>), String> {
    let deleted_map = load_local_deleted_map(pool, include_vault).await?;
    let active_tech = load_active_ids(pool, "tech_snippets").await?;
    let active_media = load_active_ids(pool, "media_items").await?;
    let active_links = load_active_ids(pool, "links").await?;
    let active_notes = load_active_ids(pool, "notes").await?;
    let active_vault = if include_vault {
        load_active_ids(pool, "vault_items").await?
    } else {
        HashSet::new()
    };

    // Reconstruct Tech hierarchy labels from payload
    let tech_titles: HashMap<&str, &str> = payload
        .tech_titles
        .iter()
        .map(|t| (t.id.as_str(), t.name.as_str()))
        .collect();
    let tech_cats: HashMap<&str, (&str, &str)> = payload
        .tech_categories
        .iter()
        .map(|c| {
            let label = if c.is_system_default != 0 { "" } else { c.name.as_str() };
            (c.id.as_str(), (c.title_id.as_str(), label))
        })
        .collect();
    let tech_subs: HashMap<&str, (&str, &str)> = payload
        .tech_subtitles
        .iter()
        .map(|s| {
            let label = if s.is_system_default != 0 { "" } else { s.name.as_str() };
            (s.id.as_str(), (s.category_id.as_str(), label))
        })
        .collect();

    // Reconstruct Media hierarchy labels from payload
    let media_titles: HashMap<&str, &str> = payload
        .media_titles
        .iter()
        .map(|t| (t.id.as_str(), t.name.as_str()))
        .collect();
    let media_cols: HashMap<&str, (&str, &str)> = payload
        .media_collections
        .iter()
        .map(|c| {
            let label = if c.is_system_default != 0 { "" } else { c.name.as_str() };
            (c.id.as_str(), (c.title_id.as_str(), label))
        })
        .collect();

    let link_folders: HashMap<&str, &str> = payload
        .link_folders
        .iter()
        .map(|f| (f.id.as_str(), f.name.as_str()))
        .collect();

    let note_topics: HashMap<&str, &str> = payload
        .note_topics
        .iter()
        .map(|t| (t.id.as_str(), t.name.as_str()))
        .collect();
    let note_subtopics: HashMap<&str, (&str, &str)> = payload
        .note_subtopics
        .iter()
        .map(|s| {
            let lbl = if s.is_system_default != 0 { "" } else { s.name.as_str() };
            (s.id.as_str(), (s.topic_id.as_str(), lbl))
        })
        .collect();

    let mut new_items_count = 0_u64;
    let mut incoming_deleted = Vec::new();

    for snip in &payload.tech_snippets {
        if active_tech.contains(&snip.id) {
            continue;
        }
        if let Some(local_deleted_at) = deleted_map.get(&("tech".into(), snip.id.clone())) {
            let (t_name, c_name, s_name) = match tech_subs.get(snip.subtitle_id.as_str()) {
                Some((cat_id, s_lbl)) => match tech_cats.get(*cat_id) {
                    Some((title_id, c_lbl)) => {
                        let t_lbl = tech_titles.get(*title_id).copied().unwrap_or("");
                        (t_lbl, *c_lbl, *s_lbl)
                    }
                    None => ("", "", *s_lbl),
                },
                None => ("", "", ""),
            };
            incoming_deleted.push(BundleIncomingDeletedItem {
                module: "tech".into(),
                entity_id: snip.id.clone(),
                title: snip.title.clone(),
                context_label: join_non_empty(&[t_name, c_name, s_name]),
                local_deleted_at: local_deleted_at.clone(),
                bundle_updated_at: non_empty_opt(&snip.updated_at),
            });
        } else {
            new_items_count += 1;
        }
    }

    for mi in &payload.media_items {
        if active_media.contains(&mi.id) {
            continue;
        }
        if let Some(local_deleted_at) = deleted_map.get(&("media".into(), mi.id.clone())) {
            let (t_name, c_name) = match media_cols.get(mi.collection_id.as_str()) {
                Some((title_id, c_lbl)) => {
                    let t_lbl = media_titles.get(*title_id).copied().unwrap_or("");
                    (t_lbl, *c_lbl)
                }
                None => ("", ""),
            };
            incoming_deleted.push(BundleIncomingDeletedItem {
                module: "media".into(),
                entity_id: mi.id.clone(),
                title: mi.title.clone(),
                context_label: join_non_empty(&[t_name, c_name]),
                local_deleted_at: local_deleted_at.clone(),
                bundle_updated_at: non_empty_opt(&mi.updated_at),
            });
        } else {
            new_items_count += 1;
        }
    }

    if include_vault {
        for vi in &payload.vault_items {
            if active_vault.contains(&vi.id) {
                continue;
            }
            if let Some(local_deleted_at) = deleted_map.get(&("vault".into(), vi.id.clone())) {
                let context_label = match vi
                    .version_label
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    Some(v) => format!("{} · {}", vi.status, v),
                    None => vi.status.clone(),
                };
                incoming_deleted.push(BundleIncomingDeletedItem {
                    module: "vault".into(),
                    entity_id: vi.id.clone(),
                    title: vi.title.clone(),
                    context_label,
                    local_deleted_at: local_deleted_at.clone(),
                    bundle_updated_at: non_empty_opt(&vi.updated_at),
                });
            } else {
                new_items_count += 1;
            }
        }
    }

    for link in &payload.links {
        if active_links.contains(&link.id) {
            continue;
        }
        if let Some(local_deleted_at) = deleted_map.get(&("links".into(), link.id.clone())) {
            let fname = link
                .folder_id
                .as_deref()
                .and_then(|fid| link_folders.get(fid).copied())
                .unwrap_or("");
            incoming_deleted.push(BundleIncomingDeletedItem {
                module: "links".into(),
                entity_id: link.id.clone(),
                title: link.title.clone(),
                context_label: join_non_empty(&[fname, link.kind.as_str()]),
                local_deleted_at: local_deleted_at.clone(),
                bundle_updated_at: non_empty_opt(&link.updated_at),
            });
        } else {
            new_items_count += 1;
        }
    }

    for note in &payload.notes {
        if active_notes.contains(&note.id) {
            continue;
        }
        if let Some(local_deleted_at) = deleted_map.get(&("notes".into(), note.id.clone())) {
            let context_label = match note
                .subtopic_id
                .as_deref()
                .and_then(|sid| note_subtopics.get(sid))
            {
                Some((topic_id, sub_lbl)) => {
                    let t_lbl = note_topics.get(*topic_id).copied().unwrap_or("");
                    let joined = join_non_empty(&[t_lbl, *sub_lbl]);
                    if joined.is_empty() {
                        "Sin tema".to_string()
                    } else {
                        joined
                    }
                }
                None => "Sin tema".to_string(),
            };
            incoming_deleted.push(BundleIncomingDeletedItem {
                module: "notes".into(),
                entity_id: note.id.clone(),
                title: note.title.clone(),
                context_label,
                local_deleted_at: local_deleted_at.clone(),
                bundle_updated_at: non_empty_opt(&note.updated_at),
            });
        } else {
            new_items_count += 1;
        }
    }

    incoming_deleted.sort_by(|a, b| {
        b.local_deleted_at
            .cmp(&a.local_deleted_at)
            .then_with(|| a.title.cmp(&b.title))
    });

    Ok((new_items_count, incoming_deleted))
}
