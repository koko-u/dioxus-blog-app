use crate::features::auth;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CreateTagCommand {
    pub name: String,
    pub user_id: auth::models::UserId,
}
