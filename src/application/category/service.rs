use super::dto::{CreateCategoryInput, UpdateCategoryInput};
use super::ports::CategoryRepo;
use crate::application::category::dto::CategoryResponse;

#[derive(Debug)]
pub enum CategoryError {
    NotFound,
    NameTaken,
    Internal(String),
}

pub type CategoryResult<T> = Result<T, CategoryError>;

pub struct CategoryService;

impl CategoryService {
    pub fn list<R: CategoryRepo>(repo: &R) -> CategoryResult<Vec<CategoryResponse>> {
        let list = repo.list_all()?;
        Ok(list.into_iter().map(CategoryResponse::from).collect())
    }

    pub fn get_by_id<R: CategoryRepo>(repo: &R, id: i32) -> CategoryResult<CategoryResponse> {
        let cat = repo.find_by_id(id)?.ok_or(CategoryError::NotFound)?;
        Ok(CategoryResponse::from(cat))
    }

    pub fn create<R: CategoryRepo>(repo: &R, input: CreateCategoryInput) -> CategoryResult<CategoryResponse> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(CategoryError::Internal("name cannot be empty".into()));
        }
        let category_type = input.category_type.trim();
        if category_type.is_empty() {
            return Err(CategoryError::Internal("category_type cannot be empty".into()));
        }
        let created = repo.create(name, category_type)?;
        Ok(CategoryResponse::from(created))
    }

    pub fn update<R: CategoryRepo>(
        repo: &R,
        id: i32,
        input: UpdateCategoryInput,
    ) -> CategoryResult<CategoryResponse> {
        let existing = repo.find_by_id(id)?.ok_or(CategoryError::NotFound)?;
        let name = input
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or(Some(existing.name.as_str()));
        let category_type = input
            .category_type
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or(Some(existing.category_type.as_str()));
        let name = name.unwrap_or(existing.name.as_str());
        let category_type = category_type.unwrap_or(existing.category_type.as_str());
        let updated = repo.update(id, Some(name), Some(category_type))?;
        Ok(CategoryResponse::from(updated))
    }

    pub fn delete<R: CategoryRepo>(repo: &R, id: i32) -> CategoryResult<()> {
        if repo.find_by_id(id)?.is_none() {
            return Err(CategoryError::NotFound);
        }
        repo.delete(id)
    }
}
