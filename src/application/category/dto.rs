use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateCategoryInput {
    pub name: String,
    #[serde(default = "default_category_type")]
    pub category_type: String,
}

fn default_category_type() -> String {
    "expense".to_string()
}

#[derive(Debug, Deserialize)]
pub struct UpdateCategoryInput {
    pub name: Option<String>,
    pub category_type: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CategoryResponse {
    pub id: i32,
    pub name: String,
    pub category_type: String,
    pub created_at: i32,
}

impl From<crate::domain::Category> for CategoryResponse {
    fn from(c: crate::domain::Category) -> Self {
        Self {
            id: c.id,
            name: c.name,
            category_type: c.category_type,
            created_at: c.created_at,
        }
    }
}
