import { invoke, isTauri } from "@tauri-apps/api/core";
import type {
  Dataset,
  ExportFormat,
  Job,
  RunConfig,
  RunReport,
  RunSummary,
} from "./types";

async function call<T>(
  command: string,
  path: string,
  args: Record<string, unknown> = {},
  method = "GET",
  body?: unknown,
): Promise<T> {
  if (isTauri()) {
    try {
      return await invoke<T>(command, args);
    } catch (error) {
      throw new Error(String(error));
    }
  }
  const response = await fetch(`/api${path}`, {
    method,
    headers: {
      "content-type": "application/json",
      "x-sentinel-client": "dashboard",
    },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (!response.ok) {
    const text = await response.text();
    let message = `Sentinel API returned HTTP ${response.status}. Start the API with cargo run -- serve and use the dashboard development server.`;
    try {
      const payload: unknown = JSON.parse(text);
      if (
        typeof payload === "object" &&
        payload !== null &&
        "error" in payload &&
        typeof payload.error === "string" &&
        payload.error.trim()
      ) {
        message = payload.error.slice(0, 2000);
      }
    } catch {
      // Proxy/server HTML is not useful application error text.
    }
    throw new Error(message);
  }
  try {
    return (await response.json()) as T;
  } catch {
    throw new Error(
      "Sentinel API returned an invalid response. Start the API with cargo run -- serve and check the dashboard proxy configuration.",
    );
  }
}
export const api = {
  runs: () => call<RunSummary[]>("list_runs", "/runs"),
  report: async (id: string) => {
    const report = await call<RunReport | null>(
      "get_run",
      `/runs/${encodeURIComponent(id)}`,
      { id },
    );
    if (!report) throw new Error("Run not found");
    return report;
  },
  datasets: () => call<Dataset[]>("list_datasets", "/datasets"),
  importDataset: (dataset: Dataset) =>
    call<void>("import_dataset", "/datasets", { dataset }, "POST", dataset),
  demo: () => call<Dataset>("load_demo", "/demo", {}, "POST", {}),
  start: (config: RunConfig, dataset_id: string) =>
    call<Job>(
      "start_run",
      "/runs",
      { request: { config, dataset_id } },
      "POST",
      { config, dataset_id },
    ),
  job: (id: string) =>
    call<Job>("get_job", `/jobs/${encodeURIComponent(id)}`, { id }),
  cancel: (id: string) =>
    call<void>(
      "cancel_run",
      `/jobs/${encodeURIComponent(id)}/cancel`,
      { id },
      "POST",
      {},
    ),
  export: async (id: string, format: ExportFormat): Promise<string> => {
    if (isTauri()) return invoke<string>("export_report", { id, format });
    const response = await fetch(
      `/api/export/${encodeURIComponent(id)}/${format}`,
    );
    if (!response.ok) throw new Error("Could not export report");
    return response.text();
  },
};
