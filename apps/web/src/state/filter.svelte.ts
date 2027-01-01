import type { Filter } from "../engine/wire.generated";

export const NO_FILTER: Filter = {
  query: "",
  status: "",
  style: "",
  withoutStyles: [],
  liking: "",
  occasion: "",
  players: 0,
  minutes: 0,
  forSale: false,
  sort: "rating",
  now: 0,
  seed: 0,
};

export const EVERYTHING: Filter = { ...NO_FILTER, sort: "" };

export const WISHES: Filter = { ...NO_FILTER, status: "wishlist", sort: "added" };

export const shelfFilter = $state<Filter>({ ...NO_FILTER, withoutStyles: [] });

export function filtering(): boolean {
  return (Object.keys(NO_FILTER) as (keyof Filter)[]).some((key) => key !== "sort" && String(shelfFilter[key]) !== String(NO_FILTER[key]));
}

export function clearFilter(): void {
  Object.assign(shelfFilter, NO_FILTER, { withoutStyles: [], sort: shelfFilter.sort });
}
