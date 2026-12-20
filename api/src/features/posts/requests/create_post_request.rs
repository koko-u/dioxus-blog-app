use garde_report_macro::merge;

use crate::errors;
use crate::features::auth;
use crate::features::categories;
use crate::features::posts::commands;
use crate::features::tags;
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

impl CreatePostRequest {
    pub async fn validate_into(
        self,
        db: &impl sea_orm::ConnectionTrait,
        user_id: auth::models::UserId,
    ) -> Result<commands::CreatePostCommand, errors::ApiError> {
        use garde::Validate as _;
        let garde_result = self.validate();

        // category id existence
        let mut category_result: Result<(), garde::Report> = Ok(());
        if let Some(category_id) = &self.category_id {
            let category_id = category_id
                .parse::<categories::models::CategoryId>()
                .map_err(errors::ServerError::from)?;
            let categories = categories::repository::categories(db, user_id);
            let category = categories.select_by_id(category_id).await?;
            if category.is_none() {
                // there is no category data
                let mut report = garde::Report::new();
                report.append(
                    garde::Path::new("category_id"),
                    garde::Error::new("There is no category data"),
                );
                category_result = Err(report);
            }
        }

        // tag ids existence
        let mut tag_result: Result<(), garde::Report> = Ok(());
        for tag_id in self.tag_ids.iter().map(|id| id.parse::<tags::models::TagId>()) {
            let tag_id = tag_id.map_err(errors::ServerError::from)?;
            let tag = tags::repository::tags(db, user_id).select_by_id(tag_id).await?;
            if tag.is_none() {
                let mut report = garde::Report::new();
                report.append(
                    garde::Path::new("tag_ids"),
                    garde::Error::new("There is no tag data"),
                );
                tag_result = Err(report);
                break;
            }
        }

        match (garde_result, category_result, tag_result) {
            (Ok(_), Ok(_), Ok(_)) => {
                let category_id = self
                    .category_id
                    .expect("category_id should be present")
                    .parse::<categories::models::CategoryId>()
                    .expect("category_id should be uuidv7 format");
                let tag_ids = self
                    .tag_ids
                    .into_iter()
                    .map(|id| id.parse::<tags::models::TagId>())
                    .collect::<Result<Vec<_>, _>>()
                    .expect("tag_id should be uuidv7 format");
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
