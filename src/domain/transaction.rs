#[derive(Debug, Clone)]
pub struct Transaction {
    pub id: i32,
    pub user_id: i32,
    pub category_id: i32,
    pub amount_cents: i32,
    pub note: Option<String>,
    pub created_at: i32,
}

