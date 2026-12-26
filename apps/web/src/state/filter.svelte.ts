import type { Ask, Filter } from "../engine/wire.generated";

const NO_FILTER: Filter = { query: "", status: "", style: "", liking: "", occasion: "", players: 0, forSale: false, sort: "name" };

export const shelfFilter = $state<Filter>({ ...NO_FILTER });

export function filtering(): boolean {
  return (Object.keys(NO_FILTER) as (keyof Filter)[]).some((key) => key !== "sort" && shelfFilter[key] !== NO_FILTER[key]);
}

export function clearFilter(): void {
  Object.assign(shelfFilter, NO_FILTER, { sort: shelfFilter.sort });
}

export const tonightAsk = $state<Ask>({ players: 2, minutes: 0, occasion: "", now: 0 });
