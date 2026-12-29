use axum::{Json, http::StatusCode, response::IntoResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use thiserror::Error;

#[derive(Serialize)]
pub struct HealthResponse{
    pub  status: String,
    pub  database:String
}

#[derive(Serialize, Deserialize)]
pub struct CreateOwner {
    pub name: String,
    pub email: String,
    pub phone: String,
    pub password_hash: String
}

#[derive(FromRow, Deserialize)]
pub struct LoginOwner {
    pub id: i64,
    pub email: String,
    pub password_hash: String
}

#[derive(Deserialize)]
pub struct Login {
    pub email: String,
    pub password: String
}

#[derive(Serialize)]
pub struct OwnerResponse {
    pub name: String,
    pub email: String,
    pub phone: String,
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

pub struct BookingInterval {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>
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
    BookingNotFound,
    
    #[error("BadError")]
    BadRequest,

    #[error("Unauthorized")]
    Unauthorized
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
                        message: "Play".to_string()
                    })
                    ).into_response()
            }

            AppError::BadRequest => {
                (StatusCode::BAD_REQUEST,
                    Json(ErrorResponse{
                        message: "Password must be at least 8 char".to_string()
                    })).into_response()
            }

            AppError::Unauthorized => {
                (StatusCode::UNAUTHORIZED,
                    Json(ErrorResponse{
                        message: "You are not authorized".to_string()
                    })).into_response()
            }
        }
    }
}

pub struct AuthUser {
    pub user_id: i64,
    pub role: String
}

impl AuthUser {
    pub fn required_admin(&self) -> StatusCode{
        if self.role != "admin" {
            return StatusCode::FORBIDDEN;
        } else {
            return StatusCode::OK;
        }
    }
}

#[derive(Debug, FromRow)]
pub struct Walker {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub phone: String
}

#[derive(Debug, FromRow)]
pub struct WalkerAvailability {
    pub id: i64,
    pub walker_id: i64,
    pub available_from: DateTime<Utc>,
    pub available_until: DateTime<Utc>,
}