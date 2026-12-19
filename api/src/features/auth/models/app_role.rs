use axum_keycloak_auth::role;

#[derive(
    Debug,
    Clone,
    Eq,
    PartialEq,
    Hash,
    derive_more::Display,
    derive_more::IsVariant,
    serde::Serialize,
    utoipa::ToSchema,
)]
pub enum AppRole {
    #[display("admin")]
    #[serde(rename = "admin")]
    Admin,
    #[display("user")]
    #[serde(rename = "user")]
    User,
    #[display("unknown role: {}", _0)]
    #[serde(untagged)]
    Unknown(String),
}

impl<R: AsRef<str>> From<R> for AppRole {
    fn from(value: R) -> Self {
        match value.as_ref().to_ascii_lowercase().as_str() {
            "admin" => Self::Admin,
            "user" => Self::User,
            otherwise => Self::Unknown(otherwise.to_string()),
        }
    }
}

impl role::Role for AppRole {}
