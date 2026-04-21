use clap::Parser;
use dbase_shared::init_logging;
use tracing::info;

use dbase_scheduler::{Runner, SchedulerConfig};

#[derive(Parser, Debug)]
#[command(name = "scheduler")]
#[command(about = "Task scheduler service", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "config.toml")]
    config: String,
}

#[tokio::main]
async fn main() {
    init_logging();

    let args = Args::parse();
    info!("Loading configuration from: {}", args.config);

    let config = SchedulerConfig::from_file(&args.config).unwrap_or_default();
    info!("Configuration loaded");

    let runner = Runner::new();

    info!("Starting scheduler...");
    runner.run(&config.tasks).await;

    info!("Scheduler stopped");
}
