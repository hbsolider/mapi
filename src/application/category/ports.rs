use super::CategoryResult;
use crate::domain::Category;

/// Port: category persistence. Implemented by CategoryRepository.
pub trait CategoryRepo {
    fn find_by_id(&self, id: i32) -> CategoryResult<Option<Category>>;
    fn list_all(&self) -> CategoryResult<Vec<Category>>;
    fn create(&self, name: &str, category_type: &str) -> CategoryResult<Category>;
    fn update(&self, id: i32, name: Option<&str>, category_type: Option<&str>) -> CategoryResult<Category>;
    fn delete(&self, id: i32) -> CategoryResult<()>;
}
