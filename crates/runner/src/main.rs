use clap::Parser;
use dbase_scheduler::{Task, TaskContext};
use dbase_tasks::{RfbConfig, RfbSyncTask};
use std::sync::Arc;
use tracing::{error, info};
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser, Debug)]
#[command(name = "run")]
#[command(about = "Run RfbSyncTask locally for testing", long_about = None)]
struct Args {
    #[arg(long, default_value = "./.data/tracker.db")]
    tracker_db_path: String,
    #[arg(long, default_value = "./.data/companies.db")]
    companies_db_path: String,
    #[arg(long, default_value = "1")]
    target_months_ago: u32,
}

fn init_logging() {
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt::layer().pretty())
        .init();
}

#[tokio::main]
async fn main() {
    init_logging();

    let args = Args::parse();

    let companies_db_path = args.companies_db_path.clone();
    let tracker_db_path = args.tracker_db_path.clone();

    let rfb_config = RfbConfig {
        uri: format!(
            "webdav://arquivos.receitafederal.gov.br/public.php/webdav?username=YggdBLfdninEJX9"
        ),
        target_months_ago: Some(args.target_months_ago),
    };

    let task: Arc<dyn Task> = Arc::new(RfbSyncTask::new(
        rfb_config,
        &companies_db_path,
        &tracker_db_path,
    ));
    info!("Running task '{}' locally (no scheduling)", task.name());

    let (ctx, _cancel) = TaskContext::new();
    match task.run(&ctx).await {
        Ok(()) => info!("Task '{}' completed successfully", task.name()),
        Err(e) => {
            error!("Task '{}' failed: {}", task.name(), e);
            std::process::exit(1);
        }
    }
}
