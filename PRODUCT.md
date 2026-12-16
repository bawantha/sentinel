# Sentinel

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

User specified: Rust, Tokio, Reqwest, Tauri 2, React, TypeScript, SQLite, Clap,
Serde JSON/YAML. The dashboard is a web UI inside a native desktop wrapper.

## Product Purpose

An open-source, local-first AI evaluation, benchmarking and security testing platform.
One evaluation definition is usable interactively and as a CI quality gate.

## Users

Engineering teams evaluating LLM and RAG applications. The user confirmed a compact
workspace centered on run results, regressions and failed quality gates.

## Operating Context

Golden datasets, concurrent provider requests, regression baselines, CI/CD pipelines,
local SQLite history and exportable reports. Cloud credentials are supplied locally.

## Capabilities and Constraints

LLM and RAG metrics, performance distributions, prompt-injection and PII checks,
agent permission validation, four provider integrations, quality gates and desktop UI.
Apache 2.0. Never commit credentials. Deterministic heuristics must be identified as
heuristics; generated or fixture-backed data must be clearly identified.

## Brand Commitments

Sentinel. The user approved a neutral engineering workspace with teal accents and
dark/light modes. Clear, precise wording with no unsupported reliability claims.

## Product Principles

- Explain scores and retain per-case evidence.
- Share behavior across desktop and CLI.
- Persist locally and resolve secrets only at execution time.
- Make failed quality gates actionable.
