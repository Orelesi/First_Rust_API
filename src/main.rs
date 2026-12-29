use std::env;

use axum::{Json, Router, extract::{Path, State}, http::StatusCode, response::{IntoResponse, Response}, routing::{get, patch, post}, serve};
use sqlx::{PgPool, postgres::PgPoolOptions, query, query_as};
use tokio::net::TcpListener;
use tower_sessions::{Session, SessionManagerLayer};
use tower_sessions_sqlx_store::PostgresStore;

use crate::{auth::{hashed_password, verify_password}, models::{AppError, Booking, BookingResponse, CreateDog, CreateOwner, ErrorResponse, HealthResponse, Login, LoginOwner, OwnerResponse, Walker, WalkerAvailability}};
pub mod models;
pub mod auth;
pub mod constraint_solving_algorithm;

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

    let session_store = PostgresStore::new(pool.clone());
    
    if let Err(err) = session_store.migrate().await {
        eprintln!("Failed to migrate session store: {:?}", err);
        std::process::exit(1)
    }
    
    println!("Successfully connected to PostgreSQL pool!: {:?}", pool);

    let app = Router::new()
        .route("/", get(|| async {"Hello, World"}))
        .route("/health", get(health_check))
        .route("/create_owners", post(create_owner))
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/owners/{owner_id}/dogs", post(create_dogs))
        .route("/owners/{booking_id}/bookings", post(create_booking))
        .route("/up_coming", get(up_coming_booking))
        .route("/bookings/{owner_id}/cancel", patch(cancel_booking))
        .layer(SessionManagerLayer::new(session_store).with_secure(false))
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
    if owner.password_hash.len() < 8 {
        return (StatusCode::BAD_REQUEST,
            Json(ErrorResponse{
                message: "Password must be at least 8 characters".to_string()
            })).into_response();
    }
    
    let password_hash = match hashed_password(owner.password_hash.as_str()) {
        Ok(hash)=> {
            hash
        }
        Err(err) => {
            eprintln!("Password hashing failed: {:?}",err);
                return  (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    message: "Failed to process password".to_string()
                })
                ).into_response()
        }
    };
    
    let query = sqlx::query(
        "INSERT INTO owners (name, email, phone, password_hash)
        VALUES ($1, $2, $3, $4)"
    ).bind(&owner.name)
    .bind(&owner.email)
    .bind(&owner.phone)
    .bind(&password_hash)
    .execute(&pool)
    .await;

    let responds = OwnerResponse {
        name: owner.name,
        email: owner.email,
        phone: owner.phone
    };

    match query {
        Ok(_) => {
            println!("Owner created successfully");
            (StatusCode::CREATED,
            Json(responds)).into_response()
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
async fn login(State(pool): State<PgPool>, session: Session ,Json(credentials): Json<Login>) -> Response {
    let query = query_as::<_, LoginOwner>(
        "SELECT id, email, password_hash
        FROM owners
        WHERE email = $1"
    ).bind(&credentials.email)
    .fetch_optional(&pool)
    .await;

    match query {
        Ok(Some(owner)) => {
            let verification = verify_password(credentials.password.as_str(), owner.password_hash.as_str());

            match verification {
                Ok(true) => {
                    match session.insert("user_id", owner.id).await {
                        Ok(_) => {
                            (StatusCode::OK,
                                Json(ErrorResponse{
                                    message: "Login Successful".to_string()
                                })).into_response()
                        }
                        Err(err) => {
                            eprintln!("Failed to create session: {:?}", err);
                            StatusCode::INTERNAL_SERVER_ERROR.into_response()
                        }
                    }
                    
                }
                Ok(false) => {
                    StatusCode::UNAUTHORIZED.into_response()
                }
                Err(_) => {
                    StatusCode::INTERNAL_SERVER_ERROR.into_response()
                }
            }
        }
        Ok(None) => {
            (StatusCode::UNAUTHORIZED,
                Json(
                    ErrorResponse{
                        message: "Invalid email or password".to_string()
                    }
                )).into_response()
        }
        Err(err) => {
            eprintln!("{:?}", err);
            (StatusCode::INTERNAL_SERVER_ERROR,
                Json(
                    ErrorResponse {
                        message: "".to_string()
                    }
                )).into_response()
        }
    }
}

#[axum::debug_handler]
async  fn logout(session: Session) -> Response {
    match session.flush().await {
        Ok(()) => {
            (
                StatusCode::OK,
                Json(ErrorResponse {
                    message: "Logout successful".to_string(),
                }),
            ).into_response()
        }
        Err(err) => {
            eprintln!("Failed to destroy session: {:?}", err);
    
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[axum::debug_handler]
async fn create_dogs(State(pool): State<PgPool>, session: Session, Path(owner_id): Path<i64>, Json(owner_dog): Json<CreateDog>) -> Response {
    let authenticated_owner_id = match session.get::<i64>("user_id").await {
        Ok(Some(user_id)) => user_id,
    
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    message: "You must login first".to_string(),
                }),
            ).into_response();
        }
    
        Err(err) => {
            eprintln!("Failed to retrieve session: {:?}", err);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    if authenticated_owner_id != owner_id {
        return (
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                message: "You cannot add a dog to another owner's account".to_string(),
            }),
        ).into_response();
    }
    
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
async fn create_booking(State(pool): State<PgPool>, Path(owner_id): Path<i64>, session: Session, Json(owner_booking): Json<Booking>) -> Response {
    let authenticated_owner_id = match session.get::<i64>("user_id").await {
        Ok(Some(user_id)) => user_id,
    
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    message: "You must log in first".to_string(),
                }),
            ).into_response();
        }
    
        Err(err) => {
            eprintln!("Failed to retrieve session: {:?}", err);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    if authenticated_owner_id != owner_id {
        return (
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                message: "You cannot create a booking to this account".to_string(),
            }),
        ).into_response();
    }

    let dog_belongs_to_owner: bool = match sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1
            FROM dogs
            WHERE id = $1 AND owner_id = $2
        )"
    )
    .bind(owner_booking.dog_id)
    .bind(owner_id)
    .fetch_one(&pool)
    .await
    
    {
        Ok(exists) => exists,
        Err(err) => {
            eprintln!("Failed to verify dog ownership: {:?}", err);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    if !dog_belongs_to_owner{
        return (StatusCode::FORBIDDEN,
            Json(ErrorResponse{
                message: "The dog don not belong to the owner".to_string()
            })).into_response();
    }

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
async fn up_coming_booking(State(pool): State<PgPool>, session: Session) -> Response {
    let authenticated_owner_id = match session.get::<i64>("user_id").await {
        Ok(Some(user_id)) => user_id,
    
        Ok(None) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    message: "You must log in first".to_string(),
                }),
            ).into_response();
        }
    
        Err(err) => {
            eprintln!("Failed to retrieve session: {:?}", err);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    
    let query:  Result<Vec<BookingResponse>, sqlx::Error> = query_as(
        "SELECT *
        FROM bookings
        WHERE status = 'scheduled'
        AND scheduled_at > NOW()
        AND owner_id = $1
        ORDER BY scheduled_at ASC"
    ).bind(authenticated_owner_id)
    .fetch_all(&pool)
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
async fn cancel_booking(State(pool): State<PgPool>, Path(booking_id): Path<i64>, session: Session) -> Result<StatusCode, AppError> {
    let authenticated_owner_id = match session.get::<i64>("user_id").await {
        Ok(Some(user_id)) => user_id,
    
        Ok(None) => {
            return Err(AppError::Unauthorized);
        }
    
        Err(err) => {
            eprintln!("Failed to retrieve session: {:?}", err);
            return Err(AppError::Database(
                sqlx::Error::Protocol("Failed to retrieve session".to_string())
            ));
        }
    };
    
    let result = query(
        "UPDATE bookings
        SET status = 'cancelled'
        WHERE id = $1
       AND owner_id = $2
       AND status = 'scheduled'"
    ).bind(&booking_id)
    .bind(authenticated_owner_id)
    .execute(&pool)
    .await?;
    
    if result.rows_affected() == 0 {
        println!("It is already cancel");
        Err(AppError::BookingNotFound)
    } else {
        Ok(StatusCode::OK)
    }
}

pub async fn get_walkers(pool: &PgPool) -> Result<Vec<Walker>, sqlx::Error> {
    let walkers = query_as::<_, Walker>(
        "SELECT id, name, email, phone FROM walkers ORDER BY id ASC"
    ).fetch_all(pool).await?;

    Ok(walkers)
}

pub async fn walker_availability(pool: &PgPool, walker_id: i64) -> Result<Vec<WalkerAvailability>, sqlx::Error> {
    let walker = query_as::<_, WalkerAvailability>(
        "SELECT id, walker_id, available_from, available_until
                 FROM walker_availability
                 WHERE walker_id = $1
                 ORDER BY available_from ASC"
    ).bind(walker_id)
    .fetch_all(pool)
    .await?;

    Ok(walker)
}