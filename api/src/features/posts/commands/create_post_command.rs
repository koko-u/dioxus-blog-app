use crate::features::categories;
use crate::features::tags;
use crate::shared;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CreatePostCommand {
    pub title: String,
    pub content: Option<String>,
    pub category_id: categories::models::CategoryId,
    pub tag_ids: Vec<tags::models::TagId>,
}

impl shared::commands::SlugSource for CreatePostCommand {
    type Source = String;

    fn source(&self) -> Self::Source {
        self.title.clone()
    }
}
