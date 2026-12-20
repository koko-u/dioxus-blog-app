use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::posts::models;
use crate::features::posts::repository;
use crate::features::posts::responses;
use crate::shared;

#[utoipa::path(
    get,
    path = "/{slug}",
    params(
        ("slug" = models::PostSlug, Path, description = "Post Slug")
    ),
    description = "Get Post by slug",
    tag = "Posts",
    responses(
        (status = 200, description = "Category Data", body = responses::PostResponse),
        (status = 404, description = "the Post is not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal server error", body = shared::responses::ProblemDetails),
    )
)]
pub async fn get_post_by_slug(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::Path(slug): extract::Path<models::PostSlug>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
) -> Result<axum::Json<responses::PostResponse>, errors::ApiError> {
    use pipe_trait::Pipe as _;

    let post = repository::posts(&db, current_user.id)
        .select_by_slug(&slug)
        .await?;

    match post {
        Some(post) => {
            let response = post
                .pipe(models::PostModel::from)
                .pipe(responses::PostResponse::from);
            Ok(axum::Json(response))
        }
        None => {
            let error = errors::ClientError::not_found(format!("Post not found slug={slug}"));
            Err(error.into())
        }
    }
}
