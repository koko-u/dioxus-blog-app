use garde_report_macro::merge;

use crate::errors;
use crate::features::auth;
use crate::features::posts::commands;
use crate::features::posts::models;
use crate::features::posts::repository;
use crate::features::posts::requests::check;
use crate::shared::validators;

#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, garde::Validate, utoipa::ToSchema)]
pub struct UpdatePostRequest {
    #[garde(required, length(max = 255))]
    #[schema(required, max_length = 255)]
    pub title: Option<String>,
    #[garde(length(max = 4000))]
    #[schema(max_length = 4000)]
    pub content: Option<String>,
    #[garde(required, custom(validators::uuid_v7_opt))]
    pub category_id: Option<String>,
    #[serde(default)]
    #[garde(inner(custom(validators::uuid_v7)))]
    pub tag_ids: Vec<String>,
}

impl UpdatePostRequest {
    pub async fn validate_into(
        self,
        db: &impl sea_orm::ConnectionTrait,
        slug: &models::PostSlug,
        user_id: auth::models::UserId,
    ) -> Result<commands::UpdatePostCommand, errors::ApiError> {
        use garde::Validate as _;
        let garde_result = self.validate();

        // find post by slug
        let found = repository::posts(db, user_id).select_by_slug(slug).await?;
        if found.is_none() {
            let error = errors::ClientError::not_found(format!("Post not found, slug={slug}"));
            return Err(error.into());
        }

        // category id existence
        let category_result = check::exists_category(db, user_id, &self.category_id).await?;

        // tag ids existence
        let tag_result = check::exists_tags(db, user_id, &self.tag_ids).await?;

        match (garde_result, category_result, tag_result) {
            (Ok(_), Ok(category_id), Ok(tag_ids)) => {
                let category_id = category_id.expect("category_id should be present");
                Ok(commands::UpdatePostCommand {
                    title: self.title.expect("title should be present"),
                    cond_slug: slug.clone(),
                    content: self.content,
                    category_id,
                    tag_ids,
                })
            }
            (report1, report2, report3) => {
                let report = merge!(report1, report2, report3);
                Err(errors::ClientError::from(report).into())
            }
        }
    }
}
