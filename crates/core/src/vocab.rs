pub struct Liking {
    pub token: &'static str,
    pub score: Option<i32>,
}

pub const DEFAULT_STATUS: &str = "owned";

pub const STATUSES: &[&str] = &["owned", "wishlist", "gone"];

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

pub const UNRATED_SCORE: i32 = 10;

pub const LIKINGS: &[Liking] = &[
    Liking { token: "love", score: Some(30) },
    Liking { token: "like", score: Some(20) },
    Liking { token: "mixed", score: Some(0) },
    Liking { token: "dislike", score: None },
];

pub const LIKING_TOKENS: &[&str] = &["love", "like", "mixed", "dislike"];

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

pub struct Medal {
    pub token: &'static str,
    pub least: u32,
}

pub const MEDALS: &[Medal] = &[
    Medal { token: "none", least: 0 },
    Medal { token: "bronze", least: 1 },
    Medal { token: "silver", least: 3 },
    Medal { token: "gold", least: 5 },
];

pub const MEDAL_TOKENS: &[&str] = &["none", "bronze", "silver", "gold"];

pub fn medal(count: u32) -> &'static str {
    MEDALS.iter().rev().find(|medal| count >= medal.least).map_or("", |medal| medal.token)
}

pub const SORTS: &[&str] = &["name", "liking", "plays", "stale", "added"];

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
    Group { name: "medal", tokens: MEDAL_TOKENS },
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
