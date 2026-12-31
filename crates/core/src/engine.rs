use kit_palette::{Theme, SYSTEM};

use crate::i18n::catalogue;
use crate::link;
use crate::merge;
use crate::model::{Game, GameFields, Play, Shelf, Tombstone, FORMAT};
use crate::share;
use crate::theme::THEMES;
use crate::tonight;
use crate::view;
use crate::vocab;
use crate::wire::{
    Answer, Catalog, Exported, Request, Restored, Saved, Tagged, ThemeList, Vocab, WireError, WireLanguage, WireTerm,
    WireTheme, Wished,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    BadRequest,
    NotFound,
    Unreadable,
    Invalid(&'static str),
}

impl Fault {
    pub fn wire(self) -> WireError {
        let (code, field) = match self {
            Fault::BadRequest => ("badRequest", ""),
            Fault::NotFound => ("notFound", ""),
            Fault::Unreadable => ("unreadable", ""),
            Fault::Invalid(field) => ("invalid", field),
        };
        WireError { code: code.to_string(), field: field.to_string() }
    }
}

fn clean_tags(tags: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for tag in tags {
        let tag = tag.split_whitespace().collect::<Vec<_>>().join(" ");
        if !tag.is_empty() && !out.iter().any(|kept| kept.to_lowercase() == tag.to_lowercase()) {
            out.push(tag);
        }
    }
    out
}

fn pair<T: Copy + PartialOrd + Default>(low: T, high: T, field: &'static str) -> Result<(T, T), Fault> {
    let unset = T::default();
    match (low == unset, high == unset) {
        (true, _) => Ok((high, high)),
        (false, true) => Ok((low, low)),
        (false, false) if low > high => Err(Fault::Invalid(field)),
        (false, false) => Ok((low, high)),
    }
}

pub fn clean_game(mut fields: GameFields) -> Result<GameFields, Fault> {
    fields.name = fields.name.split_whitespace().collect::<Vec<_>>().join(" ");
    if fields.name.is_empty() {
        return Err(Fault::Invalid("name"));
    }
    if fields.status.is_empty() {
        fields.status = vocab::DEFAULT_STATUS.to_string();
    }
    if !vocab::known(vocab::STATUSES, &fields.status) {
        return Err(Fault::Invalid("status"));
    }
    if !fields.style.is_empty() && !vocab::known(vocab::STYLES, &fields.style) {
        return Err(Fault::Invalid("style"));
    }
    if !fields.liking.is_empty() && vocab::liking(&fields.liking).is_none() {
        return Err(Fault::Invalid("liking"));
    }
    fields.occasions = clean_tags(fields.occasions);
    if fields.occasions.iter().any(|o| !vocab::known(vocab::OCCASIONS, o)) {
        return Err(Fault::Invalid("occasions"));
    }
    if fields.weight > 5 {
        return Err(Fault::Invalid("weight"));
    }
    if !(0.0..=vocab::HIGHEST_RATING).contains(&fields.bgg_rating) {
        return Err(Fault::Invalid("bggRating"));
    }
    fields.bgg_rating = (fields.bgg_rating * vocab::RATING_STEPS).round() / vocab::RATING_STEPS;
    (fields.min_players, fields.max_players) = pair(fields.min_players, fields.max_players, "players")?;
    (fields.min_minutes, fields.max_minutes) = pair(fields.min_minutes, fields.max_minutes, "minutes")?;
    let (low, high) = (fields.min_players, fields.max_players);
    let seats = |n: &u8| *n > 0 && (high == 0 || (low..=high).contains(n));
    fields.bad_players.retain(seats);
    fields.bad_players.sort_unstable();
    fields.bad_players.dedup();
    let bad = fields.bad_players.clone();
    fields.best_players.retain(|n| seats(n) && !bad.contains(n));
    fields.best_players.sort_unstable();
    fields.best_players.dedup();
    fields.subcategories = clean_tags(fields.subcategories);
    fields.link = match fields.link.trim() {
        "" => String::new(),
        typed => link::canonical(typed).ok_or(Fault::Invalid("link"))?,
    };
    Ok(fields)
}

fn terms(lang: &str, group: &str, tokens: &[&str]) -> Vec<WireTerm> {
    tokens
        .iter()
        .map(|token| WireTerm {
            token: token.to_string(),
            label: catalogue().t(lang, &format!("{group}.{token}"), &[]),
        })
        .collect()
}

pub fn vocabulary(lang: &str) -> Vocab {
    let lang = catalogue().resolve(lang, "");
    Vocab {
        format: FORMAT.to_string(),
        statuses: terms(lang, "status", vocab::STATUSES),
        styles: terms(lang, "style", vocab::STYLES),
        likings: terms(lang, "liking", vocab::LIKING_TOKENS),
        occasions: terms(lang, "occasion", vocab::OCCASIONS),
        sorts: terms(lang, "sort", vocab::SORTS),
        reasons: terms(lang, "reason", vocab::REASONS),
        classes: terms(lang, "class", vocab::CLASS_TOKENS),
    }
}

pub fn catalog(chosen: &str, device: &str) -> Catalog {
    let all = catalogue();
    let lang = all.resolve(chosen, device);
    Catalog {
        lang: lang.to_string(),
        rtl: all.language(lang).rtl,
        strings: all.strings(lang),
        languages: all
            .languages()
            .iter()
            .map(|l| WireLanguage { code: l.code.to_string(), endonym: l.endonym.to_string(), rtl: l.rtl })
            .collect(),
    }
}

fn wire_theme(theme: &Theme) -> WireTheme {
    WireTheme {
        token: theme.token.to_string(),
        dark: theme.dark,
        colours: theme.colours.iter().map(|(role, hex)| (role.to_string(), hex.to_string())).collect(),
    }
}

pub fn themes() -> ThemeList {
    ThemeList { system: SYSTEM.to_string(), themes: THEMES.all.iter().map(wire_theme).collect() }
}

pub struct Engine {
    shelf: Shelf,
}

impl Engine {
    pub fn open(bytes: &[u8]) -> Result<Engine, Fault> {
        Shelf::parse(bytes).map(|shelf| Engine { shelf }).ok_or(Fault::Unreadable)
    }

    pub fn shelf(&self) -> &Shelf {
        &self.shelf
    }

    fn bury(&mut self, id: &str, now: i64) {
        self.shelf.tombstones.retain(|t| t.id != id);
        self.shelf.tombstones.push(Tombstone { id: id.to_string(), deleted: now });
    }

    fn save_game(&mut self, id: String, fields: GameFields, now: i64) -> Result<Saved, Fault> {
        if id.is_empty() {
            return Err(Fault::BadRequest);
        }
        let fields = clean_game(fields)?;
        match self.shelf.games.iter_mut().find(|g| g.id == id) {
            Some(game) => {
                game.fields = fields;
                game.edited = now;
            }
            None => self.shelf.games.push(Game { id: id.clone(), fields, added: now, edited: now, ..Game::default() }),
        }
        Ok(Saved { id })
    }

    fn delete_game(&mut self, id: String, now: i64) -> Result<Saved, Fault> {
        if !self.shelf.games.iter().any(|g| g.id == id) {
            return Err(Fault::NotFound);
        }
        let plays: Vec<String> = self.shelf.plays.iter().filter(|p| p.game_id == id).map(|p| p.id.clone()).collect();
        self.shelf.games.retain(|g| g.id != id);
        self.shelf.plays.retain(|p| p.game_id != id);
        for play in &plays {
            self.bury(play, now);
        }
        self.bury(&id, now);
        Ok(Saved { id })
    }

    fn buy_game(&mut self, id: String, now: i64) -> Result<Saved, Fault> {
        let game = self.shelf.games.iter_mut().find(|g| g.id == id).ok_or(Fault::NotFound)?;
        game.fields.status = vocab::DEFAULT_STATUS.to_string();
        game.added = now;
        game.edited = now;
        Ok(Saved { id })
    }

    fn wish(&mut self, id: String, title: &str, text: &str, url: &str, now: i64) -> Result<Wished, Fault> {
        if id.is_empty() {
            return Err(Fault::BadRequest);
        }
        let found = [url, text].into_iter().find_map(link::canonical).unwrap_or_default();
        if let Some(game) = self.shelf.games.iter().find(|g| link::same(&g.fields.link, &found)) {
            return Ok(Wished { id: game.id.clone(), name: game.fields.name.clone(), added: false });
        }
        let name = link::name(title, text, url);
        if name.is_empty() {
            return Err(Fault::Invalid("link"));
        }
        let status = vocab::WISHLIST_STATUS.to_string();
        let fields = clean_game(GameFields { name, status, link: found, ..GameFields::default() })?;
        let name = fields.name.clone();
        self.shelf.games.push(Game { id: id.clone(), fields, added: now, edited: now, ..Game::default() });
        Ok(Wished { id, name, added: true })
    }

    fn log_play(&mut self, id: String, game_id: String, now: i64) -> Result<Saved, Fault> {
        if id.is_empty() || self.shelf.plays.iter().any(|p| p.id == id) {
            return Err(Fault::BadRequest);
        }
        if !self.shelf.games.iter().any(|g| g.id == game_id) {
            return Err(Fault::NotFound);
        }
        self.shelf.plays.push(Play { id: id.clone(), game_id, at: now, ..Play::default() });
        Ok(Saved { id })
    }

    fn delete_play(&mut self, id: String, now: i64) -> Result<Saved, Fault> {
        if !self.shelf.plays.iter().any(|p| p.id == id) {
            return Err(Fault::NotFound);
        }
        self.shelf.plays.retain(|p| p.id != id);
        self.bury(&id, now);
        Ok(Saved { id })
    }

    fn export(&self) -> Result<Exported, Fault> {
        let doc = serde_json::to_string(&self.shelf).map_err(|_| Fault::Unreadable)?;
        Ok(Exported { doc, games: self.shelf.games.len() as u32, plays: self.shelf.plays.len() as u32 })
    }

    fn restore(&mut self, doc: &str, mode: &str) -> Result<Restored, Fault> {
        if doc.trim().is_empty() {
            return Err(Fault::Unreadable);
        }
        let theirs = Shelf::parse(doc.as_bytes()).ok_or(Fault::Unreadable)?;
        match mode {
            vocab::RESTORE_MERGE => Ok(merge::merge(&mut self.shelf, theirs)),
            vocab::RESTORE_REPLACE => {
                self.shelf = theirs;
                Ok(Restored {
                    games: self.shelf.games.len() as u32,
                    plays: self.shelf.plays.len() as u32,
                    ..Restored::default()
                })
            }
            _ => Err(Fault::BadRequest),
        }
    }

    pub fn handle(&mut self, request: Request) -> Result<Answer, Fault> {
        match request {
            Request::Catalog { chosen, device } => Ok(Answer::Catalog(catalog(&chosen, &device))),
            Request::Themes => Ok(Answer::Themes(themes())),
            Request::Theme { choice, system_dark } => {
                Ok(Answer::Theme(wire_theme(THEMES.resolve(&choice, system_dark))))
            }
            Request::Vocab { lang } => Ok(Answer::Vocab(vocabulary(&lang))),
            Request::Shelf { filter } => Ok(Answer::Shelf(view::shelf_view(&self.shelf, &filter))),
            Request::Game { id } => view::game_detail(&self.shelf, &id).map(Answer::Game).ok_or(Fault::NotFound),
            Request::Images => Ok(Answer::Images(view::images(&self.shelf))),
            Request::SaveGame { id, fields, now } => self.save_game(id, fields, now).map(Answer::Saved),
            Request::DeleteGame { id, now } => self.delete_game(id, now).map(Answer::Saved),
            Request::BuyGame { id, now } => self.buy_game(id, now).map(Answer::Saved),
            Request::Wish { id, title, text, url, now } => self.wish(id, &title, &text, &url, now).map(Answer::Wished),
            Request::LogPlay { id, game_id, now } => self.log_play(id, game_id, now).map(Answer::Saved),
            Request::DeletePlay { id, now } => self.delete_play(id, now).map(Answer::Saved),
            Request::Tonight { ask } => Ok(Answer::Tonight(tonight::picks(&self.shelf, &ask))),
            Request::Export => self.export().map(Answer::Exported),
            Request::Restore { doc, mode } => self.restore(&doc, &mode).map(Answer::Restored),
            Request::QrCode { text } => share::qr(&text).map(Answer::QrPicture),
            Request::ShareImage { image } => share::tagged(&image).map(|tag| Answer::Tagged(Tagged { tag })),
            Request::ShareStore { stored, incoming, now } => share::store(&stored, &incoming, now).map(Answer::Stored),
            Request::SharePlan { remote } => share::plan(&self.shelf, &remote).map(Answer::SharePlan),
            Request::ShareMerge { remote, images, have } => {
                share::merge_remote(&mut self.shelf, &remote, &images, &have).map(Answer::ShareMerged)
            }
        }
    }
}
