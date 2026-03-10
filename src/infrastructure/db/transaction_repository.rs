use crate::application::transaction::{TransactionError, TransactionResult, TransactionRepo};
use crate::domain::Transaction;
use crate::schema::transactions;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct TransactionRepository(pub Arc<Mutex<SqliteConnection>>);

impl TransactionRepo for TransactionRepository {
    fn find_by_id(&self, id: i32) -> TransactionResult<Option<Transaction>> {
        let mut conn = self
            .0
            .lock()
            .map_err(|e| TransactionError::Internal(e.to_string()))?;
        let row = transactions::table
            .filter(transactions::id.eq(id))
            .first::<(i32, i32, i32, i32, Option<String>, i32)>(&mut *conn)
            .optional()
            .map_err(|e| TransactionError::Internal(e.to_string()))?;
        Ok(row.map(
            |(id, user_id, category_id, amount_cents, note, created_at)| Transaction {
                id,
                user_id,
                category_id,
                amount_cents,
                note,
                created_at,
            },
        ))
    }

    fn list_all(&self) -> TransactionResult<Vec<Transaction>> {
        let mut conn = self
            .0
            .lock()
            .map_err(|e| TransactionError::Internal(e.to_string()))?;
        let rows = transactions::table
            .order(transactions::created_at.desc())
            .load::<(i32, i32, i32, i32, Option<String>, i32)>(&mut *conn)
            .map_err(|e| TransactionError::Internal(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(
                |(id, user_id, category_id, amount_cents, note, created_at)| Transaction {
                    id,
                    user_id,
                    category_id,
                    amount_cents,
                    note,
                    created_at,
                },
            )
            .collect())
    }

    fn create(
        &self,
        user_id: i32,
        category_id: i32,
        amount_cents: i32,
        note: Option<&str>,
    ) -> TransactionResult<Transaction> {
        let mut conn = self
            .0
            .lock()
            .map_err(|e| TransactionError::Internal(e.to_string()))?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| TransactionError::Internal(e.to_string()))?
            .as_secs() as i32;
        let insert_note: Option<String> = note.map(|s| s.to_string());
        diesel::insert_into(transactions::table)
            .values((
                transactions::user_id.eq(user_id),
                transactions::category_id.eq(category_id),
                transactions::amount_cents.eq(amount_cents),
                transactions::note.eq(insert_note.clone()),
                transactions::created_at.eq(now),
            ))
            .execute(&mut *conn)
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("FOREIGN KEY constraint failed") {
                    TransactionError::InvalidReference
                } else {
                    TransactionError::Internal(msg)
                }
            })?;
        let row = transactions::table
            .order(transactions::id.desc())
            .first::<(i32, i32, i32, i32, Option<String>, i32)>(&mut *conn)
            .map_err(|e| TransactionError::Internal(e.to_string()))?;
        Ok(Transaction {
            id: row.0,
            user_id: row.1,
            category_id: row.2,
            amount_cents: row.3,
            note: row.4,
            created_at: row.5,
        })
    }

    fn update(
        &self,
        id: i32,
        user_id: i32,
        category_id: i32,
        amount_cents: i32,
        note: Option<&str>,
    ) -> TransactionResult<Transaction> {
        let mut conn = self
            .0
            .lock()
            .map_err(|e| TransactionError::Internal(e.to_string()))?;
        let update_note: Option<String> = note.map(|s| s.to_string());
        diesel::update(transactions::table.filter(transactions::id.eq(id)))
            .set((
                transactions::user_id.eq(user_id),
                transactions::category_id.eq(category_id),
                transactions::amount_cents.eq(amount_cents),
                transactions::note.eq(update_note),
            ))
            .execute(&mut *conn)
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("FOREIGN KEY constraint failed") {
                    TransactionError::InvalidReference
                } else {
                    TransactionError::Internal(msg)
                }
            })?;
        self.find_by_id(id)?
            .ok_or_else(|| TransactionError::Internal("transaction not found after update".into()))
    }

    fn delete(&self, id: i32) -> TransactionResult<()> {
        let mut conn = self
            .0
            .lock()
            .map_err(|e| TransactionError::Internal(e.to_string()))?;
        diesel::delete(transactions::table.filter(transactions::id.eq(id)))
            .execute(&mut *conn)
            .map_err(|e| TransactionError::Internal(e.to_string()))?;
        Ok(())
    }
}

