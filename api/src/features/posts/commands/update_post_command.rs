use crate::features::categories;
use crate::features::posts::models;
use crate::features::tags;
use crate::shared;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct UpdatePostCommand {
    pub title: String,
    pub cond_slug: models::PostSlug,
    pub content: Option<String>,
    pub category_id: categories::models::CategoryId,
    pub tag_ids: Vec<tags::models::TagId>,
}

impl shared::commands::SlugSource for UpdatePostCommand {
    type Source = String;

    fn source(&self) -> Self::Source {
        self.title.clone()
    }
}
