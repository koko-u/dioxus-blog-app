use crate::features::categories::models;

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct CategoryResponse {
    pub id: uuid::Uuid,
    pub name: String,
    pub slug: String,
}

impl From<models::CategoryModel> for CategoryResponse {
    fn from(value: models::CategoryModel) -> Self {
        Self {
            id: value.id.into_inner(),
            name: value.name,
            slug: value.slug.into_inner(),
        }
    }
}
