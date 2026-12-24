-- ==========================================
-- 1. CORE (Configuración, Adjuntos, Raíces, Tags)
-- ==========================================

CREATE TABLE app_settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE attachments (
    id TEXT PRIMARY KEY,                  -- UUID v7
    sha256_hash TEXT NOT NULL UNIQUE,     -- Evita duplicados en disco
    category TEXT NOT NULL CHECK (category IN ('tech', 'media', 'vault')),
    relative_path TEXT NOT NULL,          -- Siempre con '/' (ej: attachments/vault/xxx.avif)
    thumb_path TEXT NOT NULL,
    width INTEGER,
    height INTEGER,
    size_bytes INTEGER,
    created_at TEXT NOT NULL
);

CREATE TABLE storage_roots (
    id TEXT PRIMARY KEY,                  -- UUID v7
    name TEXT NOT NULL,                   -- Ej: "PC Juegos D", "Servidor Casa"
    location_type TEXT NOT NULL CHECK (location_type IN ('pc', 'server', 'external')),
    path_windows TEXT,                    -- Ej: D:\Descargas\Juegos
    path_linux TEXT,                      -- Ej: /home/ekkd/Descargas
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE tags (
    id TEXT PRIMARY KEY,                  -- UUID v7
    color TEXT NOT NULL DEFAULT 'blue',
    name_es TEXT NOT NULL,
    name_en TEXT,
    name_jp TEXT,
    name_romaji TEXT,
    aliases_text TEXT,                    -- Sinónimos extra separados por coma
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

-- ==========================================
-- 2. MÓDULO TECH
-- ==========================================

CREATE TABLE tech_titles (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    position INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE tech_categories (
    id TEXT PRIMARY KEY,
    title_id TEXT NOT NULL REFERENCES tech_titles(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    color TEXT NOT NULL DEFAULT 'blue',
    position INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE tech_subtitles (
    id TEXT PRIMARY KEY,
    category_id TEXT NOT NULL REFERENCES tech_categories(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    is_primary INTEGER NOT NULL DEFAULT 1, -- 1 = Principal, 0 = Secundario
    position INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE tech_subtitle_links (
    secondary_subtitle_id TEXT NOT NULL REFERENCES tech_subtitles(id) ON DELETE CASCADE,
    primary_subtitle_id TEXT NOT NULL REFERENCES tech_subtitles(id) ON DELETE CASCADE,
    PRIMARY KEY (secondary_subtitle_id, primary_subtitle_id)
);

CREATE TABLE tech_snippets (
    id TEXT PRIMARY KEY,
    subtitle_id TEXT NOT NULL REFERENCES tech_subtitles(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    description TEXT,
    is_favorite INTEGER NOT NULL DEFAULT 0,
    attachment_id TEXT REFERENCES attachments(id) ON DELETE SET NULL,
    position INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE tech_snippet_blocks (
    id TEXT PRIMARY KEY,
    snippet_id TEXT NOT NULL REFERENCES tech_snippets(id) ON DELETE CASCADE,
    block_type TEXT NOT NULL CHECK (block_type IN ('code', 'text')),
    title TEXT,
    language TEXT,
    content TEXT NOT NULL DEFAULT '',
    is_collapsed INTEGER NOT NULL DEFAULT 0,
    position INTEGER NOT NULL DEFAULT 0
);

-- ==========================================
-- 3. MÓDULO MEDIA
-- ==========================================

CREATE TABLE media_titles (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    position INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE media_collections (
    id TEXT PRIMARY KEY,
    title_id TEXT NOT NULL REFERENCES media_titles(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    position INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE media_items (
    id TEXT PRIMARY KEY,
    collection_id TEXT NOT NULL REFERENCES media_collections(id) ON DELETE CASCADE,
    subtype TEXT NOT NULL CHECK (subtype IN ('episodic', 'game', 'general')),
    title TEXT NOT NULL,
    alt_title_en TEXT,
    alt_title_jp TEXT,
    alt_title_romaji TEXT,
    status TEXT NOT NULL DEFAULT 'none',
    release_year INTEGER,
    synopsis TEXT,
    notes TEXT,
    attachment_id TEXT REFERENCES attachments(id) ON DELETE SET NULL,
    metadata_json TEXT NOT NULL DEFAULT '{}',       -- Estudio, temporadas, horas, plataforma...
    links_json TEXT NOT NULL DEFAULT '[]',          -- [{ label, url }]
    custom_fields_json TEXT NOT NULL DEFAULT '[]',  -- [{ key, value }]
    position INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE media_item_tags (
    item_id TEXT NOT NULL REFERENCES media_items(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (item_id, tag_id)
);

-- ==========================================
-- 4. MÓDULO VAULT (Colección H / Archivo Privado)
-- ==========================================

CREATE TABLE vault_items (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    alt_title_en TEXT,
    alt_title_jp TEXT,
    alt_title_romaji TEXT,
    aliases_text TEXT,
    status TEXT NOT NULL DEFAULT 'pending',          -- pending, seen, playing, completed, paused, dropped
    version_label TEXT,                              -- Ej: v1.4.2, Final
    rating INTEGER CHECK (rating BETWEEN 1 AND 10),
    description TEXT,
    notes TEXT,
    attachment_id TEXT REFERENCES attachments(id) ON DELETE SET NULL,
    execution_type TEXT NOT NULL DEFAULT 'portable'
        CHECK (execution_type IN ('installable', 'portable', 'emulated', 'apk', 'web', 'other')),
    storage_status TEXT NOT NULL DEFAULT 'none'
        CHECK (storage_status IN ('pc', 'server', 'both', 'deleted', 'none')),
    storage_root_id TEXT REFERENCES storage_roots(id) ON DELETE SET NULL,
    relative_folder TEXT,                            -- Subcarpeta opcional dentro del root
    file_name TEXT,                                  -- Nombre exacto detectado del archivo
    file_ext TEXT,                                   -- .rar, .zip, .7z, .apk, .iso...
    file_size_bytes INTEGER,
    links_json TEXT NOT NULL DEFAULT '[]',
    custom_fields_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE TABLE vault_item_tags (
    item_id TEXT NOT NULL REFERENCES vault_items(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (item_id, tag_id)
);

-- ==========================================
-- 5. ÍNDICE DE BÚSQUEDA UNIFICADO (FTS5 Trigram)
-- ==========================================
-- searchable_text almacena texto normalizado (minúsculas y sin tildes) con títulos,
-- alias ES/EN/JP/Romaji, nombres de tags en todos los idiomas, sinopsis y nombre de archivo.
-- Para búsquedas de 1-2 caracteres el backend usa LIKE; de 3+ usa FTS5 MATCH.

CREATE VIRTUAL TABLE search_index USING fts5(
    entity_type UNINDEXED,     -- 'tech_snippet' | 'media_item' | 'vault_item'
    entity_id UNINDEXED,
    module UNINDEXED,          -- 'tech' | 'media' | 'vault'
    title_display UNINDEXED,
    thumb_path UNINDEXED,
    tags_preview UNINDEXED,    -- JSON ligero con los tags para el popup Top 5
    searchable_text,
    tokenize = 'trigram'
);

-- ==========================================
-- 6. ÍNDICES DE RENDIMIENTO (FKs, Filtros y Orden)
-- ==========================================

-- Core
CREATE INDEX IF NOT EXISTS idx_attachments_category ON attachments(category);
CREATE INDEX IF NOT EXISTS idx_storage_roots_updated_at ON storage_roots(updated_at);
CREATE INDEX IF NOT EXISTS idx_tags_deleted_at ON tags(deleted_at);
CREATE INDEX IF NOT EXISTS idx_tags_updated_at ON tags(updated_at);

-- Tech
CREATE INDEX IF NOT EXISTS idx_tech_titles_deleted_at ON tech_titles(deleted_at);
CREATE INDEX IF NOT EXISTS idx_tech_categories_title_id ON tech_categories(title_id);
CREATE INDEX IF NOT EXISTS idx_tech_categories_deleted_at ON tech_categories(deleted_at);
CREATE INDEX IF NOT EXISTS idx_tech_subtitles_category_id ON tech_subtitles(category_id);
CREATE INDEX IF NOT EXISTS idx_tech_subtitles_deleted_at ON tech_subtitles(deleted_at);
CREATE INDEX IF NOT EXISTS idx_tech_subtitle_links_primary ON tech_subtitle_links(primary_subtitle_id);
CREATE INDEX IF NOT EXISTS idx_tech_snippets_subtitle_id ON tech_snippets(subtitle_id);
CREATE INDEX IF NOT EXISTS idx_tech_snippets_attachment_id ON tech_snippets(attachment_id);
CREATE INDEX IF NOT EXISTS idx_tech_snippets_deleted_at ON tech_snippets(deleted_at);
CREATE INDEX IF NOT EXISTS idx_tech_snippets_updated_at ON tech_snippets(updated_at);
CREATE INDEX IF NOT EXISTS idx_tech_snippet_blocks_snippet_id ON tech_snippet_blocks(snippet_id);

-- Media
CREATE INDEX IF NOT EXISTS idx_media_titles_deleted_at ON media_titles(deleted_at);
CREATE INDEX IF NOT EXISTS idx_media_collections_title_id ON media_collections(title_id);
CREATE INDEX IF NOT EXISTS idx_media_collections_deleted_at ON media_collections(deleted_at);
CREATE INDEX IF NOT EXISTS idx_media_items_collection_id ON media_items(collection_id);
CREATE INDEX IF NOT EXISTS idx_media_items_attachment_id ON media_items(attachment_id);
CREATE INDEX IF NOT EXISTS idx_media_items_deleted_at ON media_items(deleted_at);
CREATE INDEX IF NOT EXISTS idx_media_items_status ON media_items(status);
CREATE INDEX IF NOT EXISTS idx_media_items_updated_at ON media_items(updated_at);
CREATE INDEX IF NOT EXISTS idx_media_item_tags_tag_id ON media_item_tags(tag_id);

-- Vault
CREATE INDEX IF NOT EXISTS idx_vault_items_attachment_id ON vault_items(attachment_id);
CREATE INDEX IF NOT EXISTS idx_vault_items_storage_root_id ON vault_items(storage_root_id);
CREATE INDEX IF NOT EXISTS idx_vault_items_deleted_at ON vault_items(deleted_at);
CREATE INDEX IF NOT EXISTS idx_vault_items_status ON vault_items(status);
CREATE INDEX IF NOT EXISTS idx_vault_items_storage_status ON vault_items(storage_status);
CREATE INDEX IF NOT EXISTS idx_vault_items_updated_at ON vault_items(updated_at);
CREATE INDEX IF NOT EXISTS idx_vault_item_tags_tag_id ON vault_item_tags(tag_id);


-- ==========================================
-- 6. ÍNDICES DE RENDIMIENTO (FKs, Filtros y Orden)
-- ==========================================

-- Core
CREATE INDEX IF NOT EXISTS idx_attachments_category ON attachments(category);
CREATE INDEX IF NOT EXISTS idx_storage_roots_updated_at ON storage_roots(updated_at);
CREATE INDEX IF NOT EXISTS idx_tags_deleted_at ON tags(deleted_at);
CREATE INDEX IF NOT EXISTS idx_tags_updated_at ON tags(updated_at);

-- Tech
CREATE INDEX IF NOT EXISTS idx_tech_titles_deleted_at ON tech_titles(deleted_at);
CREATE INDEX IF NOT EXISTS idx_tech_categories_title_id ON tech_categories(title_id);
CREATE INDEX IF NOT EXISTS idx_tech_categories_deleted_at ON tech_categories(deleted_at);
CREATE INDEX IF NOT EXISTS idx_tech_subtitles_category_id ON tech_subtitles(category_id);
CREATE INDEX IF NOT EXISTS idx_tech_subtitles_deleted_at ON tech_subtitles(deleted_at);
CREATE INDEX IF NOT EXISTS idx_tech_subtitle_links_primary ON tech_subtitle_links(primary_subtitle_id);
CREATE INDEX IF NOT EXISTS idx_tech_snippets_subtitle_id ON tech_snippets(subtitle_id);
CREATE INDEX IF NOT EXISTS idx_tech_snippets_attachment_id ON tech_snippets(attachment_id);
CREATE INDEX IF NOT EXISTS idx_tech_snippets_deleted_at ON tech_snippets(deleted_at);
CREATE INDEX IF NOT EXISTS idx_tech_snippets_updated_at ON tech_snippets(updated_at);
CREATE INDEX IF NOT EXISTS idx_tech_snippet_blocks_snippet_id ON tech_snippet_blocks(snippet_id);

-- Media
CREATE INDEX IF NOT EXISTS idx_media_titles_deleted_at ON media_titles(deleted_at);
CREATE INDEX IF NOT EXISTS idx_media_collections_title_id ON media_collections(title_id);
CREATE INDEX IF NOT EXISTS idx_media_collections_deleted_at ON media_collections(deleted_at);
CREATE INDEX IF NOT EXISTS idx_media_items_collection_id ON media_items(collection_id);
CREATE INDEX IF NOT EXISTS idx_media_items_attachment_id ON media_items(attachment_id);
CREATE INDEX IF NOT EXISTS idx_media_items_deleted_at ON media_items(deleted_at);
CREATE INDEX IF NOT EXISTS idx_media_items_status ON media_items(status);
CREATE INDEX IF NOT EXISTS idx_media_items_updated_at ON media_items(updated_at);
CREATE INDEX IF NOT EXISTS idx_media_item_tags_tag_id ON media_item_tags(tag_id);

-- Vault
CREATE INDEX IF NOT EXISTS idx_vault_items_attachment_id ON vault_items(attachment_id);
CREATE INDEX IF NOT EXISTS idx_vault_items_storage_root_id ON vault_items(storage_root_id);
CREATE INDEX IF NOT EXISTS idx_vault_items_deleted_at ON vault_items(deleted_at);
CREATE INDEX IF NOT EXISTS idx_vault_items_status ON vault_items(status);
CREATE INDEX IF NOT EXISTS idx_vault_items_storage_status ON vault_items(storage_status);
CREATE INDEX IF NOT EXISTS idx_vault_items_updated_at ON vault_items(updated_at);
CREATE INDEX IF NOT EXISTS idx_vault_item_tags_tag_id ON vault_item_tags(tag_id);