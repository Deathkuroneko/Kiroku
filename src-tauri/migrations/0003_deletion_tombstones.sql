CREATE TABLE IF NOT EXISTS deletion_tombstones (
    entity_id TEXT NOT NULL,
    module TEXT NOT NULL CHECK (module IN ('tech', 'media', 'vault')),
    deleted_at TEXT NOT NULL,
    PRIMARY KEY (module, entity_id)
);

CREATE INDEX IF NOT EXISTS idx_deletion_tombstones_module
    ON deletion_tombstones(module, deleted_at);
