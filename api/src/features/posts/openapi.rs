use crate::features::posts::handlers::*;
#[derive(utoipa::OpenApi)]
#[openapi(paths(get_posts, create_post))]
pub struct PostsApi;
