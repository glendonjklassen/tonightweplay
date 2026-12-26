use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

use qrcodegen::{QrCode, QrCodeEcc};

use crate::engine::{clean_game, Fault};
use crate::merge;
use crate::model::{Game, Shelf};
use crate::tonight::DAY_MS;
use crate::wire::{QrPicture, ShareMerged, SharePlan, Stored, TaggedImage};

pub const MOST_GAMES: usize = 1000;
pub const MOST_PLAYS: usize = 10_000;
pub const MOST_TOMBSTONES: usize = 10_000;
pub const CLOCK_SLACK_MS: i64 = DAY_MS;
pub const LONGEST_NAME: usize = 80;
pub const LONGEST_TAG: usize = 40;
pub const MOST_TAGS: usize = 12;
pub const LARGEST_IMAGE: usize = 64 * 1024;

pub const IMAGE_OPENINGS: &[&str] =
    &["data:image/jpeg;base64,/9j/", "data:image/png;base64,iVBORw0KGgo", "data:image/webp;base64,UklGR"];

pub const QR_QUIET: u32 = 4;

const TAG_MARK: char = '#';
const TAG_DIGITS: usize = 16;
const ID_LENGTH: usize = 36;
const ID_DASHES: &[usize] = &[8, 13, 18, 23];
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

pub fn qr(text: &str) -> Result<QrPicture, Fault> {
    let code = QrCode::encode_text(text, QrCodeEcc::Medium).map_err(|_| Fault::Invalid("text"))?;
    let size = code.size();
    let dark = (0..size).flat_map(|y| (0..size).map(move |x| (x, y))).filter(|(x, y)| code.get_module(*x, *y));
    let path = dark.map(|(x, y)| format!("M{x} {y}h1v1h-1z")).collect();
    Ok(QrPicture { size: size as u32, quiet: QR_QUIET, path })
}

pub fn image_tag(image: &str) -> String {
    let hash = image.bytes().fold(FNV_OFFSET, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME));
    format!("{TAG_MARK}{hash:0width$x}", width = TAG_DIGITS)
}

pub fn is_tag(text: &str) -> bool {
    text.len() == TAG_DIGITS + 1
        && text.starts_with(TAG_MARK)
        && text[1..].bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn image_fits(image: &str) -> bool {
    let Some(opening) = IMAGE_OPENINGS.iter().find(|opening| image.starts_with(**opening)) else {
        return false;
    };
    let payload = opening.rfind(',').map_or("", |comma| &image[comma + 1..]);
    image.len() <= LARGEST_IMAGE && payload.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
}

pub fn tagged(image: &str) -> Result<String, Fault> {
    if image_fits(image) {
        Ok(image_tag(image))
    } else {
        Err(Fault::Invalid("image"))
    }
}

fn is_id(id: &str) -> bool {
    id.len() == ID_LENGTH
        && id.bytes().enumerate().all(|(at, b)| if ID_DASHES.contains(&at) { b == b'-' } else { b.is_ascii_hexdigit() })
}

fn plain(text: &str, longest: usize) -> bool {
    text.chars().count() <= longest && !text.chars().any(char::is_control)
}

fn sized(shelf: &Shelf) -> bool {
    shelf.games.len() <= MOST_GAMES && shelf.plays.len() <= MOST_PLAYS && shelf.tombstones.len() <= MOST_TOMBSTONES
}

fn sanitize_game(mut game: Game, stamps: &RangeInclusive<i64>) -> Result<Game, Fault> {
    if !is_id(&game.id) {
        return Err(Fault::Invalid("id"));
    }
    if !stamps.contains(&game.added) || !stamps.contains(&game.edited) {
        return Err(Fault::Invalid("stamp"));
    }
    game.fields = clean_game(game.fields)?;
    if !plain(&game.fields.name, LONGEST_NAME) {
        return Err(Fault::Invalid("name"));
    }
    let tags = &game.fields.subcategories;
    if tags.len() > MOST_TAGS || !tags.iter().all(|tag| plain(tag, LONGEST_TAG)) {
        return Err(Fault::Invalid("subcategories"));
    }
    if !game.image.is_empty() && !is_tag(&game.image) {
        return Err(Fault::Invalid("image"));
    }
    game.extra.clear();
    Ok(game)
}

pub fn sanitize(mut shelf: Shelf, latest: i64) -> Result<Shelf, Fault> {
    if !sized(&shelf) {
        return Err(Fault::Invalid("size"));
    }
    let stamps = 0..=latest;
    shelf.extra.clear();
    shelf.games = shelf.games.into_iter().map(|game| sanitize_game(game, &stamps)).collect::<Result<_, _>>()?;
    for play in &mut shelf.plays {
        if !is_id(&play.id) || !is_id(&play.game_id) {
            return Err(Fault::Invalid("id"));
        }
        if !stamps.contains(&play.at) {
            return Err(Fault::Invalid("stamp"));
        }
        play.extra.clear();
    }
    if shelf.tombstones.iter().any(|stone| !is_id(&stone.id)) {
        return Err(Fault::Invalid("id"));
    }
    if shelf.tombstones.iter().any(|stone| !stamps.contains(&stone.deleted)) {
        return Err(Fault::Invalid("stamp"));
    }
    Ok(shelf)
}

fn read(doc: &str, latest: i64) -> Result<Shelf, Fault> {
    Shelf::parse(doc.as_bytes()).ok_or(Fault::Unreadable).and_then(|shelf| sanitize(shelf, latest))
}

fn write(shelf: &Shelf) -> Result<String, Fault> {
    serde_json::to_string(shelf).map_err(|_| Fault::Unreadable)
}

fn ordered(shelf: &Shelf) -> Shelf {
    let mut out = shelf.clone();
    out.games.sort_by(|a, b| a.id.cmp(&b.id));
    out.plays.sort_by(|a, b| a.id.cmp(&b.id));
    out.tombstones.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn same(a: &Shelf, b: &Shelf) -> bool {
    ordered(a) == ordered(b)
}

fn tags(shelf: &Shelf) -> Vec<String> {
    let found: BTreeSet<&str> = shelf.games.iter().map(|g| g.image.as_str()).filter(|image| is_tag(image)).collect();
    found.into_iter().map(str::to_string).collect()
}

pub fn slim(shelf: &Shelf) -> Shelf {
    let mut out = shelf.clone();
    out.extra.clear();
    for game in &mut out.games {
        game.image = if image_fits(&game.image) { image_tag(&game.image) } else { String::new() };
        game.extra.clear();
    }
    for play in &mut out.plays {
        play.extra.clear();
    }
    out
}

fn held(shelf: &Shelf) -> BTreeMap<String, &str> {
    shelf
        .games
        .iter()
        .filter(|game| image_fits(&game.image))
        .map(|game| (image_tag(&game.image), game.image.as_str()))
        .collect()
}

pub fn store(stored: &str, incoming: &str, now: i64) -> Result<Stored, Fault> {
    let theirs = read(incoming, now.saturating_add(CLOCK_SLACK_MS))?;
    let mut ours = Shelf::parse(stored.as_bytes()).ok_or(Fault::Unreadable)?;
    let before = ours.clone();
    merge::merge(&mut ours, theirs);
    if !sized(&ours) {
        return Err(Fault::Invalid("size"));
    }
    Ok(Stored { changed: stored.trim().is_empty() || !same(&before, &ours), tags: tags(&ours), doc: write(&ours)? })
}

pub fn plan(shelf: &Shelf, remote: &str) -> Result<SharePlan, Fault> {
    let theirs = read(remote, i64::MAX)?;
    let have = held(shelf);
    Ok(SharePlan { fetch: tags(&theirs).into_iter().filter(|tag| !have.contains_key(tag)).collect() })
}

pub fn merge_remote(
    shelf: &mut Shelf,
    remote: &str,
    images: &BTreeMap<String, String>,
    have: &[String],
) -> Result<ShareMerged, Fault> {
    let theirs = read(remote, i64::MAX)?;
    let mut full = theirs.clone();
    {
        let mine = held(shelf);
        for game in full.games.iter_mut().filter(|game| is_tag(&game.image)) {
            let fetched = images.get(&game.image).filter(|image| tagged(image).as_deref() == Ok(game.image.as_str()));
            game.image = match fetched.map(String::as_str).or_else(|| mine.get(&game.image).copied()) {
                Some(image) => image.to_string(),
                None => return Err(Fault::Invalid("image")),
            };
        }
    }
    let before = shelf.clone();
    merge::merge(shelf, full);
    let merged = sanitize(slim(shelf), i64::MAX)?;
    let upload = held(shelf)
        .into_iter()
        .filter(|(tag, _)| !have.contains(tag))
        .map(|(tag, image)| TaggedImage { tag, image: image.to_string() })
        .collect();
    Ok(ShareMerged { changed: before != *shelf, ahead: !same(&merged, &theirs), doc: write(&merged)?, upload })
}
