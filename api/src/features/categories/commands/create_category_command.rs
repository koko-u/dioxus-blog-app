use crate::shared;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CreateCategoryCommand {
    pub name: String,
}

impl shared::commands::SlugSource for CreateCategoryCommand {
    type Source = String;

    fn source(&self) -> Self::Source {
        self.name.clone()
    }
}
