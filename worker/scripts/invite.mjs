#!/usr/bin/env node
const url = (process.env.TONIGHT_URL ?? "").replace(/\/$/, "");
const key = process.env.TONIGHT_ADMIN_KEY ?? "";
const [action = "", invite = ""] = process.argv.slice(2);

if (!url || !key) {
  console.error("Set TONIGHT_URL to the worker's address and TONIGHT_ADMIN_KEY to the admin key.");
  process.exit(1);
}

async function call(method, path) {
  const response = await fetch(`${url}${path}`, { method, headers: { Authorization: `Bearer ${key}` } });
  const answer = await response.json();
  if (!response.ok) {
    console.error(`${response.status} ${JSON.stringify(answer)}`);
    process.exit(1);
  }
  return answer;
}

const ACTIONS = {
  async new() {
    console.log((await call("POST", "/invites")).invite);
  },
  async list() {
    console.table((await call("GET", "/invites")).invites);
  },
  async remove() {
    for (let done = false; !done; ) ({ done } = await call("DELETE", `/invites/${encodeURIComponent(invite)}`));
    console.log("removed");
  },
};

const run = ACTIONS[action];
if (!run || (action === "remove" && !invite)) {
  console.error("Usage: npm run invite -- new | list | remove <invite>");
  process.exit(1);
}
await run();
