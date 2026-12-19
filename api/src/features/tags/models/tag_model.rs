use entity::tags;

use crate::features::auth;
use crate::features::tags::models;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TagModel {
    pub id: models::TagId,
    pub name: String,
    pub user_id: auth::models::UserId,
}

impl From<tags::Model> for TagModel {
    fn from(model: tags::Model) -> Self {
        Self {
            id: model.id.into(),
            name: model.name,
            user_id: model.user_id.into(),
        }
    }
}

impl From<tags::ModelEx> for TagModel {
    fn from(model: tags::ModelEx) -> Self {
        Self {
            id: model.id.into(),
            name: model.name,
            user_id: model.user_id.into(),
        }
    }
}
