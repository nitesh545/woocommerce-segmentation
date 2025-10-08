use crate::models::Product;
use rand::Rng;
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

pub async fn init_db() -> Result<SqlitePool, sqlx::Error> {
    std::fs::create_dir_all("./data").ok();

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite:./data/products.db")
        .await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS products (
            id INTEGER PRIMARY KEY,
            title TEXT NOT NULL,
            price TEXT NOT NULL,
            stock_status TEXT NOT NULL,
            stock_quantity INTEGER,
            category TEXT,
            tags TEXT NOT NULL,
            on_sale BOOLEAN NOT NULL,
            created_at TEXT NOT NULL
        )
        "#,
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

pub async fn insert_or_update_product(
    pool: &SqlitePool,
    product: &Product,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO products (id, title, price, stock_status, stock_quantity, category, tags, on_sale, created_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(id) DO UPDATE SET
            title = excluded.title,
            price = excluded.price,
            stock_status = excluded.stock_status,
            stock_quantity = excluded.stock_quantity,
            category = excluded.category,
            tags = excluded.tags,
            on_sale = excluded.on_sale,
            created_at = excluded.created_at
        "#,
    )
    .bind(product.id)
    .bind(&product.title)
    .bind(&product.price)
    .bind(&product.stock_status)
    .bind(product.stock_quantity)
    .bind(&product.category)
    .bind(&product.tags)
    .bind(product.on_sale)
    .bind(&product.created_at)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_all_products(pool: &SqlitePool) -> Result<Vec<Product>, sqlx::Error> {
    sqlx::query_as::<_, Product>("SELECT * FROM products")
        .fetch_all(pool)
        .await
}

pub async fn seed_database_if_empty(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    // Check if database is empty
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM products")
        .fetch_one(pool)
        .await?;

    if count.0 > 0 {
        log::info!("Database already has {} products, skipping seed", count.0);
        return Ok(());
    }

    log::info!("Database is empty, seeding with 1,000 random products...");

    let categories = vec![
        "Electronics",
        "Clothing",
        "Books",
        "Home & Garden",
        "Sports",
        "Toys",
        "Food",
        "Beauty",
    ];
    let stock_statuses = vec!["instock", "outofstock", "onbackorder"];
    let tag_options = vec![
        "premium",
        "sale",
        "new",
        "featured",
        "bestseller",
        "limited",
    ];

    let mut rng = rand::rng();

    for i in 1..=1000 {
        let price = format!("{:.2}", rng.random_range(10.0..5000.0));
        let stock_status = stock_statuses[rng.random_range(0..stock_statuses.len())].to_string();
        let stock_quantity = if stock_status == "instock" {
            Some(rng.random_range(1..500) as i64)
        } else {
            None
        };
        let category = Some(categories[rng.random_range(0..categories.len())].to_string());

        // Random tags
        let num_tags = rng.random_range(0..4);
        let mut tags = Vec::new();
        for _ in 0..num_tags {
            tags.push(tag_options[rng.random_range(0..tag_options.len())]);
        }
        let tags_json = serde_json::to_string(&tags).unwrap();

        let on_sale = rng.random_bool(0.3); // 30% chance of being on sale
        let created_at = format!(
            "2024-{:02}-{:02}T00:00:00",
            rng.random_range(1..13),
            rng.random_range(1..28)
        );

        let product = Product {
            id: i,
            title: format!("Product {i}"),
            price,
            stock_status,
            stock_quantity,
            category,
            tags: tags_json,
            on_sale,
            created_at,
        };

        insert_or_update_product(pool, &product).await?;

        if i % 1000 == 0 {
            log::info!("Seeded {i} products...");
        }
    }

    log::info!("Successfully seeded 10,000 products!");
    Ok(())
}

use std::path::Path;

pub async fn create_database_file() -> Result<(), Box<dyn std::error::Error>> {
    let db_path = "./data/products.db";

    // Create the data directory if it doesn't exist
    if let Some(parent) = Path::new(db_path).parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Check if database file already exists
    if Path::new(db_path).exists() {
        log::info!("Database file already exists at {}", db_path);
        return Ok(());
    }

    // Create an empty database file
    std::fs::File::create(db_path)?;
    log::info!("Created database file at {}", db_path);

    Ok(())
}
