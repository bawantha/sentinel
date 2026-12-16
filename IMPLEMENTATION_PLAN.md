# Sentinel implementation plan

1. **Foundation** — inspect tools, install an isolated Rust toolchain if necessary,
   define workspace boundaries, domain contracts and validated YAML/JSON configuration.
2. **Evaluation engine** — implement explainable lexical relevance and groundedness,
   optional model judging, RAG metrics, deterministic security assertions, bounded
   asynchronous execution, cancellation, latency distributions and quality gates.
3. **Adapters** — implement OpenAI, Anthropic, Ollama and signed AWS Bedrock requests,
   streaming transports, SQLite migrations, regression comparisons and report exports.
4. **CLI and desktop** — expose the same application service through Clap, a loopback
   development API and Tauri 2 commands; build an accessible React/TypeScript dashboard
   with run creation, inspection, dataset management, reports and both color modes.
5. **Verification** — unit and fixture-backed HTTP integration tests, frontend tests,
   formatting, linting, release builds and an end-to-end local demonstration. Document
   the measured scope and limitations of heuristic evaluators and test evidence.
6. **Open source release** — README, architecture and contribution documentation,
   example datasets/configurations, Apache 2.0 license, CI on all desktop platforms,
   credential scan, source commit, public `bawantha/sentinel` repository and push.

## Initial environment

- Empty project folder on macOS ARM64, Xcode 26.6.
- Node 24.21, npm 11.19, Git 2.50, GitHub CLI 2.102 and SQLite 3.51 installed.
- Rust is not on PATH and no user Rust installation was found.
- Initial GitHub CLI authentication/connection check failed; verify again at release.

## Architecture

`sentinel-domain` contains contracts and pure metrics. `sentinel-providers` implements
HTTP provider ports. `sentinel-store` owns SQLite. `sentinel-engine` orchestrates runs
and gates. `sentinel-cli` and `apps/desktop/src-tauri` are delivery adapters. The React
dashboard consumes a common typed service interface over Tauri IPC or a loopback API.

Secrets are resolved from environment variables at request time and never serialized
into configuration or reports. Live cloud calls require user-configured credentials;
local protocol fixtures exercise every adapter without external billing.

## Current implementation status

The Rust workspace, provider adapters, evaluation/benchmark/security metrics,
SQLite repository, Clap CLI, Tauri IPC, React dashboard, export renderers,
example configurations, test suites and GitHub Actions are implemented in source.

Frontend production build, linting and eleven unit/component/API tests passed locally.
Rust formatting passes. The independent UI source review scored its eight findings
resolved after correction. Rendered appearance is still unverified.

Release is blocked by the active environment: Cargo cannot reach crates.io,
the CUA browser access host is unavailable, GitHub CLI cannot connect, and writes
to `.git` are denied. Rust/Tauri compilation and test execution, Cargo.lock
generation, full browser verification, committing and publishing remain outstanding.
See `docs/verification.md` for the exact tested scope and blockers.
