use crate::features::categories::handlers::*;

#[derive(utoipa::OpenApi)]
#[openapi(paths(
    get_categories,
    get_category_by_slug,
    create_category,
    update_category,
    delete_category
))]
pub struct CategoriesApi;
