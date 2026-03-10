-- Add type field to categories (e.g. income, expense, transfer)
ALTER TABLE categories ADD COLUMN category_type TEXT NOT NULL DEFAULT 'expense';

CREATE INDEX idx_categories_type ON categories(category_type);
