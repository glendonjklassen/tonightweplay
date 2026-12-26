export type Route =
  | { screen: "shelf" }
  | { screen: "gaps" }
  | { screen: "settings" }
  | { screen: "new" }
  | { screen: "game"; id: string }
  | { screen: "edit"; id: string }
  | { screen: "join"; id: string };

function parse(hash: string): Route {
  const [head = "", id = ""] = hash
    .replace(/^#\/?/, "")
    .split("/")
    .map((part) => decodeURIComponent(part));
  if (head === "gaps" || head === "settings" || head === "new") return { screen: head };
  if ((head === "game" || head === "edit" || head === "join") && id) return { screen: head, id };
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
