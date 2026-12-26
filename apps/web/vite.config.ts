import { readdirSync, readFileSync } from "node:fs";
import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

const BUILD_ID = Date.now().toString(36);
const VERSION: string = JSON.parse(readFileSync(new URL("./package.json", import.meta.url), "utf8")).version;
const PUBLIC_FILES = readdirSync(new URL("./public", import.meta.url)).filter((name) => name !== "sw.js");

export default defineConfig({
  base: "./",
  define: {
    __BUILD_ID__: JSON.stringify(BUILD_ID),
    __APP_VERSION__: JSON.stringify(VERSION),
    __SHARE_URL__: JSON.stringify(process.env.SHARE_URL ?? ""),
  },
  plugins: [
    svelte(),
    {
      name: "tonight-shell-manifest",
      generateBundle(_options, bundle) {
        const emitted = Object.keys(bundle).filter((name) => name !== "index.html");
        this.emitFile({
          type: "asset",
          fileName: "shell-manifest.json",
          source: JSON.stringify({ buildId: BUILD_ID, files: ["index.html", ...emitted, ...PUBLIC_FILES].sort() }, null, 2),
        });
      },
    },
  ],
  server: {
    fs: { allow: ["../.."] },
  },
  build: {
    target: "es2022",
  },
});
