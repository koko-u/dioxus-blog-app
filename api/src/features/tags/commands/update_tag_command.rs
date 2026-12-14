use crate::features::auth;
use crate::features::tags::models;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct UpdateTagCommand {
    pub id: models::TagId,
    pub name: String,
    pub user_id: auth::models::UserId,
}
