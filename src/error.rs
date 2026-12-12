use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

/// The error type returned by every fallible handler.
///
/// Add a variant per kind of failure, and map it to a status code in
/// `into_response`. Internal details are logged, never sent to the client.
#[derive(Debug)]
pub enum AppError {
    Database(sqlx::Error),
    /// A task spawned by a handler panicked.
    Task(tokio::task::JoinError),
    Template(askama::Error),
}

impl From<tokio::task::JoinError> for AppError {
    fn from(e: tokio::task::JoinError) -> Self {
        Self::Task(e)
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        Self::Database(e)
    }
}

impl From<askama::Error> for AppError {
    fn from(e: askama::Error) -> Self {
        Self::Template(e)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            Self::Database(e) => eprintln!("database error: {e}"),
            Self::Task(e) => eprintln!("task error: {e}"),
            Self::Template(e) => eprintln!("template error: {e}"),
        }
        (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response()
    }
}
