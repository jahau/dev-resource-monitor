import { defineConfig } from "@playwright/test";

// The browser tests use the installed Chrome and the demo build, which has made-up data.
export default defineConfig({
  testDir: "tests/browser",
  testMatch: "app.spec.ts",
  workers: 2,
  use: { channel: "chrome", baseURL: "http://127.0.0.1:1432", viewport: { width: 1200, height: 1000 } },
  webServer: { command: "npx vite preview --mode demo --outDir dist-demo --port 1432 --strictPort --host 127.0.0.1", url: "http://127.0.0.1:1432", reuseExistingServer: false },
});
