use axum::extract;

use crate::errors;
use crate::features::auth;
use crate::features::posts::commands;
use crate::features::posts::models;
use crate::features::posts::repository;
use crate::features::posts::requests;
use crate::features::posts::responses;
use crate::shared;

#[utoipa::path(
    put,
    path = "/{slug}",
    params(
        ("slug" = models::PostSlug, Path, description = "Post slug")
    ),
    description = "Update Post by it's slug",
    request_body = requests::UpdatePostRequest,
    tag = "Posts",
    responses(
        (status = 200, description = "the Updated Post", body = responses::PostResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 404, description = "the Post is not found", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn update_post(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::Path(cond_slug): extract::Path<models::PostSlug>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::State(slug_creator): extract::State<shared::services::SlugCreator>,
    extract::Json(request): extract::Json<requests::UpdatePostRequest>,
) -> Result<axum::Json<responses::PostResponse>, errors::ApiError> {
    use pipe_trait::Pipe as _;

    let command = request.validate_into(&db, &cond_slug, current_user.id).await?;

    let updated = db
        .transaction_async::<_, _, errors::ServerError>(async move |tx| {
            let slug_source = command.clone();
            let tag_ids = command.tag_ids.clone();

            // UPDATE posts
            let created_post = slug_creator
                .create(&slug_source, tx, move |tx, slug| {
                    use futures_util::FutureExt as _;
                    let slug = models::PostSlug::new(slug);
                    let commands::UpdatePostCommand {
                        title,
                        cond_slug,
                        content,
                        category_id,
                        ..
                    } = command.clone();
                    let posts = repository::posts(tx, current_user.id);

                    async move {
                        posts
                            .update(&cond_slug, title, &slug, &content, category_id)
                            .await
                    }
                    .boxed()
                })
                .await?;

            if let Some(created_post) = created_post {
                // DELETE post_tags
                repository::posts(tx, current_user.id)
                    .dissociate(created_post.id.into())
                    .await?;

                // INSERT post_tags
                repository::posts(tx, current_user.id)
                    .associate_tags(created_post.id.into(), &tag_ids)
                    .await?;

                // SELECT posts
                let post = repository::posts(tx, current_user.id)
                    .select_by_id(created_post.id.into())
                    .await?;

                Ok(post)
            } else {
                Ok(None)
            }
        })
        .await
        .map_err(errors::ServerError::from)?;

    match updated {
        Some(updated) => updated
            .pipe(models::PostModel::from)
            .pipe(responses::PostResponse::from)
            .pipe(axum::Json)
            .pipe(Ok),
        None => {
            let error = sea_orm::DbErr::Custom("The registered data could not be retrieved.".to_string());
            let error = errors::ServerError::from(error);
            Err(error.into())
        }
    }
}
