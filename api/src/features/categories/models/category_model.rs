use crate::features::categories::models;
use crate::features::categories::rows;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CategoryModel {
    pub id: models::CategoryId,
    pub name: String,
    pub slug: models::CategorySlug,
}

impl From<rows::CategoryRow> for CategoryModel {
    fn from(row: rows::CategoryRow) -> Self {
        Self {
            id: row.id.into(),
            name: row.name,
            slug: row.slug.into(),
        }
    }
}
