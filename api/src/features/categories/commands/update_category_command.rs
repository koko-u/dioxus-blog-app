use crate::features::auth;
use crate::features::categories::models;
use crate::shared;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct UpdateCategoryCommand {
    pub set_name: String,
    pub cond_user_id: auth::models::UserId,
    pub cond_slug: models::CategorySlug,
}

impl shared::commands::SlugSource for UpdateCategoryCommand {
    type Source = String;

    fn source(&self) -> Self::Source {
        self.set_name.clone()
    }
}
