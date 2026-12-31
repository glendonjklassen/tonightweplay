import { t } from "../kit/i18n.svelte";
import { newId } from "../lib/format";
import type { Shared } from "../lib/route.svelte";
import { session, wordFault } from "./session.svelte";

export function wish(shared: Shared): string {
  if (session.viewing) return t("view.banner");
  try {
    const wished = session.write({ op: "wish", id: newId(), ...shared, now: Date.now() });
    session.say(t(wished.added ? "wishlist.link.added" : "wishlist.link.there", { name: wished.name }));
    return "";
  } catch (error) {
    return wordFault(error);
  }
}
