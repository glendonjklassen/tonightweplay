use crate::model::{GameFields, Shelf};
use crate::view::{by_name, fits_players, tallies, wire_game};
use crate::vocab;
use crate::wire::{Ask, Pick, Tonight, WireGame};

pub const STALE_DAYS: i64 = 60;
pub const DAY_MS: i64 = 86_400_000;
pub const OCCASION_BONUS: i32 = 25;
pub const OCCASION_MISS: i32 = -10;
pub const BEST_BONUS: i32 = 15;
pub const STALE_BONUS: i32 = 10;
pub const NEW_BONUS: i32 = 5;

pub fn fits_time(fields: &GameFields, minutes: u16) -> bool {
    minutes == 0 || fields.min_minutes == 0 || fields.min_minutes <= minutes
}

pub fn score(game: &WireGame, ask: &Ask) -> Option<(i32, Vec<String>)> {
    let fields = &game.fields;
    let mut score = vocab::liking_score(&fields.liking)?;
    if fields.status != vocab::DEFAULT_STATUS || !fits_players(fields, ask.players) || !fits_time(fields, ask.minutes) {
        return None;
    }
    let mut reasons: Vec<String> = Vec::new();
    if !ask.occasion.is_empty() {
        if fields.occasions.contains(&ask.occasion) {
            score += OCCASION_BONUS;
            reasons.push(vocab::REASON_OCCASION.to_string());
        } else if !fields.occasions.is_empty() {
            score += OCCASION_MISS;
        }
    }
    if ask.players > 0 && fields.best_players.contains(&ask.players) {
        score += BEST_BONUS;
        reasons.push(vocab::REASON_BEST.to_string());
    }
    if vocab::known(vocab::REASONS, &fields.liking) {
        reasons.push(fields.liking.clone());
    }
    if game.plays == 0 {
        score += NEW_BONUS;
        reasons.push(vocab::REASON_NEW.to_string());
    } else if game.last_played > 0 && ask.now - game.last_played >= STALE_DAYS * DAY_MS {
        score += STALE_BONUS;
        reasons.push(vocab::REASON_STALE.to_string());
    }
    Some((score, reasons))
}

fn weigh(game: WireGame, ask: &Ask) -> Option<Pick> {
    let (score, reasons) = score(&game, ask)?;
    Some(Pick { game, score, reasons })
}

pub fn picks(shelf: &Shelf, ask: &Ask) -> Tonight {
    let counts = tallies(shelf);
    let owned = shelf.games.iter().filter(|g| g.fields.status == vocab::DEFAULT_STATUS).count() as u32;
    let mut picks: Vec<Pick> =
        shelf.games.iter().filter_map(|game| weigh(wire_game(game, counts.get(game.id.as_str())), ask)).collect();
    picks.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| by_name(&a.game, &b.game)));
    Tonight { picks, owned }
}
