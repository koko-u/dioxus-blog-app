use std::sync;

use axum::extract;
use axum::middleware;
use axum::response;
use axum_keycloak_auth::role;
use axum_keycloak_auth::token;

use crate::config;
use crate::errors;
use crate::features::auth;

pub async fn resolve_current_user(
    extract::State(config): extract::State<sync::Arc<config::AppConfig>>,
    extract::State(db): extract::State<sea_orm::DatabaseConnection>,
    axum::Extension(token): axum::Extension<token::KeycloakToken<auth::models::AppRole>>,
    mut request: extract::Request,
    next: middleware::Next,
) -> Result<response::Response, errors::ApiError> {
    let Some(user_row) =
        auth::repositories::select_user_by_subject(&db, config.id_provider().issuer(), token.subject).await?
    else {
        // cannot find user by JWT token subject
        return Err(errors::ClientError::Forbidden.into());
    };

    let mut roles = vec![];
    for role in token.roles {
        let role = match role {
            role::KeycloakRole::Realm { role } => role,
            role::KeycloakRole::Client { role, .. } => role,
        };
        roles.push(role);
    }

    let current_user = auth::models::CurrentUser {
        id: user_row.id.into(),
        username: token.extra.profile.preferred_username,
        display_name: token.extra.profile.full_name,
        roles,
    };

    request.extensions_mut().insert(current_user);

    let response = next.run(request).await;

    Ok(response)
}
