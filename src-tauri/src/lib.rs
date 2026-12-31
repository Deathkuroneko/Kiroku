pub mod application;
mod commands;
pub mod domain;
pub mod infrastructure;

use tauri::Manager;

use commands::{
    backup_commands, core_commands, link_commands, media_commands, media_module_commands,
    note_commands, search_commands, system_commands, tech_commands, vault_commands,
};
use infrastructure::db::{init_db, DbState};
use infrastructure::paths::ensure_attachment_directories;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            if let Err(err) = ensure_attachment_directories(app.handle()) {
                log::warn!("No se pudieron pre-crear los directorios de adjuntos: {}", err);
            }

            let pool = tauri::async_runtime::block_on(init_db(app.handle()))
                .map_err(|err| std::io::Error::other(err))?;
            app.manage(DbState { pool });

            Ok(())
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            media_commands::process_image_file,
            media_commands::process_image_bytes,
            media_commands::cleanup_attachment_if_orphan,
            media_commands::sweep_orphan_attachments,
            media_commands::attach_cover_to_entity,
            system_commands::reveal_in_file_manager,
            system_commands::open_app_data_dir,
            system_commands::open_external_url,
            system_commands::inspect_file_metadata,
            system_commands::system_get_overview,
            system_commands::system_get_backup_health,
            core_commands::list_storage_roots,
            core_commands::create_storage_root,
            core_commands::update_storage_root,
            core_commands::delete_storage_root,
            core_commands::list_tags,
            core_commands::create_tag,
            core_commands::update_tag,
            core_commands::delete_tag,
            core_commands::get_setting,
            core_commands::set_setting,
            core_commands::import_legacy_v1,
            core_commands::privacy_get_pin_status,
            core_commands::privacy_set_pin,
            core_commands::privacy_verify_pin,
            core_commands::privacy_remove_pin,
            core_commands::reset_all_library_data,
            search_commands::search_quick_top5,
            search_commands::search_paginated,
            vault_commands::vault_list,
            vault_commands::vault_get,
            vault_commands::vault_save,
            vault_commands::vault_soft_delete,
            vault_commands::vault_list_trash,
            vault_commands::vault_restore,
            vault_commands::vault_hard_delete,
            vault_commands::vault_empty_trash,
            vault_commands::vault_check_duplicates,
            vault_commands::vault_list_extensions,
            vault_commands::vault_verify_local_files,
            media_module_commands::media_get_tree,
            media_module_commands::media_save_title,
            media_module_commands::media_delete_title,
            media_module_commands::media_reorder_titles,
            media_module_commands::media_save_collection,
            media_module_commands::media_delete_collection,
            media_module_commands::media_reorder_collections,
            media_module_commands::media_list_items,
            media_module_commands::media_get_item,
            media_module_commands::media_save_item,
            media_module_commands::media_soft_delete_item,
            media_module_commands::media_list_trash,
            media_module_commands::media_restore_item,
            media_module_commands::media_hard_delete_item,
            media_module_commands::media_empty_trash,
            tech_commands::tech_get_tree,
            tech_commands::tech_save_title,
            tech_commands::tech_delete_title,
            tech_commands::tech_reorder_titles,
            tech_commands::tech_save_category,
            tech_commands::tech_delete_category,
            tech_commands::tech_reorder_categories,
            tech_commands::tech_save_subtitle,
            tech_commands::tech_delete_subtitle,
            tech_commands::tech_reorder_subtitles,
            tech_commands::tech_list_primary_subtitles,
            tech_commands::tech_get_subtitle_associations,
            tech_commands::tech_list_snippets,
            tech_commands::tech_get_snippet,
            tech_commands::tech_save_snippet,
            tech_commands::tech_toggle_favorite,
            tech_commands::tech_toggle_block_collapsed,
            tech_commands::tech_soft_delete_snippet,
            tech_commands::tech_list_trash,
            tech_commands::tech_restore_snippet,
            tech_commands::tech_hard_delete_snippet,
            tech_commands::tech_empty_trash,
            tech_commands::tech_list_gallery,
            link_commands::links_list_folders,
            link_commands::links_save_folder,
            link_commands::links_delete_folder,
            link_commands::links_list,
            link_commands::links_get_by_id,
            link_commands::links_save,
            link_commands::links_toggle_favorite,
            link_commands::links_check_duplicate_url,
            link_commands::links_list_kinds,
            link_commands::links_soft_delete,
            link_commands::links_restore,
            link_commands::links_hard_delete,
            link_commands::links_list_trash,
            link_commands::links_empty_trash,
            note_commands::notes_get_tree,
            note_commands::notes_save_topic,
            note_commands::notes_soft_delete_topic,
            note_commands::notes_save_subtopic,
            note_commands::notes_soft_delete_subtopic,
            note_commands::notes_list,
            note_commands::notes_get_by_id,
            note_commands::notes_save,
            note_commands::notes_toggle_favorite,
            note_commands::notes_upload_image_bytes,
            note_commands::notes_upload_image_path,
            note_commands::notes_soft_delete,
            note_commands::notes_restore,
            note_commands::notes_hard_delete,
            note_commands::notes_list_trash,
            note_commands::notes_empty_trash,
            note_commands::notes_export_text,
            note_commands::notes_export_zip,
            backup_commands::backup_get_config,
            backup_commands::backup_save_config,
            backup_commands::backup_run_incremental,
            backup_commands::backup_run_auto_if_due,
            backup_commands::backup_stage_restore,
            backup_commands::app_restart,
            backup_commands::bundle_export,
            backup_commands::bundle_inspect,
            backup_commands::bundle_preview_import,
            backup_commands::bundle_import,
            backup_commands::bundle_list_selectable_items,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Kiroku application");
}
