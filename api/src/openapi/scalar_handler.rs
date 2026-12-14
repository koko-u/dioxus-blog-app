#[cfg(feature = "api-doc")]
pub async fn scalar() -> axum::response::Html<String> {
    use serde_json::json;
    use utoipa::OpenApi as _;

    use crate::openapi;

    let config = json!({
        "content": openapi::ApiDoc::openapi(),
        "orderRequiredPropertiesFirst": false,
        "orderSchemaPropertiesBy": "preserve",
        "theme": "deepSpace",
        "defaultHttpClient": "angular/httpclient"
    });

    axum::response::Html(scalar_api_reference::scalar_html_default(&config))
}
