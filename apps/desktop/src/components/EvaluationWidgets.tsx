import type { RunReport } from "../types";
import { metricLabel, qualityMetric, valueLabel } from "../format";
import { Check, Gauge, GitCompareArrows, X } from "lucide-react";

export function Status({ status }: { status: string }) {
  return (
    <span className={`status ${status}`}>
      <span />
      {status.charAt(0).toUpperCase() + status.slice(1)}
    </span>
  );
}

export function ScoreBars({ scores }: { scores: Record<string, number> }) {
  const entries = Object.entries(scores).filter(([key]) => qualityMetric(key));
  return (
    <div className="score-bars">
      {entries.map(([key, value]) => (
        <div className="score-row" key={key}>
          <span>{metricLabel(key)}</span>
          <div
            className="score-track"
            role="meter"
            aria-label={metricLabel(key)}
            aria-valuenow={Math.round(value * 100)}
            aria-valuemin={0}
            aria-valuemax={100}
          >
            <div
              style={{ width: `${Math.max(0, Math.min(1, value)) * 100}%` }}
              className={key === "hallucination" ? "caution" : ""}
            />
          </div>
          <strong className="numeric">{valueLabel(key, value)}</strong>
        </div>
      ))}
      {!entries.length && <p className="muted">No quality scores available.</p>}
    </div>
  );
}

export function GateList({
  report,
  compact = false,
}: {
  report: RunReport;
  compact?: boolean;
}) {
  return (
    <div className="gate-list">
      {report.gates.map((gate) => (
        <div className="gate-row" key={gate.metric}>
          <span className={gate.passed ? "good" : "bad"}>
            {gate.passed ? <Check size={15} /> : <X size={15} />}
          </span>
          <span>
            {metricLabel(gate.metric)}
            <small>
              {gate.min != null ? `≥ ${valueLabel(gate.metric, gate.min)}` : ""}
              {gate.min != null && gate.max != null ? " · " : ""}
              {gate.max != null ? `≤ ${valueLabel(gate.metric, gate.max)}` : ""}
            </small>
          </span>
          <strong className={gate.passed ? "good numeric" : "bad numeric"}>
            <span className="sr-only">
              {gate.passed ? "Passed: " : "Failed: "}
            </span>
            {valueLabel(gate.metric, gate.value)}
          </strong>
        </div>
      ))}
      {!report.gates.length && (
        <p className="muted">No gates configured for this run.</p>
      )}
      {!compact && report.regressions.length > 0 && (
        <>
          <h3 className="subheading">Regression comparison</h3>
          {report.regressions.map((r) => (
            <div className="gate-row" key={r.metric}>
              <GitCompareArrows size={16} />
              <span>
                {metricLabel(r.metric)}
                <small>
                  {valueLabel(r.metric, r.baseline)} →{" "}
                  {valueLabel(r.metric, r.current)}
                </small>
              </span>
              <span className={r.passed ? "good" : "bad"}>
                {r.passed ? "Within tolerance" : "Regression"}
              </span>
            </div>
          ))}
        </>
      )}
    </div>
  );
}

export function PerformanceView({ report }: { report: RunReport }) {
  const p = report.performance;
  return report.config.mode === "recorded" ? (
    <div className="inline-note">
      <Gauge size={20} />
      <div>
        <strong>Performance requires live requests</strong>
        <p>
          Recorded outputs have no measured latency, throughput or token usage.
          Create a live evaluation to benchmark a provider.
        </p>
      </div>
    </div>
  ) : (
    <>
      <div className="performance-grid">
        {[
          ["p50_latency_ms", p.p50_latency_ms],
          ["p95_latency_ms", p.p95_latency_ms],
          ["p99_latency_ms", p.p99_latency_ms],
          ["throughput_rps", p.throughput_rps],
        ].map(([key, value]) => (
          <div key={String(key)}>
            <span>{metricLabel(String(key))}</span>
            <strong>{valueLabel(String(key), value as number | null)}</strong>
          </div>
        ))}
      </div>
      <p className="muted small">
        {p.successful_requests} successful · {p.failed_requests} failed ·{" "}
        {p.total_tokens.toLocaleString()} reported tokens (
        {p.input_tokens.toLocaleString()} in /{" "}
        {p.output_tokens.toLocaleString()} out). Usage reported for{" "}
        {p.usage_reported_requests}/{report.cases.length} requests. Percentiles
        include successful requests only. Throughput includes end-to-end run
        time{report.config.judge ? ", including judge requests" : ""}.
      </p>
    </>
  );
}
