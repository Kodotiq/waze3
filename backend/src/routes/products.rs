use axum::{
    extract::State,
    routing::{get, post},
    Json,
    Router,
};

use crate::{
    models::product::{CreateProduct, Product},
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(get_products).post(create_product))
}

async fn get_products(
    State(state): State<AppState>,
) -> Result<Json<Vec<Product>>, String> {
    let products = sqlx::query_as::<_, Product>(
        r#"
        SELECT
            id,
            name,
            unit,
            selling_price,
            cost_price,
            active,
            created_at,
            updated_at
        FROM product
        WHERE active = TRUE
        ORDER BY name
        "#,
    )
    .fetch_all(&state.db)
    .await
    .map_err(|e| e.to_string())?;

    Ok(Json(products))
}

async fn create_product(
    State(state): State<AppState>,
    Json(payload): Json<CreateProduct>,
) -> Result<Json<Product>, String> {
    let unit = payload
        .unit
        .unwrap_or_else(|| "unit".to_string());

    let product = sqlx::query_as::<_, Product>(
        r#"
        INSERT INTO product (
            name,
            unit,
            selling_price,
            cost_price
        )
        VALUES ($1, $2, $3, $4)

        RETURNING
            id,
            name,
            unit,
            selling_price,
            cost_price,
            active,
            created_at,
            updated_at
        "#,
    )
    .bind(payload.name)
    .bind(unit)
    .bind(payload.selling_price)
    .bind(payload.cost_price)
    .fetch_one(&state.db)
    .await
    .map_err(|e| e.to_string())?;

    Ok(Json(product))
}