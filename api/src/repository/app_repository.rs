use crate::features::categories;
use crate::features::tags;

#[derive(Debug, Clone)]
pub struct AppRepository {
    pub categories: categories::repositories::CategoriesRepository,
    pub tags: tags::repositories::TagsRepository,
}

impl AppRepository {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self {
            categories: categories::repositories::CategoriesRepository::from(pool.clone()),
            tags: tags::repositories::TagsRepository::from(pool.clone()),
        }
    }
}
