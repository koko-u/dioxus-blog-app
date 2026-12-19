#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, derive_more::Display, derive_more::Error)]
#[display("There are more then one elements in the iterator")]
pub struct MoreThanOneError;
