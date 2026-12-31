use crate::link::SITE_TOKENS;

pub struct Liking {
    pub token: &'static str,
    pub score: Option<i32>,
    pub weight: u32,
}

pub const DEFAULT_STATUS: &str = "owned";

pub const WISHLIST_STATUS: &str = "wishlist";

pub const STATUSES: &[&str] = &[DEFAULT_STATUS, WISHLIST_STATUS, "gone"];

pub const STYLES: &[&str] = &[
    "euro",
    "thematic",
    "abstract",
    "family",
    "party",
    "card",
    "deduction",
    "dexterity",
    "word",
    "war",
    "dice",
    "luck",
    "other",
];

pub const NO_STYLE: &str = "";

pub const UNRATED_SCORE: i32 = 10;

pub const LIKINGS: &[Liking] = &[
    Liking { token: "love", score: Some(30), weight: 400 },
    Liking { token: "like", score: Some(20), weight: 200 },
    Liking { token: "ok", score: Some(10), weight: 100 },
    Liking { token: "mixed", score: Some(0), weight: 40 },
    Liking { token: "dislike", score: None, weight: 0 },
];

pub const LIKING_TOKENS: &[&str] = &["love", "like", "ok", "mixed", "dislike"];

pub const UNRATED_WEIGHT: u32 = 50;

pub const OCCASIONS: &[&str] = &["filler", "main", "pair", "party", "newcomers", "kids", "weeknight"];

pub const OCCASION_PAIR: &str = "pair";
pub const SHORT_MINUTES: u16 = 30;

pub struct Class {
    pub token: &'static str,
    pub occasion: &'static str,
    pub longest: u16,
}

pub const CLASSES: &[Class] = &[
    Class { token: "casual", occasion: "filler", longest: SHORT_MINUTES },
    Class { token: "main", occasion: "main", longest: u16::MAX },
];

pub const CLASS_TOKENS: &[&str] = &["casual", "main"];

pub const SORT_FIT: &str = "fit";
pub const SORT_RATING: &str = "rating";
pub const SORTS: &[&str] = &[SORT_RATING, SORT_FIT, "name", "liking", "plays", "stale", "added"];

pub const HIGHEST_RATING: f32 = 10.0;
pub const RATING_STEPS: f32 = 10.0;

pub const REASON_OCCASION: &str = "occasion";
pub const REASON_BEST: &str = "best";
pub const REASON_STALE: &str = "stale";
pub const REASON_NEW: &str = "new";

pub const REASONS: &[&str] = &[REASON_OCCASION, REASON_BEST, "love", "like", REASON_STALE, REASON_NEW];

pub struct Group {
    pub name: &'static str,
    pub tokens: &'static [&'static str],
}

pub const GROUPS: &[Group] = &[
    Group { name: "status", tokens: STATUSES },
    Group { name: "style", tokens: STYLES },
    Group { name: "liking", tokens: LIKING_TOKENS },
    Group { name: "occasion", tokens: OCCASIONS },
    Group { name: "sort", tokens: SORTS },
    Group { name: "reason", tokens: REASONS },
    Group { name: "class", tokens: CLASS_TOKENS },
    Group { name: "site", tokens: SITE_TOKENS },
];

pub const RESTORE_MERGE: &str = "merge";
pub const RESTORE_REPLACE: &str = "replace";

pub fn known(table: &[&str], token: &str) -> bool {
    table.contains(&token)
}

pub fn liking(token: &str) -> Option<&'static Liking> {
    LIKINGS.iter().find(|l| l.token == token)
}

pub fn liking_score(token: &str) -> Option<i32> {
    match liking(token) {
        Some(found) => found.score,
        None => Some(UNRATED_SCORE),
    }
}
