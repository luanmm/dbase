use clap::Parser;
use dbase_shared::init_logging;
use tracing::info;

use dbase_api::{ApiConfig, create_router};

#[derive(Parser, Debug)]
#[command(name = "api")]
#[command(about = "REST API service", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "config.toml")]
    config: String,
}

#[tokio::main]
async fn main() {
    init_logging();

    let args = Args::parse();
    info!("Loading configuration from: {}", args.config);

    let config = ApiConfig::from_file(&args.config).unwrap_or_default();
    info!("Configuration loaded");

    let app = create_router();

    let host = config.host.unwrap_or_else(|| "127.0.0.1".to_string());
    let port = config.port.unwrap_or(3000);

    let addr = format!("{}:{}", host, port);
    info!("Starting API server on: {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}