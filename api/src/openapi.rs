mod api_doc;
pub use api_doc::ApiDoc;

#[cfg(feature = "api-doc")]
mod scalar_handler;
#[cfg(feature = "api-doc")]
pub use scalar_handler::scalar;
