pub mod queries;
pub mod tree;
pub mod writes;

pub use queries::{get_by_id, list_paginated, list_trash};
pub use tree::{
    ensure_default_subtopic_tx, get_tree, list_active_note_ids_for_subtopic,
    list_active_note_ids_for_topic, save_subtopic, save_topic, soft_delete_subtopic,
    soft_delete_topic,
};
pub use writes::{
    create_staged_attachment, empty_trash, hard_delete, restore, save_note, soft_delete,
    toggle_favorite,
};
