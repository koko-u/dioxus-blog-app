use axum::extract;
use entity::posts;

use crate::errors;
use crate::features::auth;
use crate::features::posts::commands;
use crate::features::posts::models;
use crate::features::posts::repository;
use crate::features::posts::requests;
use crate::features::posts::responses;
use crate::shared;

#[utoipa::path(
    post,
    path = "",
    request_body = requests::CreatePostRequest,
    description = "Create new Post",
    tag = "Posts",
    responses(
        (status = 201, description = "Created new Tag", body = responses::PostResponse),
        (status = 400, description = "Validation Error", body = shared::responses::ProblemDetails),
        (status = 500, description = "Internal Server Error", body = shared::responses::ProblemDetails)
    )
)]
pub async fn create_post(
    axum::Extension(current_user): axum::Extension<auth::models::CurrentUser>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    extract::State(slug_creator): extract::State<shared::services::SlugCreator>,
    extract::Json(request): extract::Json<requests::CreatePostRequest>,
) -> Result<shared::responses::Created<responses::PostResponse>, errors::ApiError> {
    use pipe_trait::Pipe as _;

    let command = request.validate_into(&db, current_user.id).await?;

    let created = db
        .transaction_async::<_, _, errors::ServerError>(async move |tx| {
            let slug_source = command.clone();
            let tag_ids = command.tag_ids.clone();

            // INSERT posts
            let created_post: posts::Model = slug_creator
                .create(&slug_source, tx, move |tx, slug| {
                    use futures_util::FutureExt as _;
                    let slug = models::PostSlug::new(slug);
                    let commands::CreatePostCommand {
                        title,
                        content,
                        category_id,
                        ..
                    } = command.clone();
                    let posts = repository::posts(tx, current_user.id);
                    async move { posts.insert(title, &slug, &content, category_id).await }.boxed()
                })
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
        })
        .await
        .map_err(errors::ServerError::from)?;

    match created {
        Some(created) => {
            let response = created
                .pipe(models::PostModel::from)
                .pipe(responses::PostResponse::from);
            let location = format!("/api/posts/{}", response.slug);
            Ok(shared::responses::created(location, response))
        }
        None => {
            let error = sea_orm::DbErr::Custom("The registered data could not be retrieved.".to_string());
            let error = errors::ServerError::from(error);
            Err(error.into())
        }
    }
}
