import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "./tests/browser",
  fullyParallel: false,
  workers: 1,
  timeout: 30000,
  use: {
    baseURL: "http://127.0.0.1:1420",
    browserName: "chromium",
    ...(process.env.SENTINEL_USE_CHROME ? { channel: "chrome" } : {}),
    trace: "retain-on-failure",
  },
  webServer: [
    {
      command:
        "node scripts/cargo.mjs run -p sentinel-cli -- --db .local/browser-test.db serve",
      url: "http://127.0.0.1:8787/api/health",
      reuseExistingServer: !process.env.CI,
      timeout: 180000,
    },
    {
      command: "npm run dev",
      url: "http://127.0.0.1:1420",
      reuseExistingServer: !process.env.CI,
      timeout: 30000,
    },
  ],
});
