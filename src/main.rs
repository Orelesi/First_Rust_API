use std::env;

use axum::{Json, Router, extract::{Path, State}, http::StatusCode, response::{IntoResponse, Response}, routing::{get, patch, post}, serve};
use sqlx::{PgPool, postgres::PgPoolOptions, query, query_as};
use tokio::net::TcpListener;

use crate::models::{AppError, Booking, BookingResponse, CreateDog, CreateOwner, ErrorResponse, HealthResponse};
pub mod models;

#[tokio::main]
 async fn main() {
    println!("Hello, world!");
 
    dotenvy::dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL environment variable must be set");

    let pool = PgPoolOptions::new()
        .max_connections(8)
        .connect(&database_url)
        .await;

    let pool = match pool {
        Ok(valid) => {
        println!("🚀 Connected to the database successfully!");
        valid
    }
    Err(err) => {
        eprintln!("❌ Failed to connect to the database!");
        eprintln!("The specific error was: {}",err);

        std::process::exit(3)
    }
    };

    println!("Successfully connected to PostgreSQL pool!: {:?}", pool);

    let app = Router::new()
        .route("/", get(|| async {"Hello, World"}))
        .route("/health", get(health_check))
        .route("/create_owners", post(create_owner))
        .route("/owners/{owner_id}/dogs", post(create_dogs))
        .route("/owners/{booking_id}/bookings", post(create_booking))
        .route("/up_coming", get(up_coming_booking))
        .route("/bookings/{booking_id}/cancel", patch(cancel_booking))
        .with_state(pool);

    let listener = TcpListener::bind("0.0.0.0:4000").await.unwrap();
    println!("task running on http://localhost:4000");

    serve(listener, app).await.unwrap();
}

#[axum::debug_handler]
async fn health_check(State(pool): State<PgPool>) -> (StatusCode, Json<HealthResponse>) {
    let qur = sqlx::query(
        "SELECT 1"
    ).execute(&pool).await;

    let query = match qur {
        Ok(_) => {
            (StatusCode::OK,
            Json(
                HealthResponse{
                    status: "healthy".to_string(),
                    database: "connected".to_string()
                }
            )
            )
        }
        Err(_) => {
            ( StatusCode::INTERNAL_SERVER_ERROR,
            Json(
                HealthResponse { status: "unhealthy".to_string(), database: "disconnected".to_string() }
            )
            )
        }
    };
    query
}

#[axum::debug_handler]
pub async fn create_owner (State(pool): State<PgPool>, Json(owner): Json<CreateOwner>) -> Response {
    let query = sqlx::query(
        "INSERT INTO owners (name, email, phone)
        VALUES ($1, $2, $3)"
    ).bind(&owner.name)
    .bind(&owner.email)
    .bind(&owner.phone)
    .execute(&pool)
    .await;

    match query {
        Ok(_) => {
            println!("Owner created successfully");
            (StatusCode::CREATED,
            Json(owner)).into_response()
            }
        Err(err) => {
            eprintln!("Database operation failed: {:?}", err);
            (StatusCode::INTERNAL_SERVER_ERROR,
             Json(ErrorResponse {
                 message:"Failed to create owner".to_string()
             })).into_response()
        }
    }
}

#[axum::debug_handler]
async fn create_dogs(State(pool): State<PgPool>, Path(owner_id): Path<i64>, Json(owner_dog): Json<CreateDog>) -> Response {
    let query = sqlx::query(
        "INSERT INTO dogs(owner_id, name, breed, age)
        VALUES ($1, $2, $3, $4)"
    ).bind(&owner_id)
    .bind(&owner_dog.name)
    .bind(&owner_dog.breed)
    .bind(&owner_dog.age)
    .execute(&pool)
    .await;

    match query {
        Ok(_) => {
            (StatusCode::CREATED, Json(owner_dog)).into_response()
        }
        Err(err) => {
            eprintln!("Database operation failed: {:?}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
             Json(ErrorResponse {
                 message: "Failed to create dog".to_string()
             })).into_response()
        }
    }
}

#[axum::debug_handler]
async fn create_booking(State(pool): State<PgPool>, Path(owner_id): Path<i64>, Json(owner_booking): Json<Booking>) -> Response {
    let query = sqlx::query(
        "INSERT INTO bookings(owner_id, dog_id, scheduled_at, duration_minutes)
        VALUES ($1, $2, $3, $4)"
    ).bind(&owner_id)
    .bind(&owner_booking.dog_id)
    .bind(&owner_booking.scheduled_at)
    .bind(&owner_booking.duration_minutes)
    .execute(&pool)
    .await;

    match query {
        Ok(_) => {
           (StatusCode::CREATED, Json(owner_booking)).into_response()
        }
        Err(err) => {
            eprintln!("Booking_creation failed: {:?}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(
                    ErrorResponse {
                        message: "Failed to create booking".to_string()
                    }
                )
                ).into_response()
        }
    }
}

#[axum::debug_handler]
async fn up_coming_booking(State(pool): State<PgPool>) -> Response {
    let query:  Result<Vec<BookingResponse>, sqlx::Error> = query_as(
        "SELECT *
        FROM bookings
        WHERE status = 'scheduled'
        AND scheduled_at > NOW()
        ORDER BY scheduled_at ASC"
    ).fetch_all(&pool)
    .await;

    match query {
        Ok(booking) => {
            println!("{:?}", booking);
            (StatusCode::OK, Json(booking)).into_response()
        }
        Err(err) => {
            eprintln!("{:?}", err);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse{
                    message: "Failed to retrieve bookings".to_string()
                })
                ).into_response()
        }
    }
}

#[axum::debug_handler]
async fn cancel_booking(State(pool): State<PgPool>, Path(booking_id): Path<i64>) -> Result<StatusCode, AppError> {
    let result = query(
        "UPDATE bookings
        SET status = 'cancelled'
        WHERE id = $1 AND status = 'scheduled'"
    ).bind(&booking_id)
    .execute(&pool)
    .await?;
    
    if result.rows_affected() == 0 {
        println!("It is already cancel");
        Err(AppError::BookingNotFound)
    } else {
        Ok(StatusCode::OK)
    }
}