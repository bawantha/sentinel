import { afterEach, describe, expect, it, vi } from "vitest";
import { api } from "./api";

vi.mock("@tauri-apps/api/core", () => ({
  isTauri: () => false,
  invoke: vi.fn(),
}));
afterEach(() => vi.unstubAllGlobals());

describe("browser API failures", () => {
  it("replaces proxy HTML errors with an actionable connection message", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        new Response("<!doctype html><h1>Proxy error</h1>", {
          status: 502,
          headers: { "content-type": "text/html" },
        }),
      ),
    );
    await expect(api.runs()).rejects.toThrow("Sentinel API returned HTTP 502");
  });
  it("preserves structured configuration errors", async () => {
    vi.stubGlobal(
      "fetch",
      vi
        .fn()
        .mockResolvedValue(
          Response.json(
            {
              error:
                "Invalid configuration: concurrency must be between 1 and 256",
            },
            { status: 400 },
          ),
        ),
    );
    await expect(api.runs()).rejects.toThrow(
      "concurrency must be between 1 and 256",
    );
  });
  it("does not display arbitrary objects from an unexpected error payload", async () => {
    vi.stubGlobal(
      "fetch",
      vi
        .fn()
        .mockResolvedValue(
          Response.json(
            { error: { upstream: "private diagnostic" } },
            { status: 500 },
          ),
        ),
    );
    await expect(api.runs()).rejects.toThrow("Sentinel API returned HTTP 500");
  });
  it("explains a successful HTTP response that is not API JSON", async () => {
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(new Response("<!doctype html>")),
    );
    await expect(api.runs()).rejects.toThrow(
      "Sentinel API returned an invalid response",
    );
  });
});
