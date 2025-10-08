FROM rust:1.90 as builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

RUN mkdir -p /app/data
RUN touch /app/data/products.db

COPY --from=builder /app/target/release/woocommerce-backend /app/backend

EXPOSE 8080

CMD ["./backend"]
