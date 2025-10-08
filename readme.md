# WooCommerce Product Segmentation

A full-stack Rust application for ingesting, storing, and segmenting WooCommerce products using microservices architecture.

## 🚀 Live Demo

- **Frontend:** [Your Vercel/Railway URL]
- **Backend API:** [Your Backend URL]
- **Swagger Docs:** [Your Backend URL]/swagger-ui/

## 🏗️ Architecture

This project follows a microservices architecture:

- **Backend Service** (Actix-Web): Product ingestion, storage, and segment evaluation
- **Frontend Service** (Leptos): Interactive UI for product display and segment filtering
- **Database** (SQLite3): Local product storage

## 🛠️ Tech Stack

- **Backend:** Rust + Actix-Web + SQLx
- **Frontend:** Rust + Leptos (WebAssembly)
- **Database:** SQLite3
- **API Documentation:** Swagger/OpenAPI
- **Containerization:** Docker + Docker Compose

## 📋 Features

✅ WooCommerce REST API integration
✅ Periodic product ingestion (every 6 hours via cron)
✅ Text-based segment rule editor
✅ Real-time product filtering
✅ RESTful API with Swagger documentation
✅ Responsive product card UI
✅ Docker containerization
✅ Microservices architecture

## 🔧 Setup Instructions

### Prerequisites

- Rust 1.75+ ([Install Rust](https://rustup.rs/))
- Docker & Docker Compose (optional)
- Trunk CLI for frontend: `cargo install trunk`
- wasm32 target: `rustup target add wasm32-unknown-unknown`

### Local Development

1. **Clone the repository**

```bash
git clone <your-repo-url>
cd woocommerce-segmentation
```

2. **Set up environment variables**

```bash
cp .env.example .env
# Edit .env with your configuration if needed
```

3. **Run Backend**

```bash
cd backend
cargo run
# Backend runs on http://localhost:8080
```

4. **Run Frontend** (in new terminal)

```bash
cd frontend
trunk serve --port 8000
# Frontend runs on http://localhost:8000
```

### Docker Deployment

```bash
# Build and start all services
docker-compose up -d

# View logs
docker-compose logs -f

# Stop services
docker-compose down
```

Access:

- Frontend: <http://localhost:8000>
- Backend API: <http://localhost:8080>
- Swagger UI: <http://localhost:8080/swagger-ui/>

## 📡 API Endpoints

### `GET /api/products`

Returns all products stored in the database.

**Response:**

```json
[
  {
    "id": 123,
    "title": "Product Name",
    "price": "999.99",
    "stock_status": "instock",
    "stock_quantity": 50,
    "category": "Electronics",
    "tags": "[\"tag1\", \"tag2\"]",
    "on_sale": true,
    "created_at": "2024-01-01T00:00:00"
  }
]
```

### `POST /api/segments/evaluate`

Evaluates segment conditions and returns filtered products.

**Request:**

```json
{
  "conditions": "price > 1000\nstock_status = instock\non_sale = true"
}
```

**Response:**

```json
{
  "products": [...],
  "count": 5
}
```

### `POST /api/ingest`

Manually triggers product ingestion from WooCommerce.

**Response:**

```json
{
  "message": "Successfully ingested 42 products"
}
```

## 🎯 Segment Rule Examples

The segment editor supports text-based rules (one per line):

```
price > 1000
price < 5000
stock_status = instock
on_sale = true
category = Smartphones
tags contains premium
stock_quantity > 10
```

**Supported Operators:**

- `=` - Equals
- `!=` - Not equals
- `>` - Greater than
- `<` - Less than
- `>=` - Greater than or equal
- `<=` - Less than or equal
- `contains` - String contains (for tags)

## 🔄 Product Ingestion Logic

The application uses a hybrid ingestion approach:

1. **Automatic Cron Job:** Runs every 6 hours to fetch latest products from WooCommerce
2. **Manual Trigger:** Use `POST /api/ingest` endpoint for on-demand ingestion
3. **Upsert Logic:** Products are inserted or updated based on product ID to avoid duplicates

### Data Mapping

| Local Field      | WooCommerce Field   | Notes                    |
|------------------|---------------------|--------------------------|
| id               | id                  | Product ID               |
| title            | name                | Product title            |
| price            | price               | String format            |
| stock_status     | stock_status        | instock/outofstock       |
| stock_quantity   | stock_quantity      | Can be null              |
| category         | categories[0].name  | First category only      |
| tags             | tags[].name         | JSON array string        |
| on_sale          | on_sale             | Boolean                  |
| created_at       | date_created        | ISO 8601 string          |

## 🧪 Testing

Run backend tests:

```bash
cd backend
cargo test
```

Run frontend tests:

```bash
cd frontend
cargo test
```

## 📦 Deployment

### Vercel (Frontend)

1. Install Vercel CLI: `npm i -g vercel`
2. Build frontend:

```bash
cd frontend
trunk build --release
```

3. Deploy:

```bash
vercel deploy dist/
```

### Railway/Render (Backend)

1. Create new service
2. Connect GitHub repository
3. Set build command: `cargo build --release`
4. Set start command: `./target/release/woocommerce-backend`
5. Add environment variables from `.env.example`

## 📝 License

MIT

## 🤝 Contributing

Contributions welcome! Please open an issue or submit a pull request.
