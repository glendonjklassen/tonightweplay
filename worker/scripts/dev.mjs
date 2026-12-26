#!/usr/bin/env node
import { spawn } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

export const LOCAL_ADMIN_KEY = "local-admin-key-for-tests-only-0000";
export const LOCAL_PORT = "8787";

const worker = join(dirname(fileURLToPath(import.meta.url)), "..");
const state = mkdtempSync(join(tmpdir(), "tonightweplay-worker-"));

spawn(
  "npx",
  ["wrangler", "dev", "--ip", "127.0.0.1", "--port", LOCAL_PORT, "--persist-to", state, "--var", `ADMIN_KEY:${LOCAL_ADMIN_KEY}`],
  { cwd: worker, stdio: "inherit", env: { ...process.env, WRANGLER_HIDE_BANNER: "true" } },
).on("exit", (code) => process.exit(code ?? 1));
