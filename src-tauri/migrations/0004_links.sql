-- ==========================================
-- MÓDULO RECURSOS (LINKS) — Fase 2.2A
-- ==========================================

CREATE TABLE IF NOT EXISTS link_folders (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    color TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS links (
    id TEXT PRIMARY KEY,
    folder_id TEXT REFERENCES link_folders(id) ON DELETE SET NULL,
    title TEXT NOT NULL,
    url TEXT NOT NULL,
    url_normalized TEXT NOT NULL,
    notes TEXT NOT NULL DEFAULT '',
    kind TEXT NOT NULL DEFAULT 'Herramienta',
    is_favorite INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE IF NOT EXISTS link_tags (
    link_id TEXT NOT NULL REFERENCES links(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (link_id, tag_id)
);

CREATE INDEX IF NOT EXISTS idx_links_url_normalized ON links(url_normalized);
CREATE INDEX IF NOT EXISTS idx_links_folder_deleted ON links(folder_id, deleted_at);
CREATE INDEX IF NOT EXISTS idx_links_kind_deleted ON links(kind, deleted_at);
CREATE INDEX IF NOT EXISTS idx_links_updated ON links(updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_link_tags_tag_id ON link_tags(tag_id);

-- Ampliar CHECK de deletion_tombstones a tech, media, vault, links y notes preservando filas existentes
CREATE TABLE deletion_tombstones_new (
    entity_id TEXT NOT NULL,
    module TEXT NOT NULL CHECK (module IN ('tech', 'media', 'vault', 'links', 'notes')),
    deleted_at TEXT NOT NULL,
    PRIMARY KEY (module, entity_id)
);

INSERT INTO deletion_tombstones_new (entity_id, module, deleted_at)
SELECT entity_id, module, deleted_at FROM deletion_tombstones;

DROP TABLE deletion_tombstones;
ALTER TABLE deletion_tombstones_new RENAME TO deletion_tombstones;

CREATE INDEX IF NOT EXISTS idx_deletion_tombstones_module
    ON deletion_tombstones(module, deleted_at);
