use crate::features::posts::models;
use crate::features::tags;

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct PostResponse {
    pub id: uuid::Uuid,
    pub title: String,
    pub slug: String,
    pub content: Option<String>,
    pub user: PostUserResponse,
    pub category: PostCategoryResponse,
    pub tags: Vec<PostTagResponse>,
}

impl From<models::PostModel> for PostResponse {
    fn from(model: models::PostModel) -> Self {
        Self {
            id: model.id.into_inner(),
            title: model.title,
            slug: model.slug,
            content: model.content,
            user: PostUserResponse {
                id: model.user_id.into_inner(),
                display_name: model.display_name.unwrap_or("Guest User".to_string()),
            },
            category: PostCategoryResponse {
                id: model.category.id.into_inner(),
                name: model.category.name,
                slug: model.category.slug.into_inner(),
            },
            tags: model.tags.into_iter().map(PostTagResponse::from).collect(),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct PostUserResponse {
    pub id: uuid::Uuid,
    pub display_name: String,
}

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct PostCategoryResponse {
    pub id: uuid::Uuid,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, utoipa::ToSchema)]
pub struct PostTagResponse {
    pub id: uuid::Uuid,
    pub name: String,
}

impl From<tags::models::TagModel> for PostTagResponse {
    fn from(model: tags::models::TagModel) -> Self {
        Self {
            id: model.id.into_inner(),
            name: model.name,
        }
    }
}
