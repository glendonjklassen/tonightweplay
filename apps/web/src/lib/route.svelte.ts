export type Route =
  | { screen: "shelf" }
  | { screen: "settings" }
  | { screen: "wishlist" }
  | { screen: "new"; status: string }
  | { screen: "game"; id: string }
  | { screen: "edit"; id: string }
  | { screen: "join"; id: string }
  | { screen: "view"; id: string };

export type Shared = { title: string; text: string; url: string };

function arrive(): Shared | null {
  const query = new URLSearchParams(location.search);
  const shared = { title: query.get("title") ?? "", text: query.get("text") ?? "", url: query.get("url") ?? "" };
  if (!shared.title && !shared.text && !shared.url) return null;
  history.replaceState(null, "", `${location.pathname}#/new/wishlist`);
  return shared;
}

function parse(hash: string): Route {
  const [head = "", id = ""] = hash
    .replace(/^#\/?/, "")
    .split("/")
    .map((part) => decodeURIComponent(part));
  if (head === "settings" || head === "wishlist") return { screen: head };
  if (head === "new") return { screen: head, status: id };
  if ((head === "game" || head === "edit" || head === "join" || head === "view") && id) return { screen: head, id };
  return { screen: "shelf" };
}

class Router {
  #shared = arrive();
  at = $state.raw<Route>(parse(location.hash));

  constructor() {
    addEventListener("hashchange", () => {
      this.at = parse(location.hash);
      scrollTo(0, 0);
    });
  }

  takeShared(): Shared | null {
    const shared = this.#shared;
    this.#shared = null;
    return shared;
  }
}

export const router = new Router();

export function go(path: string): void {
  location.hash = path;
}
