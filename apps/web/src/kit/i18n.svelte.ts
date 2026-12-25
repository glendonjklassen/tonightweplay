export type Arg = string | number | null | undefined;
export type Strings = Record<string, string | undefined>;

export interface CatalogLike {
  lang: string;
  rtl?: boolean;
  strings: Strings;
}

let strings = $state.raw<Strings>({});
let code = $state("en");

export function setCatalog(catalog: CatalogLike): void {
  strings = catalog.strings;
  code = catalog.lang;
  document.documentElement.lang = code;
  document.documentElement.dir = catalog.rtl ? "rtl" : "ltr";
}

export function lang(): string {
  return code;
}

export function has(id: string): boolean {
  return strings[id] !== undefined;
}

export function fill(template: string, args?: Record<string, Arg>): string {
  if (!template.includes("{")) return template;
  return template.replace(/\{(\w+)\}/g, (whole, name) => {
    const value = args?.[name];
    return value === undefined || value === null ? whole : String(value);
  });
}

export function t(id: string, args?: Record<string, Arg>): string {
  const template = strings[id];
  return template === undefined ? id : fill(template, args);
}

export function plural(stem: string, n: number, args?: Record<string, Arg>): string {
  return t(`${stem}.${n === 1 ? "one" : "other"}`, { n, ...args });
}
