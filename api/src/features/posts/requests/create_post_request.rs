use crate::shared::validators;
#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, garde::Validate, utoipa::ToSchema)]
pub struct CreatePostRequest {
    #[garde(required, length(max = 255))]
    #[schema(required, max_length = 255)]
    pub title: Option<String>,
    #[garde(length(max = 4000))]
    #[schema(max_length = 4000)]
    pub content: Option<String>,
    #[garde(required, custom(validators::uuid_v7_opt))]
    pub category_id: Option<String>,
    #[garde(inner(custom(validators::uuid_v7)))]
    pub tag_ids: Vec<String>,
}
