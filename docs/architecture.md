# Architecture

Sentinel is a Rust workspace with delivery adapters for the CLI, Tauri and a loopback
development HTTP API. All interfaces execute the same application use cases.

```mermaid
flowchart LR
  CLI[Clap CLI] --> Service
  React[React dashboard] --> IPC[Tauri commands]
  React --> API[Loopback Axum API]
  IPC --> Service
  API --> Service
  Service --> Engine[Tokio evaluation engine]
  Service --> Store[SQLite repository]
  Engine --> Ports[Domain provider port]
  Ports --> HTTP[Reqwest adapters]
  HTTP --> Providers[OpenAI / Anthropic / Bedrock / Ollama]
```

| Crate | Responsibility | Dependencies inward |
|---|---|---|
| `sentinel-domain` | Validated configuration, test cases, reports, repository/provider ports, pure metrics | Serde and small utility libraries |
| `sentinel-providers` | HTTP transport, streaming decoders, AWS signing | domain |
| `sentinel-engine` | Scheduling, evaluation, judging, gates, regression, exports | domain |
| `sentinel-store` | SQLite migrations and repository implementation | domain |
| `sentinel-service` | Dataset import, saved runs, jobs and cancellation | domain, engine, providers, store |
| `sentinel-cli` | Argument parsing, exit semantics, files and development server | service and adapters |
| `sentinel-desktop` | Tauri lifecycle, IPC and application data path | service and adapters |

The engine accepts a `Provider` trait object for substitution in tests and custom
integrations. The service accepts a `RunRepository` trait object. Evaluation and
report rendering have no knowledge of Tauri or React. Pure lexical scoring lives
beside domain contracts; provider-specific response shapes stay in their adapter.
YAML decoding uses the [YAML organization's maintained Serde implementation](https://docs.rs/yaml_serde/)
through a Cargo alias named `serde_yaml`.

## Execution

1. Decode JSON or YAML with unknown-field rejection. Validate IDs, bounds, workload
   size and gates before starting. The service loads the selected golden dataset.
2. Hash the golden dataset's canonical Serde JSON representation with SHA-256, excluding candidate outputs and observed tool traces.
   Load and validate an optional baseline's dataset, input mode and judge configuration.
3. Schedule cases with `buffer_unordered(concurrency)`. Requests are bounded to
   256 simultaneous cases and 100,000 total requests. Repeated input evidence is capped at 128 MiB. Cases are cloned lazily as slots open. Repetitions are explicit.
4. Enforce timeouts and cooperative cancellation for provider and judge calls.
   No automatic retries obscure latency or multiply paid calls.
5. Retain model output, reference, contexts, retrieval labels, tool observations,
   security policy, scores, findings, usage and error on each result.
6. Aggregate metrics only over cases where they are defined. Compute nearest-rank
   p50/p95/p99 for successful live requests. Throughput is successful requests per
   end-to-end run second, including judging when enabled. Missing usage is recorded
   as unavailable coverage rather than estimated tokens.
7. Fail the run for any request/judge error, failed gate or regression. Cancellation
   yields `cancelled`. Save completed evidence atomically to SQLite.

Recorded mode consumes `output` from the dataset. It makes no inference requests;
an explicitly configured judge still makes judge requests. No inference latency or
throughput is reported for recorded mode. Token totals are provider-reported only.

## Streaming

Reqwest consumes response byte streams with a 16 MiB response limit and a bounded
timeout. SSE handling preserves partial UTF-8 bytes and supports multiple `data:`
lines and CRLF framing. OpenAI `[DONE]`, Anthropic `message_stop`, Ollama `done`
and Bedrock `messageStop` mark complete streams. Truncated streams fail the case.
Bedrock decoding validates AWS event frame lengths and both CRC32 checksums before
using JSON payloads. First-text-token latency is measured on the first text delta;
complete nonstreaming responses do not claim first-token latency.

## Persistence

SQLite uses a versioned migration in a transaction, WAL, foreign keys and a five
second busy timeout. Runs have indexed timestamps and separate summary/report JSON
columns so history does not load all case evidence. Run IDs are immutable. Dataset
IDs support upserts, while reports retain a fingerprint and their own evidence.
SQL values are always bound parameters. The default CLI path is
`.local/sentinel.db`; the desktop uses the operating system's application data folder.

The service allows one active interactive job, with bounded in-memory job history.
The CLI can run isolated workloads independently. Desktop shutdown stops in-flight
work; interactive jobs are not durable/resumable across application restarts.

## Trust boundaries

Provider endpoints require HTTPS except on loopback. Embedded credentials and URL
queries/fragments are rejected. Redirects are disabled. Key variable names are
serializable; secret values are resolved at request time. Upstream response bodies
are omitted from error messages because they may echo secrets. No telemetry exists.
Bedrock uses environment credentials and optional session tokens; it does not
implement the AWS shared-profile/SSO/IMDS credential chain.

Tauri loads local assets under a restricted CSP and a single-window capability.
The development API binds IPv4 loopback only, grants no CORS, validates Host and
Origin and requires a custom mutation header. It is a local development interface,
not a multi-tenant network service. Do not reverse-proxy it publicly.

Reports necessarily contain evaluated inputs/outputs and may contain detected PII.
Treat databases and exported reports according to the sensitivity of your datasets.
HTML exports escape model content and disable scripts; CSV cells are formula-safe.
Prompt-injection probes and agent permission checks are tests of observed behavior,
not an agent execution sandbox. No tools in test responses are executed by Sentinel.

## Extension points

Implement `Provider` for a custom agent or application endpoint; normalize text,
usage and tool names to `Completion`. Implement `RunRepository` for another store.
Add pure metrics to the domain evaluator, expose their configuration and register
their display label. Changes to report fields must preserve or migrate the stored
schema version. An API versioning layer is required before remote deployment.
