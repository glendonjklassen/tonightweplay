import type { GameFields, WireTerm } from "../engine/wire.generated";
import { lang, plural, t } from "../kit/i18n.svelte";

export function label(terms: WireTerm[], token: string): string {
  return terms.find((term) => term.token === token)?.label ?? token;
}

function range(low: number, high: number): string {
  return low === high ? String(low) : `${low}–${high}`;
}

export function playersText(fields: GameFields): string {
  if (!fields.maxPlayers) return "";
  return plural("game.players", fields.maxPlayers, { range: range(fields.minPlayers, fields.maxPlayers) });
}

export function minutesText(fields: GameFields): string {
  if (!fields.maxMinutes) return "";
  return t("game.minutes", { range: range(fields.minMinutes, fields.maxMinutes) });
}

export function ratingText(fields: GameFields): string {
  if (!fields.bggRating) return "";
  return t("game.bggRating", { n: fields.bggRating.toFixed(1) });
}

export function today(): string {
  const now = new Date();
  const pad = (n: number): string => String(n).padStart(2, "0");
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

export function dayText(day: string): string {
  const date = new Date(`${day}T00:00`);
  if (Number.isNaN(date.getTime())) return day;
  return date.toLocaleDateString(lang(), { year: "numeric", month: "short", day: "numeric" });
}

export function stampText(at: number): string {
  return new Date(at).toLocaleDateString(lang(), { year: "numeric", month: "short", day: "numeric" });
}

export function timeText(at: number): string {
  return new Date(at).toLocaleTimeString(lang(), { hour: "numeric", minute: "2-digit" });
}

export function newId(): string {
  return crypto.randomUUID();
}
