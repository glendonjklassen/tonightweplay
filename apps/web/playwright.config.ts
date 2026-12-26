import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
  timeout: 60_000,
  retries: process.env.CI ? 1 : 0,
  fullyParallel: true,
  use: {
    baseURL: "http://localhost:4317",
  },
  projects: [
    {
      name: "chromium",
      use: {
        browserName: "chromium",
        launchOptions: { executablePath: process.env.CHROMIUM_BIN || undefined },
      },
    },
  ],
  webServer: [
    {
      command: "npm run preview -- --port 4317 --strictPort",
      url: "http://localhost:4317",
      reuseExistingServer: !process.env.CI,
      timeout: 30_000,
    },
    {
      command: "npm --prefix ../../worker run dev",
      url: "http://127.0.0.1:8787/invites",
      reuseExistingServer: !process.env.CI,
      timeout: 60_000,
    },
  ],
});
