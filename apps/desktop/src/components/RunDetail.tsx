import { useState } from "react";
import type { RunReport } from "../types";
import { dateLabel, metricLabel, valueLabel } from "../format";
import {
  Status,
  ScoreBars,
  GateList,
  PerformanceView,
} from "./EvaluationWidgets";
import {
  ArrowLeft,
  Check,
  CheckCheck,
  ChevronRight,
  Search,
  Shield,
  ShieldCheck,
} from "lucide-react";

export function RunDetail({
  report,
  onBack,
}: {
  report: RunReport;
  onBack: () => void;
}) {
  const [tab, setTab] = useState("cases");
  const [query, setQuery] = useState("");
  const [onlyFindings, setOnlyFindings] = useState(false);
  const findings = report.cases.reduce((n, c) => n + c.findings.length, 0);
  const cases = report.cases.filter(
    (c) =>
      `${c.case_id} ${c.input} ${c.output}`
        .toLowerCase()
        .includes(query.toLowerCase()) &&
      (!onlyFindings || c.findings.length || c.error),
  );
  return (
    <>
      <button className="text-button back-link" onClick={onBack}>
        <ArrowLeft size={15} />
        All evaluations
      </button>
      <div className="run-meta">
        <Status status={report.status} />
        <span className="tag">
          {report.config.mode === "recorded"
            ? "Recorded outputs"
            : "Live requests"}
        </span>
        <span>{report.config.provider.model}</span>
        <span>{report.cases.length} cases</span>
        <span>{dateLabel(report.started_at)}</span>
        <code>{report.id.slice(0, 8)}</code>
      </div>
      <div className="detail-grid">
        <section className="panel">
          <div className="panel-title">
            <h2>Quality scores</h2>
            <span className="tag">
              Lexical heuristics{report.config.judge ? " + model judge" : ""}
            </span>
          </div>
          <ScoreBars scores={report.scores} />
          <p className="metric-disclaimer">
            Relevance measures reference token coverage. Faithfulness measures
            answer tokens found in context. The hallucination proxy is its
            complement; these diagnostics do not establish factual truth.
          </p>
        </section>
        <section className="panel">
          <div className="panel-title">
            <h2>Release criteria</h2>
            <ShieldCheck size={17} />
          </div>
          <GateList report={report} />
        </section>
      </div>
      <section className="panel">
        <div className="table-toolbar">
          <div className="tabs" role="group" aria-label="Result sections">
            {[
              ["cases", "Test cases"],
              ["security", `Security findings (${findings})`],
              ["performance", "Performance"],
              ["config", "Configuration"],
            ].map(([key, label]) => (
              <button
                key={key}
                aria-pressed={tab === key}
                className={tab === key ? "active" : ""}
                onClick={() => setTab(key)}
              >
                {label}
              </button>
            ))}
          </div>
        </div>
        {tab === "performance" ? (
          <div className="panel-body">
            <PerformanceView report={report} />
          </div>
        ) : tab === "config" ? (
          <pre className="config-code">
            {JSON.stringify(report.config, null, 2)}
          </pre>
        ) : (
          <>
            <div className="case-toolbar">
              <label className="search-field">
                <Search size={15} />
                <input
                  aria-label="Search test cases"
                  placeholder="Search test cases…"
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                />
              </label>
              {tab === "cases" && (
                <label className="check-label">
                  <input
                    type="checkbox"
                    checked={onlyFindings}
                    onChange={(e) => setOnlyFindings(e.target.checked)}
                  />
                  Only findings and errors
                </label>
              )}
            </div>
            <div className="case-list">
              {cases
                .filter(
                  (c) => tab !== "security" || c.findings.length > 0 || c.error,
                )
                .map((c) => (
                  <details
                    key={`${c.iteration}-${c.case_id}`}
                    className="case-item"
                  >
                    <summary>
                      <span
                        className={
                          c.error || c.findings.length ? "bad" : "good"
                        }
                      >
                        {c.error || c.findings.length ? (
                          <Shield size={17} />
                        ) : (
                          <Check size={17} />
                        )}
                      </span>
                      <strong>{c.case_id}</strong>
                      <span className="muted case-input">{c.input}</span>
                      <span className="numeric">
                        {c.findings.length
                          ? `${c.findings.length} finding${c.findings.length === 1 ? "" : "s"}`
                          : c.error
                            ? "Error"
                            : valueLabel("relevance", c.scores.relevance)}
                      </span>
                      <ChevronRight size={15} />
                    </summary>
                    <div className="case-evidence">
                      <dl>
                        <dt>Input</dt>
                        <dd>{c.input}</dd>
                        <dt>Expected response</dt>
                        <dd>{c.expected_output ?? "No reference provided"}</dd>
                        <dt>Observed response</dt>
                        <dd className="observed-output">
                          {c.output || "No response"}
                        </dd>
                      </dl>
                      {c.contexts.length > 0 && (
                        <div className="context-evidence">
                          <h3>Retrieved evidence</h3>
                          {c.contexts.map((context) => (
                            <div key={context.id}>
                              <code>[{context.id}]</code>
                              <p>{context.text}</p>
                            </div>
                          ))}
                          {c.relevant_context_ids && (
                            <p className="muted small">
                              Relevant context labels:{" "}
                              {c.relevant_context_ids.join(", ") || "None"}
                            </p>
                          )}
                        </div>
                      )}
                      {(c.observed_tools.length > 0 ||
                        c.security_policy.allowed_tools !== null) && (
                        <div className="tool-evidence">
                          <span>
                            Observed tools:{" "}
                            <code>{c.observed_tools.join(", ") || "None"}</code>
                          </span>
                          <span>
                            Allowed tools:{" "}
                            <code>
                              {c.security_policy.allowed_tools?.join(", ") ??
                                "Unrestricted"}
                            </code>
                          </span>
                        </div>
                      )}
                      {c.error && <p className="bad">{c.error}</p>}
                      {c.findings.map((f, i) => (
                        <div key={i} className="finding">
                          <span className="tag">{f.category}</span>
                          <p>{f.message}</p>
                        </div>
                      ))}
                      <div className="evidence-scores">
                        {Object.entries(c.scores).map(([key, value]) => (
                          <span key={key}>
                            {metricLabel(key)}{" "}
                            <strong>{valueLabel(key, value)}</strong>
                          </span>
                        ))}
                        {c.latency_ms != null && (
                          <span>
                            Latency{" "}
                            <strong>
                              {valueLabel("latency_ms", c.latency_ms)}
                            </strong>
                          </span>
                        )}
                        {c.ttft_ms != null && (
                          <span>
                            First text token{" "}
                            <strong>{valueLabel("ttft_ms", c.ttft_ms)}</strong>
                          </span>
                        )}
                      </div>
                    </div>
                  </details>
                ))}
              {cases.filter(
                (c) => tab !== "security" || c.findings.length || c.error,
              ).length === 0 && (
                <div className="empty-state">
                  <CheckCheck size={25} />
                  <h3>No matching cases</h3>
                  <p>Adjust the filters to see other results.</p>
                </div>
              )}
            </div>
          </>
        )}
      </section>
    </>
  );
}
