pub mod henrik;
pub mod riot;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Rate limited")]
    RateLimited,
    #[error("Player not found: {0}")]
    NotFound(String),
    #[error("API unavailable")]
    Unavailable,
}
