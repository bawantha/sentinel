use sentinel_domain::*;
use sentinel_service::{Job, Service, StartRun};
use std::sync::Arc;
use tauri::{Manager, State};
type AppState = Arc<Service>;
fn stringify(e: Error) -> String {
    e.to_string()
}
#[tauri::command]
fn list_runs(state: State<'_, AppState>) -> std::result::Result<Vec<RunSummary>, String> {
    state.repository.list_runs(1000).map_err(stringify)
}
#[tauri::command]
fn get_run(
    state: State<'_, AppState>,
    id: String,
) -> std::result::Result<Option<RunReport>, String> {
    state.repository.get_run(&id).map_err(stringify)
}
#[tauri::command]
fn list_datasets(state: State<'_, AppState>) -> std::result::Result<Vec<Dataset>, String> {
    state.repository.list_datasets().map_err(stringify)
}
#[tauri::command]
fn import_dataset(state: State<'_, AppState>, dataset: Dataset) -> std::result::Result<(), String> {
    state.repository.save_dataset(&dataset).map_err(stringify)
}
#[tauri::command]
fn load_demo(state: State<'_, AppState>) -> std::result::Result<Dataset, String> {
    state.demo().map_err(stringify)
}
#[tauri::command]
async fn start_run(
    state: State<'_, AppState>,
    request: StartRun,
) -> std::result::Result<Job, String> {
    state.inner().start(request).map_err(stringify)
}
#[tauri::command]
fn get_job(state: State<'_, AppState>, id: String) -> std::result::Result<Job, String> {
    state.job(&id).map_err(stringify)
}
#[tauri::command]
fn cancel_run(state: State<'_, AppState>, id: String) -> std::result::Result<(), String> {
    state.cancel(&id).map_err(stringify)
}
#[tauri::command]
fn export_report(
    state: State<'_, AppState>,
    id: String,
    format: String,
) -> std::result::Result<String, String> {
    let report = state
        .repository
        .get_run(&id)
        .map_err(stringify)?
        .ok_or("Run not found")?;
    sentinel_engine::export::render(&report, &format).map_err(stringify)
}
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let path = app.path().app_data_dir()?.join("sentinel.db");
            let store = sentinel_store::SqliteStore::open(path)?;
            app.manage(Arc::new(Service::new(Arc::new(store))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_runs,
            get_run,
            list_datasets,
            import_dataset,
            load_demo,
            start_run,
            get_job,
            cancel_run,
            export_report
        ])
        .run(tauri::generate_context!())
        .expect("Failed to start Sentinel desktop");
}
