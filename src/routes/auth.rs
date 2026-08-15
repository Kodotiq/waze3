use axum::{
    extract::State,
    http::StatusCode,
    routing::post,
    Json,
    Router,
};

use crate::{
    auth::password::{
        hash_password,
        verify_password,
    },
    models::user::{
        LoginRequest,
        LoginResponse,
        RegisterRequest,
        User,
    },
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}

async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<User>), (StatusCode, String)> {
    if payload.username.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "username is required".to_string(),
        ));
    }

    if payload.password.len() < 8 {
        return Err((
            StatusCode::BAD_REQUEST,
            "password must contain at least 8 characters".to_string(),
        ));
    }

    let password_hash = hash_password(&payload.password)
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                e,
            )
        })?;

    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO app_user (
            license_id,
            username,
            password_hash,
            full_name,
            phone
        )
        VALUES ($1, $2, $3, $4, $5)

        RETURNING
            id,
            license_id,
            username,
            full_name,
            phone
        "#,
    )
    .bind(payload.license_id)
    .bind(payload.username)
    .bind(password_hash)
    .bind(payload.full_name)
    .bind(payload.phone)
    .fetch_one(&state.db)
    .await
    .map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            e.to_string(),
        )
    })?;

    Ok((
        StatusCode::CREATED,
        Json(user),
    ))
}

async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    #[derive(sqlx::FromRow)]
    struct UserWithPassword {
        id: uuid::Uuid,
        license_id: uuid::Uuid,
        username: String,
        password_hash: String,
        full_name: String,
        phone: Option<String>,
    }

    let db_user = sqlx::query_as::<_, UserWithPassword>(
        r#"
        SELECT
            id,
            license_id,
            username,
            password_hash,
            full_name,
            phone
        FROM app_user
        WHERE username = $1
        "#,
    )
    .bind(&payload.username)
    .fetch_optional(&state.db)
    .await
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            e.to_string(),
        )
    })?
    .ok_or((
        StatusCode::UNAUTHORIZED,
        "Invalid username or password".to_string(),
    ))?;

    let valid = verify_password(
        &payload.password,
        &db_user.password_hash,
    )
    .map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            e,
        )
    })?;

    if !valid {
        return Err((
            StatusCode::UNAUTHORIZED,
            "Invalid username or password".to_string(),
        ));
    }

    let user = User {
        id: db_user.id,
        license_id: db_user.license_id,
        username: db_user.username,
        full_name: db_user.full_name,
        phone: db_user.phone,
    };

    // Temporary token for now.
    // We will replace this with a real JWT next.
    let access_token =
        format!("dev-token-{}", user.id);

    Ok(Json(LoginResponse {
        access_token,
        user,
    }))
}