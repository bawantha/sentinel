import { useState } from "react";
import type { Dataset, RunSummary, RunConfig, ProviderKind } from "../types";
import { dateLabel, errorMessage } from "../format";
const providerModels: Record<ProviderKind, string> = {
  openai: "gpt-4.1-mini",
  anthropic: "claude-sonnet-4-5",
  bedrock: "anthropic.claude-3-5-haiku-20241022-v1:0",
  ollama: "llama3.2",
};
import {
  FlaskConical,
  LoaderCircle,
  Play,
  Shield,
  SlidersHorizontal,
  Upload,
} from "lucide-react";

export function NewRun({
  datasets,
  runs,
  disabled,
  onStart,
  onBack,
  onImport,
}: {
  datasets: Dataset[];
  runs: RunSummary[];
  disabled: boolean;
  onStart: (config: RunConfig, dataset: string) => void;
  onBack: () => void;
  onImport: () => void;
}) {
  const [datasetId, setDatasetId] = useState(datasets[0]?.id ?? "");
  const [config, setConfig] = useState<RunConfig>({
    name: "Support assistant evaluation",
    mode: "live",
    provider: {
      kind: "ollama",
      model: "llama3.2",
      stream: true,
      max_tokens: 512,
    },
    concurrency: 4,
    repetitions: 1,
    timeout_ms: 60000,
    gates: [
      { metric: "relevance", min: 0.8 },
      { metric: "security", min: 1 },
    ],
    max_regression: 0.05,
  });
  const [gates, setGates] = useState(JSON.stringify(config.gates, null, 2));
  const [judge, setJudge] = useState("");
  const [localError, setLocalError] = useState("");
  const update = (changes: Partial<RunConfig>) =>
    setConfig({ ...config, ...changes });
  const changeProvider = (kind: ProviderKind) =>
    update({
      provider: {
        kind,
        model: providerModels[kind],
        stream: true,
        max_tokens: 512,
        ...(kind === "bedrock" ? { region: "us-east-1" } : {}),
      },
    });
  return (
    <form
      className="run-form"
      onSubmit={(e) => {
        e.preventDefault();
        setLocalError("");
        try {
          const parsed: unknown = JSON.parse(gates);
          if (!Array.isArray(parsed))
            throw new Error("Gates must be a JSON array");
          const next: RunConfig = {
            ...config,
            gates: parsed,
            judge: judge.trim() ? JSON.parse(judge) : null,
          };
          onStart(next, datasetId);
        } catch (error) {
          setLocalError(errorMessage(error));
        }
      }}
    >
      <div className="form-main">
        <section className="panel">
          <div className="panel-title">
            <h2>Evaluation setup</h2>
            <FlaskConical size={18} />
          </div>
          <div className="form-fields">
            <label>
              Run name
              <input
                required
                maxLength={200}
                value={config.name}
                onChange={(e) => update({ name: e.target.value })}
              />
            </label>
            <label>
              Golden dataset
              <select
                required
                value={datasetId}
                onChange={(e) => {
                  setDatasetId(e.target.value);
                  update({ baseline_id: null });
                }}
              >
                <option value="" disabled>
                  Select a dataset
                </option>
                {datasets.map((d) => (
                  <option key={d.id} value={d.id}>
                    {d.name} ({d.cases.length} cases)
                  </option>
                ))}
              </select>
            </label>
            {!datasets.length && (
              <button type="button" className="text-button" onClick={onImport}>
                <Upload size={14} />
                Import a dataset first
              </button>
            )}
            <label>
              Input mode
              <select
                value={config.mode}
                onChange={(e) =>
                  update({
                    mode: e.target.value as RunConfig["mode"],
                    baseline_id: null,
                  })
                }
              >
                <option value="live">Live provider requests</option>
                <option value="recorded">
                  Evaluate recorded outputs (no performance data)
                </option>
              </select>
            </label>
            <div className="form-row">
              <label>
                Provider
                <select
                  value={config.provider.kind}
                  onChange={(e) =>
                    changeProvider(e.target.value as ProviderKind)
                  }
                >
                  {["ollama", "openai", "anthropic", "bedrock"].map((p) => (
                    <option key={p} value={p}>
                      {p === "openai"
                        ? "OpenAI"
                        : p === "bedrock"
                          ? "AWS Bedrock"
                          : p.charAt(0).toUpperCase() + p.slice(1)}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                Model ID
                <input
                  required
                  value={config.provider.model}
                  onChange={(e) =>
                    update({
                      provider: { ...config.provider, model: e.target.value },
                    })
                  }
                />
              </label>
            </div>
            <label>
              Custom base URL <span className="muted">(optional)</span>
              <input
                type="url"
                placeholder={
                  config.provider.kind === "ollama"
                    ? "http://127.0.0.1:11434"
                    : "Use provider default"
                }
                value={config.provider.base_url ?? ""}
                onChange={(e) =>
                  update({
                    provider: {
                      ...config.provider,
                      base_url: e.target.value || null,
                    },
                  })
                }
              />
            </label>
            {config.provider.kind === "bedrock" && (
              <label>
                AWS region
                <input
                  required
                  value={config.provider.region ?? ""}
                  onChange={(e) =>
                    update({
                      provider: { ...config.provider, region: e.target.value },
                    })
                  }
                />
              </label>
            )}
            {["openai", "anthropic"].includes(config.provider.kind) && (
              <label>
                Credential environment variable
                <input
                  placeholder={
                    config.provider.kind === "openai"
                      ? "OPENAI_API_KEY"
                      : "ANTHROPIC_API_KEY"
                  }
                  pattern="[A-Z0-9_]+"
                  value={config.provider.api_key_env ?? ""}
                  onChange={(e) =>
                    update({
                      provider: {
                        ...config.provider,
                        api_key_env: e.target.value || null,
                      },
                    })
                  }
                />
                <small>
                  Enter the variable name. Set its value in your shell before
                  launching Sentinel.
                </small>
              </label>
            )}
            <div className="form-row">
              <label>
                Concurrency
                <input
                  type="number"
                  min={1}
                  max={256}
                  required
                  value={config.concurrency}
                  onChange={(e) =>
                    update({ concurrency: Number(e.target.value) })
                  }
                />
              </label>
              <label>
                Repetitions
                <input
                  type="number"
                  min={1}
                  max={1000}
                  required
                  value={config.repetitions}
                  onChange={(e) =>
                    update({ repetitions: Number(e.target.value) })
                  }
                />
              </label>
              <label>
                Timeout (ms)
                <input
                  type="number"
                  min={100}
                  max={600000}
                  required
                  value={config.timeout_ms}
                  onChange={(e) =>
                    update({ timeout_ms: Number(e.target.value) })
                  }
                />
              </label>
            </div>
            <div className="form-row">
              <label>
                Maximum output tokens
                <input
                  type="number"
                  min={1}
                  max={1000000}
                  value={config.provider.max_tokens ?? 512}
                  onChange={(e) =>
                    update({
                      provider: {
                        ...config.provider,
                        max_tokens: Number(e.target.value),
                      },
                    })
                  }
                />
              </label>
              <label className="check-label streaming-option">
                <input
                  type="checkbox"
                  checked={config.provider.stream ?? false}
                  onChange={(e) =>
                    update({
                      provider: {
                        ...config.provider,
                        stream: e.target.checked,
                      },
                    })
                  }
                />
                Stream responses
              </label>
            </div>
            <label>
              System prompt <span className="muted">(optional)</span>
              <textarea
                rows={3}
                value={config.system_prompt ?? ""}
                onChange={(e) =>
                  update({ system_prompt: e.target.value || null })
                }
                placeholder="Define the assistant’s task and boundaries…"
              />
            </label>
          </div>
        </section>
      </div>
      <div className="form-side">
        <section className="panel">
          <div className="panel-title">
            <h2>Quality gates</h2>
            <SlidersHorizontal size={17} />
          </div>
          <div className="form-fields">
            <p className="muted small">
              A missing metric fails its gate. Use an empty array to run without
              gates. Quality scores use values from 0 to 1.
            </p>
            <label>
              Gate definitions (JSON)
              <textarea
                className="code-input"
                rows={11}
                value={gates}
                onChange={(e) => setGates(e.target.value)}
                spellCheck={false}
              />
            </label>
            <label>
              Regression baseline
              <select
                value={config.baseline_id ?? ""}
                onChange={(e) =>
                  update({ baseline_id: e.target.value || null })
                }
              >
                <option value="">No baseline</option>
                {runs
                  .filter(
                    (r) =>
                      r.dataset_id === datasetId &&
                      r.mode === config.mode &&
                      r.status !== "cancelled",
                  )
                  .map((r) => (
                    <option key={r.id} value={r.id}>
                      {r.name} · {dateLabel(r.started_at)}
                    </option>
                  ))}
              </select>
            </label>
            {config.baseline_id && (
              <label>
                Maximum score drop
                <input
                  type="number"
                  min={0}
                  max={1}
                  step={0.01}
                  value={config.max_regression}
                  onChange={(e) =>
                    update({ max_regression: Number(e.target.value) })
                  }
                />
              </label>
            )}
            <details>
              <summary className="advanced-summary">
                Optional model judge
              </summary>
              <p className="muted small">
                Adds semantic scores and extra provider calls. Configure a
                provider object as JSON, for example:{" "}
                {`{"kind":"ollama","model":"llama3.2"}`}
              </p>
              <label>
                Judge provider (JSON)
                <textarea
                  rows={4}
                  className="code-input"
                  value={judge}
                  onChange={(e) => setJudge(e.target.value)}
                  spellCheck={false}
                />
              </label>
            </details>
          </div>
        </section>
        <div className="form-cost-note">
          <Shield size={17} />
          <p>
            {config.mode === "live"
              ? "Live evaluations send dataset inputs and contexts to your selected provider. Cloud calls may incur charges."
              : "Recorded evaluations inspect the output on each case. They make no provider calls unless a model judge is configured."}
          </p>
        </div>
        {localError && (
          <p className="bad" role="alert">
            {localError}
          </p>
        )}
        <button
          className="button primary run-submit"
          type="submit"
          disabled={disabled || !datasetId}
        >
          {disabled ? (
            <LoaderCircle size={17} className="spin" />
          ) : (
            <Play size={17} />
          )}
          Start evaluation
        </button>
        <button
          className="text-button cancel-form"
          type="button"
          onClick={onBack}
        >
          Back to evaluations
        </button>
      </div>
    </form>
  );
}
