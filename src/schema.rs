// Schema for SQLite: users, categories, transactions.
// Run migrations to create tables; use `diesel migration run` or embed_migrations! at runtime.

diesel::table! {
    users (id) {
        id -> Integer,
        username -> Text,
        password_hash -> Text,
        created_at -> Integer,
    }
}

diesel::table! {
    categories (id) {
        id -> Integer,
        name -> Text,
        category_type -> Text,
        created_at -> Integer,
    }
}

diesel::table! {
    transactions (id) {
        id -> Integer,
        user_id -> Integer,
        category_id -> Integer,
        amount_cents -> Integer,
        note -> Nullable<Text>,
        created_at -> Integer,
    }
}

diesel::joinable!(transactions -> users (user_id));
diesel::joinable!(transactions -> categories (category_id));

diesel::allow_tables_to_appear_in_same_query!(users, categories, transactions);
