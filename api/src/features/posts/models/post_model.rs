use entity::posts;

use crate::errors;
use crate::features::auth;
use crate::features::categories;
use crate::features::posts::models;
use crate::features::tags;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct PostModel {
    pub id: models::PostId,
    pub slug: String,
    pub title: String,
    pub content: Option<String>,
    pub user_id: auth::models::UserId,
    pub display_name: Option<String>,
    pub category: categories::models::CategoryModel,
    pub tags: Vec<tags::models::TagModel>,
}

impl From<posts::ModelEx> for PostModel {
    fn from(model: posts::ModelEx) -> Self {
        let display_name = model.users.into_option().and_then(|user| user.display_name);
        let category = model
            .categories
            .into_option()
            .expect("Expect to fetch posts with categories");
        let tags = model
            .tags
            .into_iter()
            .map(|model| tags::models::TagModel::from(model))
            .collect();

        Self {
            id: model.id.into(),
            slug: model.slug.into(),
            title: model.title,
            content: model.content,
            user_id: model.user_id.into(),
            display_name,
            category: category.into(),
            tags,
        }
    }
}
