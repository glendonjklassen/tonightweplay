use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use crate::link;
use crate::model::{Game, GameFields, Play, Shelf, IMAGE_PREFIX};
use crate::tonight::{fits_time, score};
use crate::vocab;
use crate::wire::{
    Ask, Facet, Filter, GameDetail, Images, ShelfRow, ShelfView, Spread, SpreadCell, SpreadGame, SpreadRow, StyleCount,
    WireGame, WirePlay,
};

pub struct Tally {
    pub plays: u32,
    pub last: i64,
}

pub fn tallies(shelf: &Shelf) -> BTreeMap<&str, Tally> {
    let mut out: BTreeMap<&str, Tally> = BTreeMap::new();
    for play in &shelf.plays {
        let tally = out.entry(play.game_id.as_str()).or_insert(Tally { plays: 0, last: 0 });
        tally.plays += 1;
        tally.last = tally.last.max(play.at);
    }
    out
}

pub fn wire_game(game: &Game, tally: Option<&Tally>) -> WireGame {
    WireGame {
        id: game.id.clone(),
        fields: game.fields.clone(),
        plays: game.fields.plays_before.saturating_add(tally.map_or(0, |t| t.plays)),
        last_played: tally.map_or(0, |t| t.last),
        wished: game.fields.status == vocab::WISHLIST_STATUS,
        added: game.added,
        edited: game.edited,
    }
}

pub fn wire_play(play: &Play) -> WirePlay {
    WirePlay { id: play.id.clone(), game_id: play.game_id.clone(), at: play.at }
}

pub fn fits_players(fields: &GameFields, players: u8) -> bool {
    players == 0
        || (!fields.bad_players.contains(&players)
            && (fields.max_players == 0 || (fields.min_players..=fields.max_players).contains(&players)))
}

fn holds(list: &[String], needle: &str) -> bool {
    list.iter().any(|item| item.to_lowercase().contains(needle))
}

pub fn listed(fields: &GameFields, status: &str) -> bool {
    if status.is_empty() {
        fields.status != vocab::WISHLIST_STATUS
    } else {
        fields.status == status
    }
}

fn matches(game: &WireGame, filter: &Filter, needle: &str) -> bool {
    let fields = &game.fields;
    let text = needle.is_empty() || fields.name.to_lowercase().contains(needle) || holds(&fields.subcategories, needle);
    text && listed(fields, &filter.status)
        && (filter.style.is_empty() || fields.style == filter.style)
        && (filter.liking.is_empty() || fields.liking == filter.liking)
        && (filter.occasion.is_empty() || fields.occasions.contains(&filter.occasion))
        && (!filter.for_sale || fields.for_sale)
        && fits_players(fields, filter.players)
        && fits_time(fields, filter.minutes)
}

pub fn by_name(a: &WireGame, b: &WireGame) -> Ordering {
    a.fields.name.to_lowercase().cmp(&b.fields.name.to_lowercase()).then_with(|| a.id.cmp(&b.id))
}

fn liking_rank(game: &WireGame) -> i32 {
    vocab::liking_score(&game.fields.liking).unwrap_or(-1)
}

fn by_liking(a: &WireGame, b: &WireGame) -> Ordering {
    liking_rank(b).cmp(&liking_rank(a)).then_with(|| by_name(a, b))
}

fn by_plays(a: &WireGame, b: &WireGame) -> Ordering {
    b.plays.cmp(&a.plays).then_with(|| by_name(a, b))
}

fn by_stale(a: &WireGame, b: &WireGame) -> Ordering {
    a.last_played.cmp(&b.last_played).then_with(|| by_name(a, b))
}

fn by_added(a: &WireGame, b: &WireGame) -> Ordering {
    b.added.cmp(&a.added).then_with(|| by_name(a, b))
}

fn by_rating(a: &WireGame, b: &WireGame) -> Ordering {
    b.fields.bgg_rating.total_cmp(&a.fields.bgg_rating).then_with(|| by_name(a, b))
}

pub struct Order {
    pub token: &'static str,
    pub compare: fn(&WireGame, &WireGame) -> Ordering,
}

pub const ORDERS: &[Order] = &[
    Order { token: vocab::SORT_RATING, compare: by_rating },
    Order { token: vocab::SORT_FIT, compare: by_name },
    Order { token: "name", compare: by_name },
    Order { token: "liking", compare: by_liking },
    Order { token: "plays", compare: by_plays },
    Order { token: "stale", compare: by_stale },
    Order { token: "added", compare: by_added },
];

fn facets<'a>(lists: impl Iterator<Item = &'a Vec<String>>) -> Vec<Facet> {
    let mut seen: BTreeMap<String, Facet> = BTreeMap::new();
    for name in lists.flatten() {
        seen.entry(name.to_lowercase()).or_insert_with(|| Facet { name: name.clone(), count: 0 }).count += 1;
    }
    let mut out: Vec<Facet> = seen.into_values().collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

fn style_counts(shelf: &Shelf, status: &str, fitting: &[WireGame]) -> Vec<StyleCount> {
    vocab::STYLES
        .iter()
        .copied()
        .chain(std::iter::once(vocab::NO_STYLE))
        .filter(|style| shelf.games.iter().any(|game| listed(&game.fields, status) && game.fields.style == *style))
        .map(|style| StyleCount {
            token: style.to_string(),
            count: fitting.iter().filter(|game| game.fields.style == style).count() as u32,
        })
        .collect()
}

pub const SPREAD_FIRST: u8 = 2;
pub const SPREAD_LAST: u8 = 7;
pub const SPREAD_PLACES: u8 = 3;

pub fn class_of(fields: &GameFields) -> Option<usize> {
    let tagged = vocab::CLASSES.iter().position(|class| fields.occasions.iter().any(|o| o == class.occasion));
    let longest = if fields.max_minutes > 0 { fields.max_minutes } else { fields.min_minutes };
    tagged.or_else(|| vocab::CLASSES.iter().position(|class| longest > 0 && longest <= class.longest))
}

pub fn good_counts(fields: &GameFields) -> BTreeSet<u8> {
    let mut counts: BTreeSet<u8> = fields.best_players.iter().copied().collect();
    if fields.occasions.iter().any(|o| o == vocab::OCCASION_PAIR) {
        counts.insert(2);
    }
    counts.retain(|n| !fields.bad_players.contains(n));
    counts
}

pub fn place_weight(fields: &GameFields) -> u32 {
    match vocab::liking(&fields.liking) {
        Some(found) => found.weight,
        None if fields.bgg_rating > 0.0 => (fields.bgg_rating * vocab::RATING_STEPS).round() as u32,
        None => vocab::UNRATED_WEIGHT,
    }
}

const ROLL_STEP: u64 = 0x9e37_79b9_7f4a_7c15;
const ROLL_FIRST: u64 = 0xbf58_476d_1ce4_e5b9;
const ROLL_SECOND: u64 = 0x94d0_49bb_1331_11eb;

fn roll(state: &mut u64) -> u64 {
    *state = state.wrapping_add(ROLL_STEP);
    let mixed = (*state ^ (*state >> 30)).wrapping_mul(ROLL_FIRST);
    let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(ROLL_SECOND);
    mixed ^ (mixed >> 31)
}

fn draw<'a>(games: &[&'a Game], places: usize, mut state: u64) -> Vec<&'a Game> {
    let mut pool: Vec<(&Game, u64)> = games
        .iter()
        .map(|game| (*game, u64::from(place_weight(&game.fields))))
        .filter(|(_, weight)| *weight > 0)
        .collect();
    pool.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    let mut drawn = Vec::new();
    while drawn.len() < places && !pool.is_empty() {
        let total: u64 = pool.iter().map(|(_, weight)| weight).sum();
        let mut at = roll(&mut state) % total;
        let found = pool.iter().position(|(_, weight)| {
            let here = at < *weight;
            at = at.saturating_sub(*weight);
            here
        });
        drawn.push(pool.remove(found.unwrap_or(0)).0);
    }
    drawn
}

pub fn spread(shelf: &Shelf, seed: u32) -> Spread {
    let empty = || vec![Vec::new(); vocab::CLASSES.len()];
    let mut rows: BTreeMap<u8, Vec<Vec<&Game>>> =
        (SPREAD_FIRST..=SPREAD_LAST).map(|players| (players, empty())).collect();
    let (mut unplaced, mut untimed) = (0, 0);
    for game in shelf.games.iter().filter(|g| g.fields.status == vocab::DEFAULT_STATUS) {
        let counts: BTreeSet<u8> = good_counts(&game.fields).into_iter().map(|n| n.min(SPREAD_LAST)).collect();
        if counts.is_empty() {
            unplaced += 1;
            continue;
        }
        let Some(class) = class_of(&game.fields) else {
            untimed += 1;
            continue;
        };
        for players in counts {
            rows.entry(players).or_insert_with(empty)[class].push(game);
        }
    }
    let cell = |players: u8, class: usize, games: Vec<&Game>| {
        let state = u64::from(seed) ^ (u64::from(players) << 32) ^ ((class as u64) << 40);
        SpreadCell {
            count: games.len() as u32,
            games: draw(&games, usize::from(SPREAD_PLACES), state)
                .iter()
                .map(|g| SpreadGame { id: g.id.clone(), name: g.fields.name.clone() })
                .collect(),
        }
    };
    Spread {
        rows: rows
            .into_iter()
            .map(|(players, cells)| SpreadRow {
                players,
                more: players == SPREAD_LAST,
                cells: cells.into_iter().enumerate().map(|(class, games)| cell(players, class, games)).collect(),
            })
            .collect(),
        unplaced,
        untimed,
        short_minutes: vocab::SHORT_MINUTES,
        places: SPREAD_PLACES,
    }
}

pub fn shelf_view(shelf: &Shelf, filter: &Filter) -> ShelfView {
    let counts = tallies(shelf);
    let needle = filter.query.trim().to_lowercase();
    let ranked = filter.sort == vocab::SORT_FIT;
    let ask =
        Ask { players: filter.players, minutes: filter.minutes, occasion: filter.occasion.clone(), now: filter.now };
    let fitting: Vec<WireGame> = shelf
        .games
        .iter()
        .map(|game| wire_game(game, counts.get(game.id.as_str())))
        .filter(|game| matches(game, filter, &needle))
        .collect();
    let styles = style_counts(shelf, &filter.status, &fitting);
    let mut games: Vec<WireGame> =
        fitting.into_iter().filter(|game| !filter.without_styles.contains(&game.fields.style)).collect();
    let compare = ORDERS.iter().find(|o| o.token == filter.sort).map_or(by_name as fn(&_, &_) -> _, |o| o.compare);
    games.sort_by(compare);
    let mut scored: Vec<(Option<i32>, ShelfRow)> = games
        .into_iter()
        .map(|game| match score(&game, &ask).filter(|_| ranked) {
            Some((points, reasons)) => (Some(points), ShelfRow { game, reasons }),
            None => (None, ShelfRow { game, reasons: Vec::new() }),
        })
        .collect();
    if ranked {
        scored.sort_by_key(|row| std::cmp::Reverse(row.0));
    }
    ShelfView {
        rows: scored.into_iter().map(|(_, row)| row).collect(),
        listed: shelf.games.iter().filter(|game| listed(&game.fields, &filter.status)).count() as u32,
        total: shelf.games.len() as u32,
        plays: shelf.plays.len() as u32,
        styles,
        subcategories: facets(shelf.games.iter().map(|g| &g.fields.subcategories)),
        spread: spread(shelf, filter.seed),
    }
}

pub fn images(shelf: &Shelf) -> Images {
    Images {
        images: shelf
            .games
            .iter()
            .filter(|game| game.image.starts_with(IMAGE_PREFIX))
            .map(|game| (game.id.clone(), game.image.clone()))
            .collect(),
    }
}

pub fn game_detail(shelf: &Shelf, id: &str) -> Option<GameDetail> {
    let game = shelf.games.iter().find(|g| g.id == id)?;
    let counts = tallies(shelf);
    let mut plays: Vec<WirePlay> = shelf.plays.iter().filter(|p| p.game_id == id).map(wire_play).collect();
    plays.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.id.cmp(&b.id)));
    let link = link::canonical(&game.fields.link).unwrap_or_default();
    let site = link::site(&link).to_string();
    Some(GameDetail { game: wire_game(game, counts.get(id)), plays, link, site })
}
