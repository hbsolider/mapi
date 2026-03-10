-- SQLite 3.35+ supports DROP COLUMN
CREATE TABLE categories_new (
    id INTEGER PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    created_at INTEGER NOT NULL
);
INSERT INTO categories_new (id, name, created_at) SELECT id, name, created_at FROM categories;
DROP TABLE categories;
ALTER TABLE categories_new RENAME TO categories;
CREATE INDEX idx_categories_name ON categories(name);
