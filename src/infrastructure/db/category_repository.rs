use crate::application::category::{CategoryError, CategoryResult, CategoryRepo};
use crate::domain::Category;
use crate::schema::categories;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct CategoryRepository(pub Arc<Mutex<SqliteConnection>>);

impl CategoryRepo for CategoryRepository {
    fn find_by_id(&self, id: i32) -> CategoryResult<Option<Category>> {
        let mut conn = self
            .0
            .lock()
            .map_err(|e| CategoryError::Internal(e.to_string()))?;
        let row = categories::table
            .filter(categories::id.eq(id))
            .first::<(i32, String, String, i32)>(&mut *conn)
            .optional()
            .map_err(|e| CategoryError::Internal(e.to_string()))?;
        Ok(row.map(|(id, name, category_type, created_at)| Category {
            id,
            name,
            category_type,
            created_at,
        }))
    }

    fn list_all(&self) -> CategoryResult<Vec<Category>> {
        let mut conn = self
            .0
            .lock()
            .map_err(|e| CategoryError::Internal(e.to_string()))?;
        let rows = categories::table
            .order(categories::name.asc())
            .load::<(i32, String, String, i32)>(&mut *conn)
            .map_err(|e| CategoryError::Internal(e.to_string()))?;
        Ok(rows
            .into_iter()
            .map(|(id, name, category_type, created_at)| Category {
                id,
                name,
                category_type,
                created_at,
            })
            .collect())
    }

    fn create(&self, name: &str, category_type: &str) -> CategoryResult<Category> {
        let mut conn = self
            .0
            .lock()
            .map_err(|e| CategoryError::Internal(e.to_string()))?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| CategoryError::Internal(e.to_string()))?
            .as_secs() as i32;
        diesel::insert_into(categories::table)
            .values((
                categories::name.eq(name),
                categories::category_type.eq(category_type),
                categories::created_at.eq(now),
            ))
            .execute(&mut *conn)
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("UNIQUE constraint") || msg.contains("unique") {
                    CategoryError::NameTaken
                } else {
                    CategoryError::Internal(msg)
                }
            })?;
        let row = categories::table
            .filter(categories::name.eq(name))
            .first::<(i32, String, String, i32)>(&mut *conn)
            .map_err(|e| CategoryError::Internal(e.to_string()))?;
        Ok(Category {
            id: row.0,
            name: row.1,
            category_type: row.2,
            created_at: row.3,
        })
    }

    fn update(
        &self,
        id: i32,
        name: Option<&str>,
        category_type: Option<&str>,
    ) -> CategoryResult<Category> {
        let mut conn = self
            .0
            .lock()
            .map_err(|e| CategoryError::Internal(e.to_string()))?;
        match (name, category_type) {
            (Some(n), Some(ct)) => {
                diesel::update(categories::table.filter(categories::id.eq(id)))
                    .set((
                        categories::name.eq(n),
                        categories::category_type.eq(ct),
                    ))
                    .execute(&mut *conn)
                    .map_err(|e| {
                        let msg = e.to_string();
                        if msg.contains("UNIQUE constraint") || msg.contains("unique") {
                            CategoryError::NameTaken
                        } else {
                            CategoryError::Internal(msg)
                        }
                    })?;
            }
            (Some(n), None) => {
                diesel::update(categories::table.filter(categories::id.eq(id)))
                    .set(categories::name.eq(n))
                    .execute(&mut *conn)
                    .map_err(|e| {
                        let msg = e.to_string();
                        if msg.contains("UNIQUE constraint") || msg.contains("unique") {
                            CategoryError::NameTaken
                        } else {
                            CategoryError::Internal(msg)
                        }
                    })?;
            }
            (None, Some(ct)) => {
                diesel::update(categories::table.filter(categories::id.eq(id)))
                    .set(categories::category_type.eq(ct))
                    .execute(&mut *conn)
                    .map_err(|e| CategoryError::Internal(e.to_string()))?;
            }
            (None, None) => {}
        }
        self.find_by_id(id)?
            .ok_or_else(|| CategoryError::Internal("category not found after update".into()))
    }

    fn delete(&self, id: i32) -> CategoryResult<()> {
        let mut conn = self
            .0
            .lock()
            .map_err(|e| CategoryError::Internal(e.to_string()))?;
        diesel::delete(categories::table.filter(categories::id.eq(id)))
            .execute(&mut *conn)
            .map_err(|e| CategoryError::Internal(e.to_string()))?;
        Ok(())
    }
}
