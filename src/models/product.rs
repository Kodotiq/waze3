use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub unit: String,
    pub selling_price: Decimal,
    pub cost_price: Option<Decimal>,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProduct {
    pub name: String,
    pub unit: Option<String>,
    pub selling_price: Decimal,
    pub cost_price: Option<Decimal>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProduct {
    pub name: Option<String>,
    pub unit: Option<String>,
    pub selling_price: Option<Decimal>,
    pub cost_price: Option<Decimal>,
    pub active: Option<bool>,
}