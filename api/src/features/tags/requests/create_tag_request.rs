use garde_report_macro::merge;

use crate::errors;
use crate::features::auth;
use crate::features::tags::commands;
use crate::features::tags::repository;

#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, garde::Validate, utoipa::ToSchema)]
pub struct CreateTagRequest {
    #[garde(required, length(max = 255))]
    #[schema(required, max_length = 255)]
    pub name: Option<String>,
}

impl CreateTagRequest {
    pub async fn validate_into(
        self,
        user_id: auth::models::UserId,
        db: &impl sea_orm::ConnectionTrait,
    ) -> Result<commands::CreateTagCommand, errors::ApiError> {
        use garde::Validate as _;
        let garde_result = self.validate();

        // name should not be already exists
        let mut name_result: Result<(), garde::Report> = Ok(());
        if let Some(name) = &self.name {
            let tags = repository::tags(db, user_id).select_by_name(name).await?;
            if !tags.is_empty() {
                let mut report = garde::Report::new();
                report.append(
                    garde::Path::new("name"),
                    garde::Error::new("name is already taken"),
                );
                name_result = Err(report);
            }
        }

        match (garde_result, name_result) {
            (Ok(_), Ok(_)) => Ok(commands::CreateTagCommand {
                name: self.name.expect("name should be present"),
                user_id,
            }),
            (report1, report2) => {
                use pipe_trait::Pipe as _;

                let report = merge!(report1, report2);
                report
                    .pipe(errors::ClientError::from)
                    .pipe(errors::ApiError::from)
                    .pipe(Err)
            }
        }
    }
}
