#[derive(Debug, Clone, derive_more::Display, derive_more::Error)]
#[display("SlugError: {message}, max_count={max_count}")]
pub struct SlugError {
    pub message: String,
    pub max_count: usize,
}

impl SlugError {
    pub fn new(max_count: usize) -> Self {
        Self {
            message: "Failed to create category slug".to_string(),
            max_count,
        }
    }
}
