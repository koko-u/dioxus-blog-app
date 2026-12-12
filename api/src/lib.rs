pub mod config;
pub mod middlewares;
pub mod openapi;
pub mod state;

mod errors;
mod features;
mod routes;
mod shared;
mod repository;

pub use features::auth::models::AppRole;
pub use routes::protected_routes;
pub use routes::public_routes;
