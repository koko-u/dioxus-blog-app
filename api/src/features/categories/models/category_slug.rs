use into_inner::IntoInner;

#[derive(
    Debug,
    Clone,
    Eq,
    PartialEq,
    Hash,
    Default,
    derive_more::Display,
    derive_more::From,
    derive_more::FromStr,
    into_inner::IntoInner,
    serde::Serialize,
    serde::Deserialize,
    utoipa::ToSchema,
)]
#[display("{}", _0)]
#[serde(transparent)]
#[schema(value_type = String)]
pub struct CategorySlug(String);

impl CategorySlug {
    pub fn new(slug: impl Into<String>) -> Self {
        Self(slug.into())
    }
}

impl AsRef<str> for CategorySlug {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
