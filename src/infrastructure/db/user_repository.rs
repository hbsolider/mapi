use crate::application::auth::{CreateUser, UserByUsername};
use crate::application::AuthResult;
use crate::domain::User;
use crate::schema::users;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct UserRepository(pub Arc<Mutex<SqliteConnection>>);

impl UserByUsername for UserRepository {
    fn find_by_username(&self, username: &str) -> AuthResult<Option<User>> {
        let mut conn = self.0.lock().map_err(|e| crate::application::AuthError::Internal(e.to_string()))?;
        let row = users::table
            .filter(users::username.eq(username))
            .first::<(i32, String, String, i32)>(&mut *conn)
            .optional()
            .map_err(|e| crate::application::AuthError::Internal(e.to_string()))?;
        Ok(row.map(|(id, username, password_hash, created_at)| User {
            id,
            username,
            password_hash,
            created_at,
        }))
    }
}

impl CreateUser for UserRepository {
    fn create(&self, username: &str, password_hash: &str) -> AuthResult<User> {
        let mut conn = self.0.lock().map_err(|e| crate::application::AuthError::Internal(e.to_string()))?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| crate::application::AuthError::Internal(e.to_string()))?
            .as_secs() as i32;
        diesel::insert_into(users::table)
            .values((
                users::username.eq(username),
                users::password_hash.eq(password_hash),
                users::created_at.eq(now),
            ))
            .execute(&mut *conn)
            .map_err(|e| crate::application::AuthError::Internal(e.to_string()))?;
        let row = users::table
            .filter(users::username.eq(username))
            .first::<(i32, String, String, i32)>(&mut *conn)
            .map_err(|e| crate::application::AuthError::Internal(e.to_string()))?;
        Ok(User {
            id: row.0,
            username: row.1,
            password_hash: row.2,
            created_at: row.3,
        })
    }
}