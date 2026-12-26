#!/usr/bin/env node
import { execFileSync } from "node:child_process";
import { appendFileSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const worker = join(dirname(fileURLToPath(import.meta.url)), "..");
const NAMESPACE = "tonightweplay-shelves";
const GENERATED = "wrangler.deploy.json";

const origins = process.env.APP_ORIGINS ?? "";
if (!origins) {
  console.error("APP_ORIGINS is not set: the origins the app is served from, separated by commas.");
  process.exit(1);
}

function wrangler(...args) {
  return execFileSync("npx", ["wrangler", ...args], {
    cwd: worker,
    encoding: "utf8",
    stdio: ["ignore", "pipe", "inherit"],
    env: { ...process.env, WRANGLER_HIDE_BANNER: "true" },
  });
}

function namespaces() {
  const out = wrangler("kv", "namespace", "list");
  for (let at = out.indexOf("["); at >= 0; at = out.indexOf("[", at + 1)) {
    try {
      return JSON.parse(out.slice(at, out.lastIndexOf("]") + 1));
    } catch {
      continue;
    }
  }
  console.error("The KV namespaces could not be listed.");
  process.exit(1);
}

const titled = (all) => all.find((namespace) => namespace.title === NAMESPACE || namespace.title.endsWith(`-${NAMESPACE}`));

let namespace = titled(namespaces());
if (!namespace) {
  wrangler("kv", "namespace", "create", NAMESPACE);
  namespace = titled(namespaces());
}
if (!namespace) {
  console.error(`The KV namespace ${NAMESPACE} could not be created.`);
  process.exit(1);
}

const config = JSON.parse(readFileSync(join(worker, "wrangler.json"), "utf8"));
config.kv_namespaces = [{ binding: "SHELVES", id: namespace.id }];
config.vars = { ...config.vars, ALLOWED_ORIGINS: origins };
writeFileSync(join(worker, GENERATED), JSON.stringify(config, null, 2));

const out = wrangler("deploy", "--config", GENERATED);
console.log(out);
const url = out.match(/https:\/\/[^\s]+\.workers\.dev/)?.[0] ?? "";
if (!url) {
  console.error("The deploy did not print the worker's address.");
  process.exit(1);
}
if (process.env.GITHUB_OUTPUT) appendFileSync(process.env.GITHUB_OUTPUT, `url=${url}\n`);
