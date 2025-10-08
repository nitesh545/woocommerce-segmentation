use reqwest::Client;
use crate::models::{Product, WooProduct};
use std::env;

pub async fn fetch_products() -> Result<Vec<Product>, Box<dyn std::error::Error + Send + Sync>> {
    let base_url = env::var("WOO_BASE_URL")?;
    let consumer_key = env::var("WOO_CONSUMER_KEY")?;
    let consumer_secret = env::var("WOO_CONSUMER_SECRET")?;

    let client = Client::new();
    let mut all_products = Vec::new();
    let mut page = 1;

    loop {
        let url = format!(
            "{}/wp-json/wc/v3/products?consumer_key={}&consumer_secret={}&per_page=100&page={}",
            base_url, consumer_key, consumer_secret, page
        );

        let response = client.get(&url).send().await?;

        if response.status() != 200 {
            break;
        }

        let products: Vec<WooProduct> = response.json().await?;

        if products.is_empty() {
            break;
        }

        for woo_product in products {
            let tags_json = serde_json::to_string(
                &woo_product.tags.iter().map(|t| &t.name).collect::<Vec<_>>()
            )?;

            all_products.push(Product {
                id: woo_product.id,
                title: woo_product.name,
                price: woo_product.price,
                stock_status: woo_product.stock_status,
                stock_quantity: woo_product.stock_quantity,
                category: woo_product.categories.first().map(|c| c.name.clone()),
                tags: tags_json,
                on_sale: woo_product.on_sale,
                created_at: woo_product.date_created,
            });
        }

        page += 1;
    }

    Ok(all_products)
}
