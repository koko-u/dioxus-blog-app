use better_default::Default as BetterDefault;
use futures_util::future;

use crate::errors;
use crate::shared;

#[derive(Debug, Copy, Clone, Eq, PartialEq, BetterDefault)]
pub struct SlugCreator {
    #[default(100)]
    max_count: usize,
}

impl SlugCreator {
    pub fn new(max_count: usize) -> Self {
        Self { max_count }
    }

    pub async fn create<C, M, F>(
        &self,
        command: &C,
        tx: &mut shared::Tx<'_>,
        create: F,
    ) -> Result<M, errors::ServerError>
    where
        C: shared::commands::SlugSource,
        C::Source: AsRef<str>,
        F: for<'a> Fn(
            &'a mut shared::Tx<'_>,
            &'a str,
        ) -> future::BoxFuture<'a, Result<Option<M>, errors::ServerError>>,
    {
        let slug_source = command.source();
        let trial_limit = self.max_count;

        // try to create category
        let base_slug = rslug::slugify!(slug_source.as_ref());
        let mut slug = base_slug.clone();

        let mut i = 1;
        let created = loop {
            if i >= trial_limit {
                let error = shared::SlugError {
                    message: "Failed to create category slug".to_string(),
                    max_count: trial_limit,
                };
                return Err(error.into());
            }
            let created = create(tx, &slug).await?;
            if let Some(created) = created {
                break created;
            }

            slug = format!("{base_slug}-{i}");
            i += 1;
        };

        Ok(created)
    }
}
