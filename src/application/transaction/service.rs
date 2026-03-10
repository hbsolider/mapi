use super::dto::{CreateTransactionInput, UpdateTransactionInput, TransactionResponse};
use super::ports::TransactionRepo;

#[derive(Debug)]
pub enum TransactionError {
    NotFound,
    InvalidReference,
    Internal(String),
}

pub type TransactionResult<T> = Result<T, TransactionError>;

pub struct TransactionService;

impl TransactionService {
    pub fn list<R: TransactionRepo>(repo: &R) -> TransactionResult<Vec<TransactionResponse>> {
        let list = repo.list_all()?;
        Ok(list.into_iter().map(TransactionResponse::from).collect())
    }

    pub fn get_by_id<R: TransactionRepo>(
        repo: &R,
        id: i32,
    ) -> TransactionResult<TransactionResponse> {
        let tx = repo.find_by_id(id)?.ok_or(TransactionError::NotFound)?;
        Ok(TransactionResponse::from(tx))
    }

    pub fn create<R: TransactionRepo>(
        repo: &R,
        input: CreateTransactionInput,
    ) -> TransactionResult<TransactionResponse> {
        if input.amount_cents == 0 {
            return Err(TransactionError::Internal(
                "amount_cents must not be zero".into(),
            ));
        }
        let created = repo.create(
            input.user_id,
            input.category_id,
            input.amount_cents,
            input.note.as_deref(),
        )?;
        Ok(TransactionResponse::from(created))
    }

    pub fn update<R: TransactionRepo>(
        repo: &R,
        id: i32,
        input: UpdateTransactionInput,
    ) -> TransactionResult<TransactionResponse> {
        if input.amount_cents == 0 {
            return Err(TransactionError::Internal(
                "amount_cents must not be zero".into(),
            ));
        }
        // Ensure it exists first for clearer error
        if repo.find_by_id(id)?.is_none() {
            return Err(TransactionError::NotFound);
        }
        let updated = repo.update(
            id,
            input.user_id,
            input.category_id,
            input.amount_cents,
            input.note.as_deref(),
        )?;
        Ok(TransactionResponse::from(updated))
    }

    pub fn delete<R: TransactionRepo>(repo: &R, id: i32) -> TransactionResult<()> {
        if repo.find_by_id(id)?.is_none() {
            return Err(TransactionError::NotFound);
        }
        repo.delete(id)
    }
}

