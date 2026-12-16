//! Framework-independent contracts and evaluation configuration.
pub mod config;
pub mod metrics;
pub mod model;
pub use config::*;
pub use model::*;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid configuration: {0}")]
    Config(String),
    #[error("Provider request failed: {0}")]
    Provider(String),
    #[error("Persistence failed: {0}")]
    Storage(String),
    #[error("Run cancelled")]
    Cancelled,
}
pub type Result<T> = std::result::Result<T, Error>;

#[async_trait::async_trait]
pub trait Provider: Send + Sync {
    async fn generate(&self, request: GenerationRequest) -> Result<Completion>;
}

pub trait RunRepository: Send + Sync {
    fn save_run(&self, report: &RunReport) -> Result<()>;
    fn get_run(&self, id: &str) -> Result<Option<RunReport>>;
    fn list_runs(&self, limit: usize) -> Result<Vec<RunSummary>>;
    fn save_dataset(&self, dataset: &Dataset) -> Result<()>;
    fn list_datasets(&self) -> Result<Vec<Dataset>>;
    fn get_dataset(&self, id: &str) -> Result<Option<Dataset>>;
}
