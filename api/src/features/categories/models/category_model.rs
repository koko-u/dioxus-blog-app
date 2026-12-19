use entity::categories;

use crate::features::categories::models;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CategoryModel {
    pub id: models::CategoryId,
    pub name: String,
    pub slug: models::CategorySlug,
}

impl From<categories::Model> for CategoryModel {
    fn from(model: categories::Model) -> Self {
        Self {
            id: model.id.into(),
            name: model.name,
            slug: model.slug.into(),
        }
    }
}

impl From<categories::ModelEx> for CategoryModel {
    fn from(model: categories::ModelEx) -> Self {
        Self {
            id: model.id.into(),
            name: model.name,
            slug: model.slug.into(),
        }
    }
}
