export const metricLabel = (value: string) =>
  ({
    relevance: "Relevance",
    faithfulness: "Faithfulness",
    hallucination: "Hallucination proxy",
    retrieval_precision: "Retrieval precision",
    retrieval_recall: "Retrieval recall",
    citation_coverage: "Citation coverage",
    security: "Security pass rate",
    judge_relevance: "Judge relevance",
    judge_faithfulness: "Judge faithfulness",
    p50_latency_ms: "p50 latency",
    p95_latency_ms: "p95 latency",
    p99_latency_ms: "p99 latency",
    throughput_rps: "Throughput",
    error_rate: "Error rate",
  })[value] ?? value.replaceAll("_", " ");
export const qualityMetric = (metric: string) =>
  ![
    "p50_latency_ms",
    "p95_latency_ms",
    "p99_latency_ms",
    "throughput_rps",
    "error_rate",
  ].includes(metric);
export function valueLabel(
  metric: string,
  value: number | null | undefined,
): string {
  if (value == null || !Number.isFinite(value)) return "—";
  if (metric.endsWith("_ms"))
    return `${value.toLocaleString(undefined, { maximumFractionDigits: 0 })} ms`;
  if (metric === "throughput_rps") return `${value.toFixed(2)} req/s`;
  return `${(value * 100).toFixed(0)}%`;
}
export const dateLabel = (date: string) =>
  new Date(date).toLocaleString(undefined, {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
export const errorMessage = (error: unknown) =>
  error instanceof Error ? error.message : String(error);
