use garde_report_macro::merge;

use crate::errors;
use crate::features::auth;
use crate::features::categories::commands;
use crate::features::categories::models;
use crate::features::categories::repository;

#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, garde::Validate, utoipa::ToSchema)]
pub struct UpdateCategoryRequest {
    #[garde(required, length(max = 255))]
    #[schema(required, max_length = 255)]
    pub name: Option<String>,
}

impl UpdateCategoryRequest {
    pub async fn validate_into(
        self,
        cond_user_id: auth::models::UserId,
        cond_slug: models::CategorySlug,
        db: &impl sea_orm::ConnectionTrait,
    ) -> Result<commands::UpdateCategoryCommand, errors::ApiError> {
        use garde::Validate as _;
        let garde_result = self.validate();

        // 同じユーザーで、既に存在している name に変更することは許されない
        let mut name_result: Result<(), garde::Report> = Ok(());
        if let Some(name) = &self.name {
            let categories = repository::categories(db, cond_user_id);
            let found = categories.select_by_name(name).await?;
            if found.iter().any(|row| row.slug == cond_slug.as_ref()) {
                let mut report = garde::Report::new();
                report.append(garde::Path::new("name"), garde::Error::new("name already exists"));
                name_result = Err(report);
            }
        }

        match (garde_result, name_result) {
            (Ok(_), Ok(_)) => Ok(commands::UpdateCategoryCommand {
                set_name: self.name.expect("name should be present"),
                cond_user_id,
                cond_slug,
            }),
            (report1, report2) => {
                let report = merge!(report1, report2);
                let error = errors::ClientError::from(report);
                Err(error.into())
            }
        }
    }
}
