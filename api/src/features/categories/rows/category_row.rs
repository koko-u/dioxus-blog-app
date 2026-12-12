#[derive(Debug, Clone, Eq, PartialEq, sqlx::FromRow)]
pub struct CategoryRow {
    pub id: uuid::Uuid,
    pub name: String,
    pub slug: String,
    pub user_id: uuid::Uuid,
}
