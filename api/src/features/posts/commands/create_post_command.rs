#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CreatePostCommand {
    pub title: String,
    pub content: Option<String>,
    pub category_id: Option<uuid::Uuid>,
    pub tag_ids: Vec<uuid::Uuid>,
}
