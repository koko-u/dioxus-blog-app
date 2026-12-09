use crate::features::auth::models;

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct CurrentUser {
    pub id: models::UserId,
    pub username: String,
    pub display_name: Option<String>,
    pub roles: Vec<models::AppRole>,
}
