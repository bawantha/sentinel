//! Shared use cases for desktop IPC and the loopback development server.
pub mod http;
use sentinel_domain::*;
use sentinel_engine::Engine;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};
use tokio_util::sync::CancellationToken;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StartRun {
    pub config: RunConfig,
    pub dataset_id: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub state: String,
    pub run_id: Option<String>,
    pub error: Option<String>,
}
struct ActiveJob {
    job: Job,
    cancel: CancellationToken,
}
pub struct Service {
    pub repository: Arc<dyn RunRepository>,
    jobs: Mutex<BTreeMap<String, ActiveJob>>,
}
impl Service {
    pub fn new(repository: Arc<dyn RunRepository>) -> Self {
        Self {
            repository,
            jobs: Mutex::new(BTreeMap::new()),
        }
    }
    pub async fn execute(&self, request: StartRun, cancel: CancellationToken) -> Result<RunReport> {
        let dataset = self
            .repository
            .get_dataset(&request.dataset_id)?
            .ok_or_else(|| Error::Config("Dataset not found; import it first".into()))?;
        request.config.validate(&dataset)?;
        let baseline = request
            .config
            .baseline_id
            .as_ref()
            .map(|id| {
                self.repository
                    .get_run(id)?
                    .ok_or_else(|| Error::Config("Baseline run not found".into()))
            })
            .transpose()?;
        let provider = if request.config.mode == InputMode::Live {
            Some(sentinel_providers::build(
                request.config.provider.clone(),
                request.config.timeout_ms,
            )?)
        } else {
            None
        };
        let judge = request
            .config
            .judge
            .clone()
            .map(|config| sentinel_providers::build(config, request.config.timeout_ms))
            .transpose()?;
        let engine = Engine::new(provider, judge);
        let report = engine
            .run(request.config, dataset, baseline.as_ref(), cancel)
            .await?;
        self.repository.save_run(&report)?;
        Ok(report)
    }
    pub fn start(self: &Arc<Self>, request: StartRun) -> Result<Job> {
        let dataset = self
            .repository
            .get_dataset(&request.dataset_id)?
            .ok_or_else(|| Error::Config("Dataset not found".into()))?;
        request.config.validate(&dataset)?;
        let id = uuid::Uuid::new_v4().to_string();
        let job = Job {
            id: id.clone(),
            state: "running".into(),
            run_id: None,
            error: None,
        };
        let cancel = CancellationToken::new();
        {
            let mut jobs = self
                .jobs
                .lock()
                .map_err(|_| Error::Storage("Job lock poisoned".into()))?;
            if jobs.values().any(|j| j.job.state == "running") {
                return Err(Error::Config(
                    "A run is already active; cancel it or wait for completion".into(),
                ));
            }
            if jobs.len() > 100 {
                jobs.retain(|_, j| j.job.state == "running");
            }
            jobs.insert(
                id.clone(),
                ActiveJob {
                    job: job.clone(),
                    cancel: cancel.clone(),
                },
            );
        }
        let service = self.clone();
        tokio::spawn(async move {
            let outcome = service.execute(request, cancel).await;
            if let Ok(mut jobs) = service.jobs.lock() {
                if let Some(active) = jobs.get_mut(&id) {
                    match outcome {
                        Ok(report) => {
                            active.job.state = "completed".into();
                            active.job.run_id = Some(report.id);
                        }
                        Err(error) => {
                            active.job.state = "failed".into();
                            active.job.error = Some(error.to_string());
                        }
                    }
                }
            }
        });
        Ok(job)
    }
    pub fn job(&self, id: &str) -> Result<Job> {
        self.jobs
            .lock()
            .map_err(|_| Error::Storage("Job lock poisoned".into()))?
            .get(id)
            .map(|j| j.job.clone())
            .ok_or_else(|| Error::Config("Job not found".into()))
    }
    pub fn cancel(&self, id: &str) -> Result<()> {
        let jobs = self
            .jobs
            .lock()
            .map_err(|_| Error::Storage("Job lock poisoned".into()))?;
        let job = jobs
            .get(id)
            .ok_or_else(|| Error::Config("Job not found".into()))?;
        job.cancel.cancel();
        Ok(())
    }
    pub fn demo(&self) -> Result<Dataset> {
        let dataset: Dataset =
            serde_json::from_str(include_str!("../../../examples/datasets/support.json"))
                .map_err(|e| Error::Config(e.to_string()))?;
        self.repository.save_dataset(&dataset)?;
        Ok(dataset)
    }
}

pub fn decode<T: serde::de::DeserializeOwned>(text: &str) -> Result<T> {
    serde_yaml::from_str(text).map_err(|e| Error::Config(e.to_string()))
}
