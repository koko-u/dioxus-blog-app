use crate::features::tags::models;

#[derive(Debug, Clone, Eq, PartialEq, sqlx::FromRow)]
pub struct TagRow {
    pub id: uuid::Uuid,
    pub name: String,
    pub user_id: uuid::Uuid,
}

impl From<TagRow> for models::TagModel {
    fn from(row: TagRow) -> Self {
        Self {
            id: row.id.into(),
            name: row.name,
            user_id: row.user_id.into(),
        }
    }
}
