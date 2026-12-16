import { CircleHelp, Shield, Zap, Cable } from "lucide-react";

export function Providers() {
  return (
    <>
      <div className="inline-note">
        <Shield size={21} />
        <div>
          <strong>Credentials belong in your environment</strong>
          <p>
            Launch Sentinel from a shell with the required variables set. API
            keys are resolved only when a request runs and are never stored in
            configurations or reports.
          </p>
        </div>
      </div>
      <section className="panel">
        <div className="panel-title">
          <h2>Provider integrations</h2>
          <Cable size={18} />
        </div>
        <div className="provider-list">
          {[
            {
              kind: "OpenAI",
              api: "Chat Completions · JSON & SSE",
              env: "OPENAI_API_KEY",
              endpoint: "https://api.openai.com/v1",
              detail:
                "OpenAI-compatible endpoints are supported through a custom base URL.",
            },
            {
              kind: "Anthropic",
              api: "Messages · JSON & SSE",
              env: "ANTHROPIC_API_KEY",
              endpoint: "https://api.anthropic.com/v1",
              detail:
                "Text and tool-use responses, with input and output token accounting.",
            },
            {
              kind: "AWS Bedrock",
              api: "Converse · JSON & AWS event stream",
              env: "AWS_ACCESS_KEY_ID + AWS_SECRET_ACCESS_KEY",
              endpoint: "Regional bedrock-runtime endpoint",
              detail:
                "SigV4 signing. Optional AWS_SESSION_TOKEN. Set the region and model ID in your run.",
            },
            {
              kind: "Ollama",
              api: "Chat · JSON & NDJSON",
              env: "No API key required",
              endpoint: "http://127.0.0.1:11434",
              detail:
                "Run local models. Pull your selected model with Ollama before evaluating.",
            },
          ].map((p, i) => (
            <div className="provider-row" key={p.kind}>
              <span className="provider-logo">
                {i === 3 ? <Zap size={24} /> : <Cable size={24} />}
              </span>
              <div>
                <h3>{p.kind}</h3>
                <p>{p.api}</p>
                <small>{p.detail}</small>
                <code>{p.endpoint}</code>
              </div>
              <div className="provider-env">
                <span>Environment</span>
                <code>{p.env}</code>
              </div>
            </div>
          ))}
        </div>
      </section>
      <div className="inline-note">
        <CircleHelp size={20} />
        <p>
          Provider models and account availability vary. Examples are editable
          starting points. Authentication, quota and network errors appear as
          failed test cases with actionable error messages.
        </p>
      </div>
    </>
  );
}
