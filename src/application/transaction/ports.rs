use super::TransactionResult;
use crate::domain::Transaction;

/// Port: transaction persistence.
pub trait TransactionRepo {
    fn find_by_id(&self, id: i32) -> TransactionResult<Option<Transaction>>;
    fn list_all(&self) -> TransactionResult<Vec<Transaction>>;
    fn create(
        &self,
        user_id: i32,
        category_id: i32,
        amount_cents: i32,
        note: Option<&str>,
    ) -> TransactionResult<Transaction>;
    fn update(
        &self,
        id: i32,
        user_id: i32,
        category_id: i32,
        amount_cents: i32,
        note: Option<&str>,
    ) -> TransactionResult<Transaction>;
    fn delete(&self, id: i32) -> TransactionResult<()>;
}

