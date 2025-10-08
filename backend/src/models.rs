use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, FromRow, Clone, ToSchema)]
pub struct Product {
    pub id: i64,
    pub title: String,
    pub price: String,
    pub stock_status: String,
    pub stock_quantity: Option<i64>,
    pub category: Option<String>,
    pub tags: String, // JSON array stored as string
    pub on_sale: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct SegmentRequest {
    pub conditions: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct SegmentResponse {
    pub products: Vec<Product>,
    pub count: usize,
}

// WooCommerce API structures
#[derive(Debug, Deserialize)]
pub struct WooProduct {
    pub id: i64,
    pub name: String,
    pub price: String,
    pub stock_status: String,
    pub stock_quantity: Option<i64>,
    pub categories: Vec<WooCategory>,
    pub tags: Vec<WooTag>,
    pub on_sale: bool,
    pub date_created: String,
}

#[derive(Debug, Deserialize)]
pub struct WooCategory {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct WooTag {
    pub name: String,
}
