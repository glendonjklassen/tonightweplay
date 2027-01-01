import { t } from "../kit/i18n.svelte";
import { newId } from "../lib/format";
import type { Shared } from "../lib/route.svelte";
import { session, wordFault } from "./session.svelte";

const FRESH_MS = 2000;

export const latest = $state({ id: "" });

let fading = 0;

function mark(id: string): void {
  latest.id = id;
  clearTimeout(fading);
  fading = window.setTimeout(() => (latest.id = ""), FRESH_MS);
}

export function wish(shared: Shared): string {
  if (session.viewing) return t("view.banner");
  try {
    const wished = session.write({ op: "wish", id: newId(), ...shared, now: Date.now() });
    mark(wished.id);
    session.say(t(wished.added ? "wishlist.link.added" : "wishlist.link.there", { name: wished.name }));
    return "";
  } catch (error) {
    return wordFault(error);
  }
}
