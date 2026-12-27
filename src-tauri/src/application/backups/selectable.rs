use std::collections::HashMap;

use sqlx::SqlitePool;

use super::bundle_models::{SelectableItemSummary, SelectableItemsResponse};

pub async fn list_selectable_items(
    pool: &SqlitePool,
    include_vault: bool,
) -> Result<SelectableItemsResponse, String> {
    let tech_rows: Vec<(String, String, String, String, String)> = sqlx::query_as(
        r#"
        SELECT s.id, s.title, t.name,
               CASE WHEN c.is_system_default = 1 THEN '' ELSE c.name END,
               CASE WHEN sub.is_system_default = 1 THEN '' ELSE sub.name END
        FROM tech_snippets s
        INNER JOIN tech_subtitles sub ON sub.id = s.subtitle_id AND sub.deleted_at IS NULL
        INNER JOIN tech_categories c ON c.id = sub.category_id AND c.deleted_at IS NULL
        INNER JOIN tech_titles t ON t.id = c.title_id AND t.deleted_at IS NULL
        WHERE s.deleted_at IS NULL
        ORDER BY t.position ASC, c.position ASC, sub.position ASC, s.title COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando snippets seleccionables: {}", e))?;

    let tech = tech_rows
        .into_iter()
        .map(|(id, title, t, c, sub)| {
            let parts: Vec<&str> = [t.as_str(), c.as_str(), sub.as_str()]
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect();
            SelectableItemSummary {
                id,
                title,
                context_path: parts.join(" › "),
                tags: Vec::new(),
            }
        })
        .collect();

    let media_tag_pairs: Vec<(String, String)> = sqlx::query_as(
        r#"
        SELECT mit.item_id, t.name_es
        FROM media_item_tags mit
        INNER JOIN tags t ON t.id = mit.tag_id AND t.deleted_at IS NULL
        ORDER BY t.name_es COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;
    let mut media_tags: HashMap<String, Vec<String>> = HashMap::new();
    for (item_id, name) in media_tag_pairs {
        media_tags.entry(item_id).or_default().push(name);
    }

    let media_rows: Vec<(String, String, String, String)> = sqlx::query_as(
        r#"
        SELECT mi.id, mi.title, mt.name,
               CASE WHEN mc.is_system_default = 1 THEN '' ELSE mc.name END
        FROM media_items mi
        INNER JOIN media_collections mc ON mc.id = mi.collection_id AND mc.deleted_at IS NULL
        INNER JOIN media_titles mt ON mt.id = mc.title_id AND mt.deleted_at IS NULL
        WHERE mi.deleted_at IS NULL
        ORDER BY mt.position ASC, mc.position ASC, mi.title COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando fichas Media seleccionables: {}", e))?;

    let media = media_rows
        .into_iter()
        .map(|(id, title, t, c)| {
            let context_path = if c.is_empty() {
                t
            } else {
                format!("{} › {}", t, c)
            };
            let tags = media_tags.remove(&id).unwrap_or_default();
            SelectableItemSummary {
                id,
                title,
                context_path,
                tags,
            }
        })
        .collect();

    let vault = if include_vault {
        let vault_tag_pairs: Vec<(String, String)> = sqlx::query_as(
            r#"
            SELECT vit.item_id, t.name_es
            FROM vault_item_tags vit
            INNER JOIN tags t ON t.id = vit.tag_id AND t.deleted_at IS NULL
            ORDER BY t.name_es COLLATE NOCASE ASC
            "#,
        )
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
        let mut vault_tags: HashMap<String, Vec<String>> = HashMap::new();
        for (item_id, name) in vault_tag_pairs {
            vault_tags.entry(item_id).or_default().push(name);
        }

        let vault_rows: Vec<(String, String, String, Option<String>)> = sqlx::query_as(
            r#"
            SELECT id, title, status, version_label
            FROM vault_items
            WHERE deleted_at IS NULL
            ORDER BY title COLLATE NOCASE ASC
            "#,
        )
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error listando registros Vault seleccionables: {}", e))?;

        vault_rows
            .into_iter()
            .map(|(id, title, status, ver)| {
                let context_path = match ver.filter(|v| !v.trim().is_empty()) {
                    Some(v) => format!("{} · {}", status, v),
                    None => status,
                };
                let tags = vault_tags.remove(&id).unwrap_or_default();
                SelectableItemSummary {
                    id,
                    title,
                    context_path,
                    tags,
                }
            })
            .collect()
    } else {
        Vec::new()
    };

    let link_tag_pairs: Vec<(String, String)> = sqlx::query_as(
        r#"
        SELECT lt.link_id, t.name_es
        FROM link_tags lt
        INNER JOIN tags t ON t.id = lt.tag_id AND t.deleted_at IS NULL
        ORDER BY t.name_es COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;
    let mut link_tags: HashMap<String, Vec<String>> = HashMap::new();
    for (link_id, name) in link_tag_pairs {
        link_tags.entry(link_id).or_default().push(name);
    }

    let link_rows: Vec<(String, String, Option<String>, String)> = sqlx::query_as(
        r#"
        SELECT l.id, l.title, f.name, l.kind
        FROM links l
        LEFT JOIN link_folders f ON f.id = l.folder_id
        WHERE l.deleted_at IS NULL
        ORDER BY l.title COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando recursos seleccionables: {}", e))?;

    let links = link_rows
        .into_iter()
        .map(|(id, title, folder_name, kind)| {
            let context_path = match folder_name.as_deref().map(str::trim).filter(|s| !s.is_empty())
            {
                Some(fname) => format!("{} › {}", fname, kind),
                None => kind,
            };
            let tags = link_tags.remove(&id).unwrap_or_default();
            SelectableItemSummary {
                id,
                title,
                context_path,
                tags,
            }
        })
        .collect();

    let note_tag_pairs: Vec<(String, String)> = sqlx::query_as(
        r#"
        SELECT nt.note_id, t.name_es
        FROM note_tags nt
        INNER JOIN tags t ON t.id = nt.tag_id AND t.deleted_at IS NULL
        ORDER BY t.name_es COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| e.to_string())?;
    let mut note_tags: HashMap<String, Vec<String>> = HashMap::new();
    for (note_id, name) in note_tag_pairs {
        note_tags.entry(note_id).or_default().push(name);
    }

    let note_rows: Vec<(String, String, Option<String>, Option<String>)> = sqlx::query_as(
        r#"
        SELECT n.id, n.title, t.name,
               CASE WHEN s.is_system_default = 1 THEN NULL ELSE s.name END
        FROM notes n
        LEFT JOIN note_subtopics s ON s.id = n.subtopic_id
        LEFT JOIN note_topics t ON t.id = s.topic_id
        WHERE n.deleted_at IS NULL
        ORDER BY n.title COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando notas seleccionables: {}", e))?;

    let notes = note_rows
        .into_iter()
        .map(|(id, title, topic_name, sub_name)| {
            let context_path = match (
                topic_name.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                sub_name.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            ) {
                (Some(t), Some(s)) => format!("{} › {}", t, s),
                (Some(t), None) => t.to_string(),
                _ => "Sin tema".to_string(),
            };
            let tags = note_tags.remove(&id).unwrap_or_default();
            SelectableItemSummary {
                id,
                title,
                context_path,
                tags,
            }
        })
        .collect();

    Ok(SelectableItemsResponse {
        tech,
        media,
        vault,
        links,
        notes,
    })
}
