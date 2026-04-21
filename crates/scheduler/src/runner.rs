use chrono::Utc;
use cron::Schedule;
use std::str::FromStr;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use tracing::{error, info, warn};

use crate::config::TaskConfig;
use crate::task::{Task, TaskContext};

pub struct Runner {
    tasks: Vec<Arc<dyn Task>>,
}

impl Runner {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn register(&mut self, task: Arc<dyn Task>) {
        self.tasks.push(task);
    }

    pub async fn run(&self, task_config: &[TaskConfig]) {
        info!("Starting scheduler with {} tasks", self.tasks.len());

        let (ctx, cancel_tx) = TaskContext::new();

        let mut handles = Vec::new();

        for task in &self.tasks {
            let config = task_config.iter().find(|c| c.name == task.name());
            let enabled = config.map(|c| c.enabled).unwrap_or(true);
            let cron_expr = config.map(|c| c.cron.as_str()).unwrap_or("* * * * *");

            if !enabled {
                warn!("Task {} is disabled, skipping", task.name());
                continue;
            }

            let schedule = match Schedule::from_str(cron_expr) {
                Ok(s) => s,
                Err(e) => {
                    error!("Invalid cron expression for {}: {}", task.name(), e);
                    continue;
                }
            };

            let task_ctx = TaskContext {
                cancel_signal: ctx.cancel_signal.clone(),
            };

            let task_name = task.name().to_string();
            let task_arc = task.clone();

            let handle = tokio::spawn(async move {
                Self::run_taskloop(task_name, task_arc, schedule, task_ctx).await;
            });
            handles.push(handle);
        }

        let _ = cancel_tx;

        for handle in handles {
            let _ = handle.await;
        }
    }

    async fn run_taskloop(name: String, task: Arc<dyn Task>, schedule: Schedule, ctx: TaskContext) {
        info!("Task {} started with schedule", name);

        let next_times = schedule.upcoming(Utc);

        for datetime in next_times {
            let now = Utc::now();
            if datetime > now {
                let delay = datetime.signed_duration_since(now);
                if delay.num_milliseconds() > 0 {
                    sleep(Duration::from_millis(delay.num_milliseconds() as u64)).await;
                }
            }

            info!("Executing task: {}", name);
            match task.run(&ctx).await {
                Ok(()) => info!("Task {} completed successfully", name),
                Err(e) => error!("Task {} failed: {}", name, e),
            }
        }
    }
}

impl Default for Runner {
    fn default() -> Self {
        Self::new()
    }
}