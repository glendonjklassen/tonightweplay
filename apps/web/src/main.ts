import { mount } from "svelte";
import "./app.css";
import App from "./App.svelte";
import english from "../../../crates/core/src/i18n/en.json";
import { setCatalog } from "./kit/i18n.svelte";
import { repaint } from "./kit/theme";
import { PALETTE_KEY } from "./state/session.svelte";

repaint(PALETTE_KEY);
setCatalog({ lang: "en", strings: english });

const app = mount(App, { target: document.getElementById("app")! });

if ("serviceWorker" in navigator && import.meta.env.PROD) {
  addEventListener("load", () => void navigator.serviceWorker.register("./sw.js"));
}

export default app;
