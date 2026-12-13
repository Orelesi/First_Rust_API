use axum::{Json, http::StatusCode, response::IntoResponse};
use chrono::DateTime;
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use thiserror::Error;

#[derive(Serialize)]
pub struct HealthResponse{
    pub  status: String,
    pub  database:String
}

#[derive(Serialize,Deserialize)]
pub struct CreateOwner {
    pub name: String,
    pub email: String,
    pub phone: String
}

#[derive(Serialize, Deserialize)]
pub struct CreateDog {
    pub name: String,
    pub breed: String,
    pub age: i32,
}

#[derive(Serialize, Deserialize)]
pub struct Booking {
    pub dog_id: i64,
    pub scheduled_at: DateTime<chrono::Utc>,
    pub duration_minutes: i64,
}

#[derive(Serialize, FromRow, Debug)]
pub struct BookingResponse {
    id: i64,
    owner_id: i64,
    dog_id: i64,
    scheduled_at: DateTime<chrono::Utc>,
    duration_minutes: i32,
    status: String,
    created_at: DateTime<chrono::Utc>
}

pub enum BookingStatus {
    Scheduled,
    Cancelled,
}

#[derive(Debug, Serialize, Error)]
#[error("Error message")]
pub struct ErrorResponse {
    pub message: String
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Database Error")]
    Database(#[from] sqlx::Error),

    #[error("Booking not found")]
    BookingNotFound
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        match self {
            AppError::Database(err) => {
                eprintln!("{:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorResponse{
                        message: "An internal server error occurred".to_string()
                    }
                    )
                    ).into_response()
            }

            AppError::BookingNotFound => {
                (
                    StatusCode::NOT_FOUND,
                    Json(ErrorResponse{
                        message: "Booking not found".to_string()
                    })
                    ).into_response()
            }
        }
    }
}