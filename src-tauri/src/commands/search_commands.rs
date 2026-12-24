use tauri::State;

use crate::domain::common::PageResponse;
use crate::domain::search::{PaginatedSearchRequest, QuickSearchRequest, SearchHit};
use crate::infrastructure::db::DbState;
use crate::infrastructure::repositories::search_repo;

#[tauri::command]
pub async fn search_quick_top5(
    db: State<'_, DbState>,
    request: QuickSearchRequest,
) -> Result<Vec<SearchHit>, String> {
    search_repo::quick_search_top5(&db.pool, &request).await
}

#[tauri::command]
pub async fn search_paginated(
    db: State<'_, DbState>,
    request: PaginatedSearchRequest,
) -> Result<PageResponse<SearchHit>, String> {
    search_repo::search_paginated(&db.pool, &request).await
}
