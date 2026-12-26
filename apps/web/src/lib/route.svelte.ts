export type Route =
  | { screen: "shelf" }
  | { screen: "tonight" }
  | { screen: "medals" }
  | { screen: "settings" }
  | { screen: "new" }
  | { screen: "game"; id: string }
  | { screen: "edit"; id: string };

function parse(hash: string): Route {
  const [head = "", id = ""] = hash
    .replace(/^#\/?/, "")
    .split("/")
    .map((part) => decodeURIComponent(part));
  if (head === "tonight" || head === "medals" || head === "settings" || head === "new") return { screen: head };
  if ((head === "game" || head === "edit") && id) return { screen: head, id };
  return { screen: "shelf" };
}

class Router {
  at = $state.raw<Route>(parse(location.hash));

  constructor() {
    addEventListener("hashchange", () => {
      this.at = parse(location.hash);
      scrollTo(0, 0);
    });
  }
}

export const router = new Router();

export function go(path: string): void {
  location.hash = path;
}
