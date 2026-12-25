use std::collections::{BTreeMap, BTreeSet};

use crate::model::{Record, Shelf, Tombstone};
use crate::wire::Restored;

struct Change {
    added: u32,
    updated: u32,
    removed: u32,
}

fn fold<T: Record>(ours: &mut Vec<T>, theirs: Vec<T>, dead: &BTreeMap<String, i64>) -> Change {
    let before: BTreeSet<String> = ours.iter().map(|r| r.id().to_string()).collect();
    let mut updated: BTreeSet<String> = BTreeSet::new();
    for record in theirs {
        match ours.iter_mut().find(|r| r.id() == record.id()) {
            Some(mine) if record.edited() > mine.edited() => {
                updated.insert(record.id().to_string());
                *mine = record;
            }
            Some(_) => {}
            None => ours.push(record),
        }
    }
    ours.retain(|r| dead.get(r.id()).is_none_or(|deleted| *deleted < r.edited()));
    let after: BTreeSet<&str> = ours.iter().map(|r| r.id()).collect();
    Change {
        added: after.iter().filter(|id| !before.contains(**id)).count() as u32,
        updated: updated.iter().filter(|id| after.contains(id.as_str())).count() as u32,
        removed: before.iter().filter(|id| !after.contains(id.as_str())).count() as u32,
    }
}

pub fn merge(ours: &mut Shelf, theirs: Shelf) -> Restored {
    let mut dead: BTreeMap<String, i64> = BTreeMap::new();
    for stone in ours.tombstones.iter().chain(theirs.tombstones.iter()) {
        let at = dead.entry(stone.id.clone()).or_insert(stone.deleted);
        *at = (*at).max(stone.deleted);
    }
    let games = fold(&mut ours.games, theirs.games, &dead);
    let plays = fold(&mut ours.plays, theirs.plays, &dead);
    ours.tombstones = dead.into_iter().map(|(id, deleted)| Tombstone { id, deleted }).collect();
    for (key, value) in theirs.extra {
        ours.extra.entry(key).or_insert(value);
    }
    Restored {
        games_added: games.added,
        games_updated: games.updated,
        games_removed: games.removed,
        plays_added: plays.added,
        plays_updated: plays.updated,
        plays_removed: plays.removed,
        games: ours.games.len() as u32,
        plays: ours.plays.len() as u32,
    }
}
