use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateTransactionInput {
    pub user_id: i32,
    pub category_id: i32,
    pub amount_cents: i32,
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTransactionInput {
    pub user_id: i32,
    pub category_id: i32,
    pub amount_cents: i32,
    pub note: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct TransactionResponse {
    pub id: i32,
    pub user_id: i32,
    pub category_id: i32,
    pub amount_cents: i32,
    pub note: Option<String>,
    pub created_at: i32,
}

impl From<crate::domain::Transaction> for TransactionResponse {
    fn from(t: crate::domain::Transaction) -> Self {
        Self {
            id: t.id,
            user_id: t.user_id,
            category_id: t.category_id,
            amount_cents: t.amount_cents,
            note: t.note,
            created_at: t.created_at,
        }
    }
}

