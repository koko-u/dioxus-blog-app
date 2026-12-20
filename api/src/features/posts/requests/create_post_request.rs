use garde_report_macro::merge;

use crate::errors;
use crate::features::auth;
use crate::features::posts::commands;
use crate::features::posts::requests::check;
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
    #[serde(default)]
    #[garde(inner(custom(validators::uuid_v7)))]
    pub tag_ids: Vec<String>,
}

impl CreatePostRequest {
    pub async fn validate_into(
        self,
        db: &impl sea_orm::ConnectionTrait,
        user_id: auth::models::UserId,
    ) -> Result<commands::CreatePostCommand, errors::ApiError> {
        use garde::Validate as _;
        let garde_result = self.validate();

        // category id existence
        let category_result = check::exists_category(db, user_id, &self.category_id).await?;

        // tag ids existence
        let tag_result = check::exists_tags(db, user_id, &self.tag_ids).await?;

        match (garde_result, category_result, tag_result) {
            (Ok(_), Ok(category_id), Ok(tag_ids)) => {
                let category_id = category_id.expect("category_id should be present");
                Ok(commands::CreatePostCommand {
                    title: self.title.expect("title should be present"),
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
