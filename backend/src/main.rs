mod models;
mod db;
mod woocommerce;
mod segment_evaluator;

use actix_web::{web, App, HttpResponse, HttpServer, middleware};
use actix_cors::Cors;
use sqlx::SqlitePool;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(get_products, evaluate_segment, ingest_products),
    components(schemas(models::Product, models::SegmentRequest, models::SegmentResponse))
)]
struct ApiDoc;

#[utoipa::path(
    get,
    path = "/api/products",
    responses(
        (status = 200, description = "List all products", body = Vec<Product>)
    )
)]
async fn get_products(pool: web::Data<SqlitePool>) -> HttpResponse {
    match db::get_all_products(pool.get_ref()).await {
        Ok(products) => HttpResponse::Ok().json(products),
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e)),
    }
}

#[utoipa::path(
    post,
    path = "/api/segments/evaluate",
    request_body = SegmentRequest,
    responses(
        (status = 200, description = "Evaluate segment conditions", body = SegmentResponse)
    )
)]
async fn evaluate_segment(
    pool: web::Data<SqlitePool>,
    req: web::Json<models::SegmentRequest>,
) -> HttpResponse {
    match db::get_all_products(pool.get_ref()).await {
        Ok(products) => {
            let filtered = segment_evaluator::evaluate_segment(products, &req.conditions);
            let count = filtered.len();
            HttpResponse::Ok().json(models::SegmentResponse {
                products: filtered,
                count,
            })
        }
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e)),
    }
}

#[utoipa::path(
    post,
    path = "/api/ingest",
    responses(
        (status = 200, description = "Ingest products from WooCommerce")
    )
)]
async fn ingest_products(pool: web::Data<SqlitePool>) -> HttpResponse {
    match woocommerce::fetch_products().await {
        Ok(products) => {
            let mut count = 0;
            for product in products {
                if db::insert_or_update_product(pool.get_ref(), &product).await.is_ok() {
                    count += 1;
                }
            }
            HttpResponse::Ok().json(serde_json::json!({
                "message": format!("Successfully ingested {} products", count)
            }))
        }
        Err(e) => HttpResponse::InternalServerError().body(format!("Error: {}", e)),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv::dotenv().ok();
    env_logger::init();

    db::create_database_file().await.expect("Failed to create database file");

    let pool = db::init_db().await.expect("Failed to initialize database");
    db::seed_database_if_empty(&pool).await.expect("Failed to seed database");
    let pool_data = web::Data::new(pool);

    // Start cron job for periodic ingestion
    tokio::spawn({
        let pool_clone = pool_data.clone();
        async move {
            let mut scheduler = tokio_cron_scheduler::JobScheduler::new().await.unwrap();
            let pool_for_job = pool_clone.clone();

            scheduler.add(tokio_cron_scheduler::Job::new_async("0 0 */6 * * *", move |_uuid, _l| {
                let pool_inner = pool_for_job.clone();
                Box::pin(async move {
                    log::info!("Running scheduled product ingestion");
                    if let Ok(products) = woocommerce::fetch_products().await {
                        for product in products {
                            let _ = db::insert_or_update_product(pool_inner.get_ref(), &product).await;
                        }
                    }
                })
            }).unwrap()).await.unwrap();
            scheduler.start().await.unwrap();
            loop {
                tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await;
            }
        }
    });

    let openapi = ApiDoc::openapi();

    println!("Starting server at http://0.0.0.0:8080");

    HttpServer::new(move || {
        let cors = Cors::permissive();

        App::new()
            .app_data(pool_data.clone())
            .wrap(middleware::Logger::default())
            .wrap(cors)
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", openapi.clone())
            )
            .route("/api/products", web::get().to(get_products))
            .route("/api/segments/evaluate", web::post().to(evaluate_segment))
            .route("/api/ingest", web::post().to(ingest_products))
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
