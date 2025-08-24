use dotenvy::dotenv;
use sqlx::PgPool;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing_subscriber::{fmt, EnvFilter, Registry};
use tracing_subscriber::prelude::*; // ✅ required for `.with(...)`
use tower_http::limit::RequestBodyLimitLayer;
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;

mod db;
mod models;
mod routes;

fn main_tracer() {
    println!("🧪 Top of main_tracer reached");
}


#[tokio::main]
async fn main() -> anyhow::Result<()> {
    main_tracer();
    dotenv().ok();

    // ✅ Fully initialize tracing subscriber with env filter + fmt layer
    tracing_subscriber::registry()
        .with(EnvFilter::from_default_env().add_directive("tea_backend=debug".parse()?))
        .with(fmt::layer())
        .init();

    tracing::info!("🚀 Tracing initialized"); // ✅ this should now appear

    let db_url = std::env::var("DATABASE_URL")?;
    let pool = PgPool::connect(&db_url).await?;

    let app = routes::routes(pool.clone())
    .layer(
        ServiceBuilder::new()
            .layer(RequestBodyLimitLayer::new(10 * 1024 * 1024))
            .layer(TraceLayer::new_for_http())
    );
    

    let addr = SocketAddr::from(([0, 0, 0, 0], 3090));
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("🫖 Tea App running at http://{}", addr); // ✅ this too

    axum::serve(listener, app).await?;

    Ok(())
}
