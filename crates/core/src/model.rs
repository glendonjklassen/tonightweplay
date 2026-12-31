use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const FORMAT: &str = "tonightweplay-shelf-v1";
pub const IMAGE_PREFIX: &str = "data:image/";
pub const RETIRED_GAME_KEYS: &[&str] = &["themes", "notes"];

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase", default)]
pub struct GameFields {
    pub name: String,
    pub status: String,
    pub min_players: u8,
    pub max_players: u8,
    pub best_players: Vec<u8>,
    pub bad_players: Vec<u8>,
    pub min_minutes: u16,
    pub max_minutes: u16,
    pub weight: u8,
    pub style: String,
    pub cooperative: bool,
    pub subcategories: Vec<String>,
    pub liking: String,
    pub occasions: Vec<String>,
    pub plays_before: u32,
    pub for_sale: bool,
    pub bgg_rating: f32,
    pub link: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    #[serde(flatten)]
    pub fields: GameFields,
    #[serde(default)]
    pub added: i64,
    #[serde(default)]
    pub edited: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub image: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Play {
    pub id: String,
    #[serde(default)]
    pub game_id: String,
    #[serde(default)]
    pub at: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Tombstone {
    pub id: String,
    #[serde(default)]
    pub deleted: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Shelf {
    pub format: String,
    #[serde(default)]
    pub games: Vec<Game>,
    #[serde(default)]
    pub plays: Vec<Play>,
    #[serde(default)]
    pub tombstones: Vec<Tombstone>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Shelf {
    pub fn empty() -> Shelf {
        Shelf { format: FORMAT.to_string(), ..Shelf::default() }
    }

    pub fn parse(bytes: &[u8]) -> Option<Shelf> {
        if bytes.iter().all(u8::is_ascii_whitespace) {
            return Some(Shelf::empty());
        }
        let mut shelf: Shelf = serde_json::from_slice(bytes).ok()?;
        for game in &mut shelf.games {
            game.extra.retain(|key, _| !RETIRED_GAME_KEYS.contains(&key.as_str()));
        }
        (shelf.format == FORMAT).then_some(shelf)
    }
}

pub trait Record {
    fn id(&self) -> &str;
    fn edited(&self) -> i64;
}

impl Record for Game {
    fn id(&self) -> &str {
        &self.id
    }
    fn edited(&self) -> i64 {
        self.edited
    }
}

impl Record for Play {
    fn id(&self) -> &str {
        &self.id
    }
    fn edited(&self) -> i64 {
        self.at
    }
}
