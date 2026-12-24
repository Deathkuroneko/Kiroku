-- Paso 4D: Flexible placement for Tech (direct under Title or Category) and Media (direct under Title).
ALTER TABLE tech_categories ADD COLUMN is_system_default INTEGER NOT NULL DEFAULT 0;
ALTER TABLE tech_subtitles ADD COLUMN is_system_default INTEGER NOT NULL DEFAULT 0;
ALTER TABLE media_collections ADD COLUMN is_system_default INTEGER NOT NULL DEFAULT 0;
