use crate::features::categories;

#[derive(Debug, Clone)]
pub struct AppRepository {
    pub categories: categories::repositories::CategoriesRepository,
}

impl AppRepository {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self {
            categories: categories::repositories::CategoriesRepository::from(pool.clone()),
        }
    }
}
