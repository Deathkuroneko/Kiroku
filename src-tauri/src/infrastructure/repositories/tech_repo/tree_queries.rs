use std::collections::HashMap;

use sqlx::SqlitePool;

use crate::domain::tech::{
    TechCategoryNode, TechLinkedSubtitleRef, TechSubtitleNode, TechTitleNode,
};

pub async fn list_tree(pool: &SqlitePool) -> Result<Vec<TechTitleNode>, String> {
    let titles: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT id, name, position FROM tech_titles WHERE deleted_at IS NULL ORDER BY position ASC, name COLLATE NOCASE ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando títulos Tech: {}", e))?;

    let categories: Vec<(String, String, String, String, i64, bool)> = sqlx::query_as(
        "SELECT id, title_id, name, color, position, is_system_default FROM tech_categories WHERE deleted_at IS NULL ORDER BY position ASC, name COLLATE NOCASE ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando categorías Tech: {}", e))?;

    let subtitles: Vec<(String, String, String, bool, i64, bool, i64)> = sqlx::query_as(
        r#"
        SELECT sub.id, sub.category_id, sub.name, sub.is_primary, sub.position,
               sub.is_system_default, COUNT(s.id) AS snippet_count
        FROM tech_subtitles sub
        LEFT JOIN tech_snippets s ON s.subtitle_id = sub.id AND s.deleted_at IS NULL
        WHERE sub.deleted_at IS NULL
        GROUP BY sub.id
        ORDER BY sub.position ASC, sub.name COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando subtítulos Tech: {}", e))?;

    let links: Vec<(String, String)> = sqlx::query_as(
        r#"
        SELECT l.secondary_subtitle_id, l.primary_subtitle_id
        FROM tech_subtitle_links l
        INNER JOIN tech_subtitles p ON p.id = l.primary_subtitle_id AND p.deleted_at IS NULL
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error cargando enlaces de subtítulos: {}", e))?;

    let mut links_map: HashMap<String, Vec<String>> = HashMap::new();
    for (sec, prim) in links {
        links_map.entry(sec).or_default().push(prim);
    }

    let mut subs_by_cat: HashMap<String, Vec<TechSubtitleNode>> = HashMap::new();
    let mut direct_counts_by_cat: HashMap<String, i64> = HashMap::new();
    for (id, category_id, name, is_primary, position, is_system_default, snippet_count) in subtitles
    {
        if is_system_default {
            *direct_counts_by_cat.entry(category_id).or_default() += snippet_count;
            continue;
        }
        let linked_primary_ids = links_map.remove(&id).unwrap_or_default();
        subs_by_cat
            .entry(category_id.clone())
            .or_default()
            .push(TechSubtitleNode {
                id,
                category_id,
                name,
                is_primary,
                position,
                snippet_count,
                linked_primary_ids,
            });
    }

    let mut cats_by_title: HashMap<String, Vec<TechCategoryNode>> = HashMap::new();
    let mut direct_counts_by_title: HashMap<String, i64> = HashMap::new();
    for (id, title_id, name, color, position, is_system_default) in categories {
        let subs = subs_by_cat.remove(&id).unwrap_or_default();
        let direct_cat_count = direct_counts_by_cat.remove(&id).unwrap_or(0);
        let snippet_count: i64 = subs.iter().map(|s| s.snippet_count).sum::<i64>() + direct_cat_count;
        if is_system_default {
            *direct_counts_by_title.entry(title_id).or_default() += snippet_count;
            continue;
        }
        cats_by_title
            .entry(title_id.clone())
            .or_default()
            .push(TechCategoryNode {
                id,
                title_id,
                name,
                color,
                position,
                snippet_count,
                subtitles: subs,
            });
    }

    Ok(titles
        .into_iter()
        .map(|(id, name, position)| {
            let cats = cats_by_title.remove(&id).unwrap_or_default();
            let direct_title_count = direct_counts_by_title.remove(&id).unwrap_or(0);
            let snippet_count = cats.iter().map(|c| c.snippet_count).sum::<i64>() + direct_title_count;
            TechTitleNode {
                id,
                name,
                position,
                snippet_count,
                categories: cats,
            }
        })
        .collect())
}

pub async fn list_primary_subtitles(
    pool: &SqlitePool,
) -> Result<Vec<TechLinkedSubtitleRef>, String> {
    sqlx::query_as::<_, TechLinkedSubtitleRef>(
        r#"
        SELECT sub.id, sub.name,
               c.name AS category_name, c.color AS category_color,
               t.name AS title_name
        FROM tech_subtitles sub
        INNER JOIN tech_categories c ON c.id = sub.category_id AND c.deleted_at IS NULL
        INNER JOIN tech_titles t ON t.id = c.title_id AND t.deleted_at IS NULL
        WHERE sub.deleted_at IS NULL AND sub.is_primary = 1
          AND sub.is_system_default = 0 AND c.is_system_default = 0
        ORDER BY t.position ASC, c.position ASC, sub.position ASC, sub.name COLLATE NOCASE ASC
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| format!("Error listando subtítulos principales: {}", e))
}

pub async fn get_subtitle_associations(
    pool: &SqlitePool,
    subtitle_id: &str,
) -> Result<Vec<TechLinkedSubtitleRef>, String> {
    let row: Option<(bool,)> = sqlx::query_as(
        "SELECT is_primary FROM tech_subtitles WHERE id = ?1 AND deleted_at IS NULL",
    )
    .bind(subtitle_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("Error consultando subtítulo: {}", e))?;

    let Some((is_primary,)) = row else {
        return Ok(Vec::new());
    };

    let sql = if is_primary {
        r#"
        SELECT sub.id, sub.name,
               c.name AS category_name, c.color AS category_color,
               t.name AS title_name
        FROM tech_subtitle_links l
        INNER JOIN tech_subtitles sub ON sub.id = l.secondary_subtitle_id AND sub.deleted_at IS NULL
        INNER JOIN tech_categories c ON c.id = sub.category_id AND c.deleted_at IS NULL
        INNER JOIN tech_titles t ON t.id = c.title_id AND t.deleted_at IS NULL
        WHERE l.primary_subtitle_id = ?1
        ORDER BY t.name COLLATE NOCASE ASC, sub.name COLLATE NOCASE ASC
        "#
    } else {
        r#"
        SELECT sub.id, sub.name,
               c.name AS category_name, c.color AS category_color,
               t.name AS title_name
        FROM tech_subtitle_links l
        INNER JOIN tech_subtitles sub ON sub.id = l.primary_subtitle_id AND sub.deleted_at IS NULL
        INNER JOIN tech_categories c ON c.id = sub.category_id AND c.deleted_at IS NULL
        INNER JOIN tech_titles t ON t.id = c.title_id AND t.deleted_at IS NULL
        WHERE l.secondary_subtitle_id = ?1
        ORDER BY t.name COLLATE NOCASE ASC, sub.name COLLATE NOCASE ASC
        "#
    };

    sqlx::query_as::<_, TechLinkedSubtitleRef>(sql)
        .bind(subtitle_id)
        .fetch_all(pool)
        .await
        .map_err(|e| format!("Error cargando asociaciones de subtítulo: {}", e))
}
