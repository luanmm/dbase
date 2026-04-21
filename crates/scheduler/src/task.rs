use async_trait::async_trait;
use dbase_shared::Result;
use std::sync::Arc;
use tokio::sync::broadcast;

pub struct TaskContext {
    pub cancel_signal: Arc<broadcast::Sender<()>>,
}

impl TaskContext {
    pub fn new() -> (Self, Arc<broadcast::Sender<()>>) {
        let (tx, _) = broadcast::channel(1);
        let tx = Arc::new(tx);
        (Self { cancel_signal: tx.clone() }, tx)
    }
}

#[async_trait]
pub trait Task: Send + Sync {
    fn name(&self) -> &str;
    fn schedule(&self) -> &str;
    async fn run(&self, ctx: &TaskContext) -> Result<()>;
}

pub struct TaskRegistry {
    tasks: Vec<Box<dyn Task>>,
}

impl TaskRegistry {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn register(&mut self, task: Box<dyn Task>) {
        self.tasks.push(task);
    }

    pub fn tasks(&self) -> &[Box<dyn Task>] {
        &self.tasks
    }
}

impl Default for TaskRegistry {
    fn default() -> Self {
        Self::new()
    }
}