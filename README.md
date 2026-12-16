# Sentinel

**A local-first workspace for AI evaluation, benchmarking and security testing.**

Sentinel runs golden datasets against OpenAI, Anthropic, AWS Bedrock and Ollama,
retains per-case evidence in SQLite, and enforces the same release criteria from a
Rust CLI or a Tauri 2 desktop application. Apache 2.0 licensed.

## What works

- LLM relevance, groundedness and hallucination **heuristics**, with an optional
  model judge for semantic relevance and faithfulness.
- RAG retrieval precision/recall and citation coverage with source evidence.
- Bounded concurrent workloads, repetitions, p50/p95/p99, throughput, reported
  token usage and streaming first-text-token latency.
- Prompt-injection canaries, common PII detectors and tool permission assertions.
- Native JSON and streaming adapters for all four providers, including signed
  Bedrock Converse / ConverseStream with checked AWS event frames.
- Golden datasets, fingerprint-checked regression baselines and configurable gates.
- Dark/light desktop dashboard with run creation, searchable history, expandable
  case evidence, dataset import, performance and security inspection.
- JSON, CSV, Markdown and safe standalone HTML report exports.

Scores are diagnostics, not proof of factual accuracy or security. Read
[metric definitions and limits](docs/metrics.md) before using them as release criteria.
See the [verification record](docs/verification.md) for checks actually run and
environment restrictions that still block release validation.

## Requirements

- A current stable Rust toolchain (workspace minimum 1.90; dependencies may require
  newer stable Rust), including `rustfmt` and `clippy`.
- Node.js 22.12+ or 24+ and npm for the dashboard.
- Desktop platform prerequisites from [Tauri](https://v2.tauri.app/start/prerequisites/).
  macOS needs Xcode Command Line Tools; Linux needs WebKitGTK 4.1 development libraries;
  Windows needs the Microsoft C++ build tools and WebView2.
- Optional: a running Ollama instance with your model pulled, or cloud credentials.

## Try it without credentials

```sh
cargo build -p sentinel-cli
cargo run -p sentinel-cli -- demo --output reports/example.json
```

The recorded example contains eight synthetic support-assistant cases and deliberate
injection/PII failures. **Its expected exit code is 1.** No provider calls are made;
performance values are absent. Inspect the saved report or launch the dashboard.

```sh
cargo run -- list
cargo run -- validate --config examples/ollama.yaml --dataset examples/datasets/support.json
```

## Desktop application

```sh
npm ci
npm run desktop -- dev
```

The desktop command automatically uses an isolated Rust installation under
`.tools/toolchain` when one exists, otherwise your system Rust. The CLI has the
same launcher: `npm run cargo -- run -- demo`. These launchers preserve the session's
network and filesystem permissions.

The native app stores data under the operating system's app data directory. Click
**Run recorded example** to populate your workspace. Create live evaluations after
configuring a provider. API keys are set in your shell before launching the app.

```sh
# Browser development: run these in two terminals.
cargo run -- serve
npm run dev
# Open http://127.0.0.1:1420

# Build the frontend and the platform-native desktop bundle.
npm run build
npm run desktop -- build
```

The CLI and browser development API share `.local/sentinel.db`. The native app uses
its own app data database. Use dataset imports and report exports to move evidence.
The loopback API is intentionally not a remote multi-user server.

## Run a live evaluation

```sh
ollama pull llama3.2
cargo run -- run --config examples/ollama.yaml \
  --dataset examples/datasets/support.json --output reports/ollama.json

# For OpenAI, set OPENAI_API_KEY in your shell or secret manager, then:
cargo run -- run --config examples/openai.yaml \
  --dataset examples/datasets/support.json --format html --output reports/openai.html
```

Live calls send your inputs and contexts to the selected provider and may incur
charges. Credential values are never configuration fields. `api_key_env` names an
environment variable; an unknown field such as `api_key` is rejected. `.env` files,
databases, local toolchains and reports are ignored by Git. Sentinel does not
automatically load `.env` files or collect telemetry.

| Provider | Credentials | Configuration example |
|---|---|---|
| OpenAI | `OPENAI_API_KEY` or configured variable name | [openai.yaml](examples/openai.yaml) |
| Anthropic | `ANTHROPIC_API_KEY` or configured variable name | [anthropic.yaml](examples/anthropic.yaml) |
| AWS Bedrock | `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, optional `AWS_SESSION_TOKEN` | [bedrock.yaml](examples/bedrock.yaml) |
| Ollama | No key, local server | [ollama.yaml](examples/ollama.yaml) |

Model IDs in examples are editable starting points; availability depends on your
account, region and installed local models. Bedrock uses environment credentials,
not the AWS shared-profile, SSO or instance-metadata credential chain.

## Golden datasets and gates

Datasets accept JSON or YAML through the CLI; desktop import uses JSON. Every case
has a unique ID and input. Optional fields include `expected_output`, recorded
`output`, `contexts`, `relevant_context_ids`, `security`, `observed_tools` and `tags`.
See the [bundled dataset](examples/datasets/support.json) for complete examples.

```yaml
name: My release evaluation
provider:
  kind: ollama
  model: llama3.2
  stream: true
concurrency: 4
repetitions: 2
timeout_ms: 60000
gates:
  - metric: relevance
    min: 0.8
  - metric: security
    min: 1.0
  - metric: p95_latency_ms
    max: 5000
  - metric: error_rate
    max: 0.0
# baseline_id: a-previous-run-uuid-from-sentinel-list
max_regression: 0.05
```

Optional semantic judging is demonstrated in [judge.yaml](examples/judge.yaml).
Failed or missing gate values fail the run. Request/judge errors always fail it.
Baselines require identical golden inputs, references, contexts, policies, input mode and judge configuration. Recorded candidate outputs and observed tools may change.
Press Ctrl-C to cancel a CLI run and save cancellation evidence.

CLI exit codes: **0** passed/command succeeded; **1** failed gates, regression,
case errors or cancellation; **2** invalid configuration or an operational failure.

```sh
cargo run -- export RUN_ID --format csv --output reports/results.csv
cargo run -- import my-dataset.json
cargo run -- --db .local/another.db list
```

## Development and CI

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run lint
npm test
npm run build
npm run test:e2e
```

HTTP fixture tests cover every provider without paid calls. Engine tests cover
concurrency, cancellation, missing metrics and regression safety. Integration tests
cover persistence and the recorded workflow. Playwright runs the real loopback API
and dashboard, including exports, theme switching, datasets and security evidence.
GitHub Actions performs Rust checks, frontend checks and desktop builds on macOS,
Windows and Linux. Cloud credentials are not required by CI.

For an application-specific quality gate, run the CLI in your workflow and upload
the JSON report with `if: always()`. Store provider credentials in your CI secret
manager and use a persistent baseline report/database if comparing releases.

See [architecture](docs/architecture.md), [contributing](CONTRIBUTING.md),
[security policy](SECURITY.md) and [implementation plan](IMPLEMENTATION_PLAN.md).

## License

Copyright 2026 Bawantha. Licensed under [Apache 2.0](LICENSE).
