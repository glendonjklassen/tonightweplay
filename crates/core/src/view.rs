use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use crate::model::{Game, GameFields, Play, Shelf};
use crate::vocab;
use crate::wire::{Facet, Filter, GameDetail, ShelfView, Spread, SpreadCell, SpreadRow, WireGame, WirePlay};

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
        added: game.added,
        edited: game.edited,
    }
}

pub fn wire_play(play: &Play) -> WirePlay {
    WirePlay { id: play.id.clone(), game_id: play.game_id.clone(), at: play.at }
}

pub fn fits_players(fields: &GameFields, players: u8) -> bool {
    players == 0 || fields.max_players == 0 || (fields.min_players..=fields.max_players).contains(&players)
}

fn holds(list: &[String], needle: &str) -> bool {
    list.iter().any(|item| item.to_lowercase().contains(needle))
}

fn matches(game: &WireGame, filter: &Filter, needle: &str) -> bool {
    let fields = &game.fields;
    let text = needle.is_empty() || fields.name.to_lowercase().contains(needle) || holds(&fields.subcategories, needle);
    text && (filter.status.is_empty() || fields.status == filter.status)
        && (filter.style.is_empty() || fields.style == filter.style)
        && (filter.liking.is_empty() || fields.liking == filter.liking)
        && (filter.occasion.is_empty() || fields.occasions.contains(&filter.occasion))
        && (!filter.for_sale || fields.for_sale)
        && fits_players(fields, filter.players)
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

pub struct Order {
    pub token: &'static str,
    pub compare: fn(&WireGame, &WireGame) -> Ordering,
}

pub const ORDERS: &[Order] = &[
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

pub const SPREAD_FIRST: u8 = 2;
pub const SPREAD_LAST: u8 = 7;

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
    counts
}

pub fn spread(shelf: &Shelf) -> Spread {
    let mut rows: BTreeMap<u8, Vec<u32>> =
        (SPREAD_FIRST..=SPREAD_LAST).map(|players| (players, vec![0; vocab::CLASSES.len()])).collect();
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
            rows.entry(players).or_insert_with(|| vec![0; vocab::CLASSES.len()])[class] += 1;
        }
    }
    Spread {
        rows: rows
            .into_iter()
            .map(|(players, counts)| SpreadRow {
                players,
                more: players == SPREAD_LAST,
                cells: counts
                    .into_iter()
                    .map(|count| SpreadCell { count, medal: vocab::medal(count).to_string() })
                    .collect(),
            })
            .collect(),
        unplaced,
        untimed,
        short_minutes: vocab::SHORT_MINUTES,
    }
}

pub fn shelf_view(shelf: &Shelf, filter: &Filter) -> ShelfView {
    let counts = tallies(shelf);
    let needle = filter.query.trim().to_lowercase();
    let mut rows: Vec<WireGame> = shelf
        .games
        .iter()
        .map(|game| wire_game(game, counts.get(game.id.as_str())))
        .filter(|game| matches(game, filter, &needle))
        .collect();
    let compare = ORDERS.iter().find(|o| o.token == filter.sort).map_or(by_name as fn(&_, &_) -> _, |o| o.compare);
    rows.sort_by(compare);
    ShelfView {
        rows,
        total: shelf.games.len() as u32,
        plays: shelf.plays.len() as u32,
        subcategories: facets(shelf.games.iter().map(|g| &g.fields.subcategories)),
        spread: spread(shelf),
    }
}

pub fn game_detail(shelf: &Shelf, id: &str) -> Option<GameDetail> {
    let game = shelf.games.iter().find(|g| g.id == id)?;
    let counts = tallies(shelf);
    let mut plays: Vec<WirePlay> = shelf.plays.iter().filter(|p| p.game_id == id).map(wire_play).collect();
    plays.sort_by(|a, b| b.at.cmp(&a.at).then_with(|| a.id.cmp(&b.id)));
    Some(GameDetail { game: wire_game(game, counts.get(id)), plays })
}
