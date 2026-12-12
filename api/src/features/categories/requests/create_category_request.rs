use crate::errors;
use crate::features::categories::commands;

#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, garde::Validate, utoipa::ToSchema)]
pub struct CreateCategoryRequest {
    #[garde(required, length(max = 255))]
    #[schema(required, max_length = 255)]
    pub name: Option<String>,
}

impl CreateCategoryRequest {
    pub fn validate_into(self) -> Result<commands::CreateCategoryCommand, errors::ClientError> {
        use garde::Validate as _;
        match self.validate() {
            Ok(_) => Ok(commands::CreateCategoryCommand {
                name: self.name.expect("name is required"),
            }),
            Err(error) => Err(error.into()),
        }
    }
}
