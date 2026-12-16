use clap::{Parser, Subcommand, ValueEnum};
use sentinel_domain::*;
use sentinel_service::{Service, StartRun};
use std::{path::PathBuf, sync::Arc};
use tokio_util::sync::CancellationToken;

#[derive(Parser)]
#[command(
    name = "sentinel",
    version,
    about = "Evaluate AI systems. Keep evidence. Ship with confidence."
)]
struct Cli {
    #[arg(long, global = true, default_value = ".local/sentinel.db")]
    db: PathBuf,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Run a YAML/JSON evaluation. Exit 1 for failed gates, errors or regressions.
    Run {
        #[arg(short, long)]
        config: PathBuf,
        #[arg(short, long)]
        dataset: PathBuf,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "json")]
        format: Format,
    },
    /// Evaluate bundled recorded outputs without API credentials or network calls.
    Demo {
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Validate a configuration and dataset without calling a provider.
    Validate {
        #[arg(short, long)]
        config: PathBuf,
        #[arg(short, long)]
        dataset: PathBuf,
    },
    /// Show persisted run summaries as JSON.
    List {
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    /// Export a persisted run.
    Export {
        id: String,
        #[arg(long, value_enum, default_value = "json")]
        format: Format,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Import a golden dataset into the local database.
    Import { dataset: PathBuf },
    /// Start the loopback API used by the browser development dashboard.
    Serve {
        #[arg(long, default_value_t = 8787)]
        port: u16,
    },
}
#[derive(Clone, ValueEnum)]
enum Format {
    Json,
    Csv,
    Markdown,
    Html,
}
impl Format {
    fn name(&self) -> &str {
        match self {
            Self::Json => "json",
            Self::Csv => "csv",
            Self::Markdown => "markdown",
            Self::Html => "html",
        }
    }
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    match execute().await {
        Ok(passed) => {
            if passed {
                std::process::ExitCode::SUCCESS
            } else {
                std::process::ExitCode::from(1)
            }
        }
        Err(error) => {
            eprintln!("sentinel: {error:#}");
            std::process::ExitCode::from(2)
        }
    }
}
async fn execute() -> anyhow::Result<bool> {
    let cli = Cli::parse();
    let store = Arc::new(sentinel_store::SqliteStore::open(&cli.db)?);
    let service = Arc::new(Service::new(store));
    match cli.command {
        Command::Validate { config, dataset } => {
            let config: RunConfig = sentinel_service::decode(&std::fs::read_to_string(config)?)?;
            let dataset: Dataset = sentinel_service::decode(&std::fs::read_to_string(dataset)?)?;
            config.validate(&dataset)?;
            println!("Valid: {} · {} cases", config.name, dataset.cases.len());
        }
        Command::Run {
            config,
            dataset,
            output,
            format,
        } => {
            let config: RunConfig = sentinel_service::decode(&std::fs::read_to_string(config)?)?;
            let dataset: Dataset = sentinel_service::decode(&std::fs::read_to_string(dataset)?)?;
            service.repository.save_dataset(&dataset)?;
            return run(
                service,
                StartRun {
                    config,
                    dataset_id: dataset.id,
                },
                output,
                format.name(),
            )
            .await;
        }
        Command::Demo { output } => {
            let dataset = service.demo()?;
            let config = sentinel_service::decode(include_str!("../../../examples/recorded.yaml"))?;
            return run(
                service,
                StartRun {
                    config,
                    dataset_id: dataset.id,
                },
                output,
                "json",
            )
            .await;
        }
        Command::List { limit } => println!(
            "{}",
            serde_json::to_string_pretty(&service.repository.list_runs(limit)?)?
        ),
        Command::Export { id, format, output } => {
            let report = service
                .repository
                .get_run(&id)?
                .ok_or_else(|| anyhow::anyhow!("Run not found"))?;
            write_output(
                sentinel_engine::export::render(&report, format.name())?,
                output,
            )?;
        }
        Command::Import { dataset } => {
            let dataset: Dataset = sentinel_service::decode(&std::fs::read_to_string(dataset)?)?;
            service.repository.save_dataset(&dataset)?;
            println!("Imported {} ({} cases)", dataset.name, dataset.cases.len());
        }
        Command::Serve { port } => {
            let listener =
                tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).await?;
            eprintln!("Sentinel API listening on http://127.0.0.1:{port}");
            axum::serve(listener, sentinel_service::http::router(service))
                .with_graceful_shutdown(async {
                    let _ = tokio::signal::ctrl_c().await;
                })
                .await?;
        }
    }
    Ok(true)
}
async fn run(
    service: Arc<Service>,
    request: StartRun,
    output: Option<PathBuf>,
    format: &str,
) -> anyhow::Result<bool> {
    let cancel = CancellationToken::new();
    let signal = cancel.clone();
    let signal_task = tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            signal.cancel();
        }
    });
    let result = service.execute(request, cancel).await;
    signal_task.abort();
    let report = result?;
    eprintln!(
        "{:?}: {} · {} cases · run {}",
        report.status,
        report.name,
        report.cases.len(),
        report.id
    );
    write_output(sentinel_engine::export::render(&report, format)?, output)?;
    Ok(report.status == RunStatus::Passed)
}
fn write_output(text: String, path: Option<PathBuf>) -> anyhow::Result<()> {
    if let Some(path) = path {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, text)?;
    } else {
        println!("{text}");
    }
    Ok(())
}
