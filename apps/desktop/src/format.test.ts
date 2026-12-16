import { describe, expect, it } from "vitest";
import { metricLabel, qualityMetric, valueLabel } from "./format";
describe("report presentation", () => {
  it("distinguishes unavailable measurements from zero", () => {
    expect(valueLabel("p95_latency_ms", null)).toBe("—");
    expect(valueLabel("security", 0)).toBe("0%");
    expect(valueLabel("relevance", Number.NaN)).toBe("—");
  });
  it("preserves metric units", () => {
    expect(valueLabel("p95_latency_ms", 142)).toBe("142 ms");
    expect(valueLabel("throughput_rps", 2)).toBe("2.00 req/s");
    expect(qualityMetric("p95_latency_ms")).toBe(false);
    expect(metricLabel("hallucination")).toBe("Hallucination proxy");
  });
});
