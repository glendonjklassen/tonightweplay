use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::model::GameFields;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Request {
    Catalog { chosen: String, device: String },
    Themes,
    Theme { choice: String, system_dark: bool },
    Vocab { lang: String },
    Shelf { filter: Filter },
    Game { id: String },
    Images,
    SaveGame { id: String, fields: GameFields, now: i64 },
    DeleteGame { id: String, now: i64 },
    BuyGame { id: String, now: i64 },
    Wish { id: String, title: String, text: String, url: String, now: i64 },
    LogPlay { id: String, game_id: String, now: i64 },
    DeletePlay { id: String, now: i64 },
    Tonight { ask: Ask },
    Export,
    Restore { doc: String, mode: String },
    QrCode { text: String },
    ShareImage { image: String },
    ShareStore { stored: String, incoming: String, now: i64 },
    SharePlan { remote: String },
    ShareMerge { remote: String, images: BTreeMap<String, String>, have: Vec<String> },
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase", default)]
pub struct Filter {
    pub query: String,
    pub status: String,
    pub style: String,
    pub without_styles: Vec<String>,
    pub liking: String,
    pub occasion: String,
    pub players: u8,
    pub minutes: u16,
    pub for_sale: bool,
    pub sort: String,
    pub now: i64,
    pub seed: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase", default)]
pub struct Ask {
    pub players: u8,
    pub minutes: u16,
    pub occasion: String,
    pub now: i64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WireLanguage {
    pub code: String,
    pub endonym: String,
    pub rtl: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub lang: String,
    pub rtl: bool,
    pub strings: BTreeMap<String, String>,
    pub languages: Vec<WireLanguage>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WireTheme {
    pub token: String,
    pub dark: bool,
    pub colours: BTreeMap<String, String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ThemeList {
    pub system: String,
    pub themes: Vec<WireTheme>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WireTerm {
    pub token: String,
    pub label: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Vocab {
    pub format: String,
    pub statuses: Vec<WireTerm>,
    pub styles: Vec<WireTerm>,
    pub likings: Vec<WireTerm>,
    pub occasions: Vec<WireTerm>,
    pub sorts: Vec<WireTerm>,
    pub reasons: Vec<WireTerm>,
    pub classes: Vec<WireTerm>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WireGame {
    pub id: String,
    pub fields: GameFields,
    pub plays: u32,
    pub last_played: i64,
    pub wished: bool,
    pub added: i64,
    pub edited: i64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WirePlay {
    pub id: String,
    pub game_id: String,
    pub at: i64,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Facet {
    pub name: String,
    pub count: u32,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ShelfRow {
    pub game: WireGame,
    pub reasons: Vec<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct StyleCount {
    pub token: String,
    pub count: u32,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ShelfView {
    pub rows: Vec<ShelfRow>,
    pub listed: u32,
    pub total: u32,
    pub plays: u32,
    pub styles: Vec<StyleCount>,
    pub subcategories: Vec<Facet>,
    pub spread: Spread,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SpreadGame {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SpreadCell {
    pub count: u32,
    pub games: Vec<SpreadGame>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SpreadRow {
    pub players: u8,
    pub more: bool,
    pub cells: Vec<SpreadCell>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Spread {
    pub rows: Vec<SpreadRow>,
    pub unplaced: u32,
    pub untimed: u32,
    pub short_minutes: u16,
    pub places: u8,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct GameDetail {
    pub game: WireGame,
    pub plays: Vec<WirePlay>,
    pub link: String,
    pub site: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Images {
    pub images: BTreeMap<String, String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Saved {
    pub id: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Pick {
    pub game: WireGame,
    pub score: i32,
    pub reasons: Vec<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Tonight {
    pub picks: Vec<Pick>,
    pub owned: u32,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Exported {
    pub doc: String,
    pub games: u32,
    pub plays: u32,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Restored {
    pub games_added: u32,
    pub games_updated: u32,
    pub games_removed: u32,
    pub plays_added: u32,
    pub plays_updated: u32,
    pub plays_removed: u32,
    pub games: u32,
    pub plays: u32,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct QrPicture {
    pub size: u32,
    pub quiet: u32,
    pub path: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Wished {
    pub id: String,
    pub name: String,
    pub added: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Tagged {
    pub tag: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct TaggedImage {
    pub tag: String,
    pub image: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Stored {
    pub doc: String,
    pub changed: bool,
    pub tags: Vec<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SharePlan {
    pub fetch: Vec<String>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct ShareMerged {
    pub changed: bool,
    pub ahead: bool,
    pub doc: String,
    pub upload: Vec<TaggedImage>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct WireError {
    pub code: String,
    pub field: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(untagged)]
pub enum Answer {
    Catalog(Catalog),
    Themes(ThemeList),
    Theme(WireTheme),
    Vocab(Vocab),
    Shelf(ShelfView),
    Game(GameDetail),
    Images(Images),
    Saved(Saved),
    Tonight(Tonight),
    Exported(Exported),
    Restored(Restored),
    QrPicture(QrPicture),
    Wished(Wished),
    Tagged(Tagged),
    Stored(Stored),
    SharePlan(SharePlan),
    ShareMerged(ShareMerged),
}
