use crate::features::auth::models;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserRow {
    pub id: models::UserId,
    pub auth_issuer: String,
    pub auth_subject: String,
    pub display_name: Option<String>,
    pub is_active: bool,
}
