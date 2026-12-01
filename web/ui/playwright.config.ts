import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
  testMatch: "**/*.pw.ts",
  outputDir: "../../.cache/web-journeys/results",
  reporter: [
    ["line"],
    ["html", { outputFolder: "../../.cache/web-journeys/report", open: "never" }],
  ],
  forbidOnly: !!process.env.CI,
  retries: 0,
  workers: 1,
  timeout: 45_000,
  use: {
    browserName: "chromium",
    headless: true,
    locale: "en-US",
    viewport: { width: 1440, height: 900 },
    trace: "retain-on-failure",
  },
});
