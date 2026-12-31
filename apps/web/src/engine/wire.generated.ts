export type Ask = { players: number, minutes: number, occasion: string, now: number, };

export type Catalog = { lang: string, rtl: boolean, strings: { [key in string]: string }, languages: Array<WireLanguage>, };

export type Exported = { doc: string, games: number, plays: number, };

export type Facet = { name: string, count: number, };

export type Filter = { query: string, status: string, style: string, withoutStyles: Array<string>, liking: string, occasion: string, players: number, minutes: number, forSale: boolean, sort: string, now: number, seed: number, };

export type GameDetail = { game: WireGame, plays: Array<WirePlay>, link: string, site: string, };

export type GameFields = { name: string, status: string, minPlayers: number, maxPlayers: number, bestPlayers: Array<number>, badPlayers: Array<number>, minMinutes: number, maxMinutes: number, weight: number, style: string, cooperative: boolean, subcategories: Array<string>, liking: string, occasions: Array<string>, playsBefore: number, forSale: boolean, bggRating: number, link: string, };

export type Images = { images: { [key in string]: string }, };

export type Pick = { game: WireGame, score: number, reasons: Array<string>, };

export type QrPicture = { size: number, quiet: number, path: string, };

export type Request = { "op": "catalog", chosen: string, device: string, } | { "op": "themes" } | { "op": "theme", choice: string, systemDark: boolean, } | { "op": "vocab", lang: string, } | { "op": "shelf", filter: Filter, } | { "op": "game", id: string, } | { "op": "images" } | { "op": "saveGame", id: string, fields: GameFields, now: number, } | { "op": "deleteGame", id: string, now: number, } | { "op": "buyGame", id: string, now: number, } | { "op": "wish", id: string, title: string, text: string, url: string, now: number, } | { "op": "logPlay", id: string, gameId: string, now: number, } | { "op": "deletePlay", id: string, now: number, } | { "op": "tonight", ask: Ask, } | { "op": "export" } | { "op": "restore", doc: string, mode: string, } | { "op": "qrCode", text: string, } | { "op": "shareImage", image: string, } | { "op": "shareStore", stored: string, incoming: string, now: number, } | { "op": "sharePlan", remote: string, } | { "op": "shareMerge", remote: string, images: { [key in string]: string }, have: Array<string>, };

export type Restored = { gamesAdded: number, gamesUpdated: number, gamesRemoved: number, playsAdded: number, playsUpdated: number, playsRemoved: number, games: number, plays: number, };

export type Saved = { id: string, };

export type ShareMerged = { changed: boolean, ahead: boolean, doc: string, upload: Array<TaggedImage>, };

export type SharePlan = { fetch: Array<string>, };

export type ShelfRow = { game: WireGame, reasons: Array<string>, };

export type ShelfView = { rows: Array<ShelfRow>, listed: number, total: number, plays: number, styles: Array<StyleCount>, subcategories: Array<Facet>, spread: Spread, };

export type Spread = { rows: Array<SpreadRow>, unplaced: number, untimed: number, shortMinutes: number, places: number, };

export type SpreadCell = { count: number, games: Array<SpreadGame>, };

export type SpreadGame = { id: string, name: string, };

export type SpreadRow = { players: number, more: boolean, cells: Array<SpreadCell>, };

export type Stored = { doc: string, changed: boolean, tags: Array<string>, };

export type StyleCount = { token: string, count: number, };

export type Tagged = { tag: string, };

export type TaggedImage = { tag: string, image: string, };

export type ThemeList = { system: string, themes: Array<WireTheme>, };

export type Tonight = { picks: Array<Pick>, owned: number, };

export type Vocab = { format: string, statuses: Array<WireTerm>, styles: Array<WireTerm>, likings: Array<WireTerm>, occasions: Array<WireTerm>, sorts: Array<WireTerm>, reasons: Array<WireTerm>, classes: Array<WireTerm>, };

export type WireError = { code: string, field: string, };

export type WireGame = { id: string, fields: GameFields, plays: number, lastPlayed: number, wished: boolean, added: number, edited: number, };

export type WireLanguage = { code: string, endonym: string, rtl: boolean, };

export type WirePlay = { id: string, gameId: string, at: number, };

export type WireTerm = { token: string, label: string, };

export type WireTheme = { token: string, dark: boolean, colours: { [key in string]: string }, };

export type Wished = { id: string, name: string, added: boolean, };
