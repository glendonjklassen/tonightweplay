use crate::engine::{self, Engine, Fault};
use crate::i18n::catalogue;
use crate::link;
use crate::model::{GameFields, Shelf, FORMAT};
use crate::share;
use crate::theme::{SURFACE_ROLES, TEXT_ROLES, THEMES};
use crate::tonight::DAY_MS;
use crate::view::ORDERS;
use crate::vocab;
use crate::wire::{Answer, Ask, Filter, Request, Restored, ShareMerged, ShelfView, Stored, Tagged, Tonight, Wished};

fn game(name: &str) -> GameFields {
    GameFields { name: name.to_string(), min_players: 2, max_players: 4, ..GameFields::default() }
}

fn add(engine: &mut Engine, id: &str, fields: GameFields, now: i64) {
    engine.handle(Request::SaveGame { id: id.to_string(), fields, now }).expect("the game saves");
}

fn play(engine: &mut Engine, id: &str, game_id: &str, now: i64) {
    engine
        .handle(Request::LogPlay { id: id.to_string(), game_id: game_id.to_string(), now })
        .expect("the play is logged");
}

fn shelf(engine: &mut Engine, filter: Filter) -> ShelfView {
    match engine.handle(Request::Shelf { filter }).expect("the shelf answers") {
        Answer::Shelf(view) => view,
        other => panic!("not a shelf: {other:?}"),
    }
}

fn tonight(engine: &mut Engine, ask: Ask) -> Tonight {
    match engine.handle(Request::Tonight { ask }).expect("tonight answers") {
        Answer::Tonight(found) => found,
        other => panic!("not tonight: {other:?}"),
    }
}

fn export(engine: &mut Engine) -> String {
    match engine.handle(Request::Export).expect("the shelf exports") {
        Answer::Exported(out) => out.doc,
        other => panic!("not an export: {other:?}"),
    }
}

fn restore(engine: &mut Engine, doc: String, mode: &str) -> Restored {
    match engine.handle(Request::Restore { doc, mode: mode.to_string() }).expect("the backup restores") {
        Answer::Restored(summary) => summary,
        other => panic!("not a restore: {other:?}"),
    }
}

fn names(view: &ShelfView) -> Vec<&str> {
    view.rows.iter().map(|row| row.game.fields.name.as_str()).collect()
}

fn empty() -> Engine {
    Engine::open(b"").expect("an empty home opens")
}

#[test]
fn a_play_is_a_moment_and_is_logged_once() {
    let mut engine = empty();
    add(&mut engine, "g", game("Azul"), 1);
    play(&mut engine, "p", "g", 50);
    let again = engine.handle(Request::LogPlay { id: "p".to_string(), game_id: "g".to_string(), now: 60 });
    assert_eq!(again, Err(Fault::BadRequest));
    let stray = engine.handle(Request::LogPlay { id: "q".to_string(), game_id: "nowhere".to_string(), now: 60 });
    assert_eq!(stray, Err(Fault::NotFound));
    engine.handle(Request::DeletePlay { id: "p".to_string(), now: 70 }).expect("the play is removed");
    assert_eq!(shelf(&mut engine, Filter::default()).rows[0].game.plays, 0);
}

#[test]
fn every_sort_on_offer_has_an_order() {
    for sort in vocab::SORTS {
        assert!(ORDERS.iter().any(|order| order.token == *sort), "{sort} has no order");
    }
}

#[test]
fn every_token_on_offer_has_a_label() {
    for group in vocab::GROUPS {
        for token in group.tokens {
            let key = format!("{}.{token}", group.name);
            assert!(catalogue().has(&key), "{key} is not in the catalogue");
        }
    }
    for theme in THEMES.all {
        assert!(catalogue().has(&format!("theme.{}", theme.token)), "{} has no name", theme.token);
    }
    assert_eq!(vocab::LIKING_TOKENS, vocab::LIKINGS.iter().map(|l| l.token).collect::<Vec<_>>());
    assert_eq!(engine::vocabulary("en").styles[0].label, "Euro");
    assert_eq!(vocab::liking_score(""), Some(vocab::UNRATED_SCORE));
    assert_eq!(vocab::liking_score("dislike"), None);
}

#[test]
fn every_language_carries_only_keys_the_source_has() {
    for language in catalogue().languages() {
        assert_eq!(catalogue().strays(language.code), Vec::<String>::new(), "{}", language.code);
    }
    assert_eq!(engine::catalog("", "en-CA").lang, "en");
}

#[test]
fn every_text_role_clears_aa_on_every_surface() {
    assert_eq!(THEMES.uneven(), Vec::<String>::new());
    assert_eq!(THEMES.low_contrast(TEXT_ROLES, SURFACE_ROLES, kit_palette::AA), Vec::<String>::new());
    assert_eq!(THEMES.low_contrast(&["paper"], &["accent", "danger"], kit_palette::AA), Vec::<String>::new());
    assert_eq!(engine::themes().themes.len(), THEMES.all.len());
}

#[test]
fn a_game_is_cleaned_as_it_is_saved() {
    let mut engine = empty();
    let fields = GameFields {
        name: "  Brass:   Birmingham ".to_string(),
        min_players: 2,
        max_minutes: 120,
        best_players: vec![3, 9, 2, 3],
        subcategories: vec!["Network building".to_string(), " network  building ".to_string(), String::new()],
        ..GameFields::default()
    };
    add(&mut engine, "g1", fields, 10);
    let view = shelf(&mut engine, Filter::default());
    let saved = &view.rows[0].game.fields;
    assert_eq!(saved.name, "Brass: Birmingham");
    assert_eq!(saved.status, "owned");
    assert_eq!((saved.min_players, saved.max_players), (2, 2));
    assert_eq!((saved.min_minutes, saved.max_minutes), (120, 120));
    assert_eq!(saved.best_players, vec![2]);
    assert_eq!(saved.subcategories, vec!["Network building".to_string()]);
}

#[test]
fn a_game_that_cannot_be_saved_names_its_field() {
    let mut engine = empty();
    let refuse = |engine: &mut Engine, fields: GameFields| {
        engine.handle(Request::SaveGame { id: "g".to_string(), fields, now: 1 }).expect_err("the save is refused")
    };
    assert_eq!(refuse(&mut engine, game("  ")), Fault::Invalid("name"));
    assert_eq!(refuse(&mut engine, GameFields { min_players: 5, ..game("A") }), Fault::Invalid("players"));
    assert_eq!(refuse(&mut engine, GameFields { style: "epic".to_string(), ..game("A") }), Fault::Invalid("style"));
    assert_eq!(refuse(&mut engine, GameFields { weight: 6, ..game("A") }), Fault::Invalid("weight"));
    assert_eq!(refuse(&mut engine, GameFields { bgg_rating: 10.1, ..game("A") }), Fault::Invalid("bggRating"));
    assert_eq!(refuse(&mut engine, GameFields { bgg_rating: -1.0, ..game("A") }), Fault::Invalid("bggRating"));
    assert!(shelf(&mut engine, Filter::default()).rows.is_empty());
}

#[test]
fn the_shelf_filters_and_sorts() {
    let mut engine = empty();
    add(&mut engine, "a", GameFields { style: "euro".to_string(), liking: "like".to_string(), ..game("Agricola") }, 1);
    add(
        &mut engine,
        "b",
        GameFields { max_players: 8, liking: "love".to_string(), for_sale: true, ..game("Codenames") },
        2,
    );
    add(
        &mut engine,
        "c",
        GameFields { subcategories: vec!["Trains".to_string()], plays_before: 4, ..game("Ticket to Ride") },
        3,
    );
    play(&mut engine, "p1", "a", 4);
    play(&mut engine, "p2", "c", 5);

    assert_eq!(names(&shelf(&mut engine, Filter::default())), ["Agricola", "Codenames", "Ticket to Ride"]);
    assert_eq!(names(&shelf(&mut engine, Filter { players: 6, ..Filter::default() })), ["Codenames"]);
    assert_eq!(
        names(&shelf(&mut engine, Filter { query: "train".to_string(), ..Filter::default() })),
        ["Ticket to Ride"]
    );
    assert_eq!(names(&shelf(&mut engine, Filter { style: "euro".to_string(), ..Filter::default() })), ["Agricola"]);
    assert_eq!(names(&shelf(&mut engine, Filter { for_sale: true, ..Filter::default() })), ["Codenames"]);
    assert!(export(&mut engine).contains(r#""forSale":true"#));
    let sorted = |engine: &mut Engine, sort: &str| {
        shelf(engine, Filter { sort: sort.to_string(), ..Filter::default() })
            .rows
            .into_iter()
            .map(|row| row.game.fields.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(sorted(&mut engine, "liking"), ["Codenames", "Agricola", "Ticket to Ride"]);
    assert_eq!(sorted(&mut engine, "plays"), ["Ticket to Ride", "Agricola", "Codenames"]);
    assert_eq!(sorted(&mut engine, "stale"), ["Codenames", "Agricola", "Ticket to Ride"]);
    assert_eq!(sorted(&mut engine, "added"), ["Ticket to Ride", "Codenames", "Agricola"]);

    let view = shelf(&mut engine, Filter::default());
    assert_eq!(view.rows[2].game.plays, 5);
    assert_eq!(view.rows[2].game.last_played, 5);
    assert_eq!(view.subcategories[0].name, "Trains");
}

#[test]
fn a_wished_game_stays_off_the_shelf_until_it_is_bought() {
    let mut engine = empty();
    add(&mut engine, "a", GameFields { style: "euro".to_string(), ..game("Agricola") }, 1);
    add(
        &mut engine,
        "w",
        GameFields { status: vocab::WISHLIST_STATUS.to_string(), style: "card".to_string(), ..game("Jaipur") },
        2,
    );
    let wishes = || Filter { status: vocab::WISHLIST_STATUS.to_string(), ..Filter::default() };

    let view = shelf(&mut engine, Filter::default());
    assert_eq!(names(&view), ["Agricola"]);
    assert_eq!((view.listed, view.total), (1, 2));
    assert_eq!(view.styles.iter().map(|style| style.token.as_str()).collect::<Vec<_>>(), ["euro"]);
    assert!(!view.rows[0].game.wished);
    let wished = shelf(&mut engine, wishes());
    assert_eq!(names(&wished), ["Jaipur"]);
    assert_eq!(wished.listed, 1);
    assert!(wished.rows[0].game.wished);

    engine.handle(Request::BuyGame { id: "w".to_string(), now: 9 }).expect("the game is bought");
    assert!(shelf(&mut engine, wishes()).rows.is_empty());
    let bought = shelf(&mut engine, Filter { sort: "added".to_string(), ..Filter::default() });
    assert_eq!(names(&bought), ["Jaipur", "Agricola"]);
    assert_eq!((bought.rows[0].game.added, bought.rows[0].game.edited), (9, 9));
    assert_eq!(engine.handle(Request::BuyGame { id: "missing".to_string(), now: 9 }).unwrap_err(), Fault::NotFound);
}

#[test]
fn tonight_ranks_what_fits() {
    let mut engine = empty();
    let filler = GameFields {
        liking: "like".to_string(),
        occasions: vec!["filler".to_string()],
        min_minutes: 20,
        ..game("Sushi Go")
    };
    let main = GameFields {
        liking: "love".to_string(),
        occasions: vec!["main".to_string()],
        min_minutes: 120,
        best_players: vec![4],
        ..game("Brass")
    };
    add(&mut engine, "f", filler, 1);
    add(&mut engine, "m", main, 1);
    add(&mut engine, "d", GameFields { liking: "dislike".to_string(), ..game("Monopoly") }, 1);
    add(&mut engine, "w", GameFields { status: "wishlist".to_string(), ..game("Ark Nova") }, 1);
    play(&mut engine, "p1", "m", DAY_MS);
    play(&mut engine, "p2", "f", 95 * DAY_MS);

    let ask = |players: u8, minutes: u16, occasion: &str| Ask {
        players,
        minutes,
        occasion: occasion.to_string(),
        now: 100 * DAY_MS,
    };
    let open = tonight(&mut engine, ask(4, 0, ""));
    assert_eq!(open.owned, 3);
    assert_eq!(open.picks.iter().map(|p| p.game.fields.name.as_str()).collect::<Vec<_>>(), ["Brass", "Sushi Go"]);
    assert_eq!(open.picks[0].reasons, ["best", "love", "stale"]);

    let short = tonight(&mut engine, ask(4, 45, ""));
    assert_eq!(short.picks.len(), 1);
    assert_eq!(short.picks[0].game.fields.name, "Sushi Go");

    let quick = tonight(&mut engine, ask(3, 0, "filler"));
    assert_eq!(quick.picks[0].game.fields.name, "Sushi Go");
    assert_eq!(quick.picks[0].reasons, ["occasion", "like"]);

    assert!(tonight(&mut engine, ask(7, 0, "")).picks.is_empty());
}

#[test]
fn unknown_keys_survive_a_round_trip() {
    let doc = format!(
        r#"{{"format":"{FORMAT}","household":"ours","games":[{{"id":"g1","name":"Azul","rating":9,"edited":5}}],"plays":[{{"id":"p1","gameId":"g1","at":7,"winner":"her"}}]}}"#
    );
    let mut engine = Engine::open(doc.as_bytes()).expect("the home opens");
    add(&mut engine, "g1", game("Azul"), 9);
    let out: serde_json::Value = serde_json::from_str(&export(&mut engine)).expect("the export is JSON");
    assert_eq!(out["household"], "ours");
    assert_eq!(out["games"][0]["rating"], 9);
    assert_eq!(out["games"][0]["maxPlayers"], 4);
    assert_eq!(out["plays"][0]["winner"], "her");
    assert_eq!(out["plays"][0]["at"], 7);
}

#[test]
fn a_home_in_another_format_is_not_opened() {
    assert!(Engine::open(br#"{"format":"tonightweplay-shelf-v9","games":[]}"#).is_err());
    assert!(Engine::open(b"not json").is_err());
    assert!(Engine::open(b"  ").is_ok());
    assert_eq!(Shelf::empty().format, FORMAT);
}

#[test]
fn restore_merges_two_shelves() {
    let mut mine = empty();
    add(&mut mine, "shared", game("Azul"), 10);
    add(&mut mine, "mine", game("Cascadia"), 10);
    add(&mut mine, "gone", game("Risk"), 10);
    play(&mut mine, "old-play", "gone", 11);

    let mut hers = Engine::open(export(&mut mine).as_bytes()).expect("her copy opens");
    add(&mut hers, "shared", GameFields { liking: "love".to_string(), ..game("Azul") }, 20);
    add(&mut hers, "hers", game("Wingspan"), 20);
    play(&mut hers, "her-play", "shared", 21);
    hers.handle(Request::DeleteGame { id: "gone".to_string(), now: 22 }).expect("she deletes it");

    add(&mut mine, "mine", GameFields { weight: 3, ..game("Cascadia") }, 30);

    let summary = restore(&mut mine, export(&mut hers), "merge");
    assert_eq!((summary.games_added, summary.games_updated, summary.games_removed), (1, 1, 1));
    assert_eq!((summary.plays_added, summary.plays_removed), (1, 1));
    let view = shelf(&mut mine, Filter::default());
    assert_eq!(names(&view), ["Azul", "Cascadia", "Wingspan"]);
    assert_eq!(view.rows[0].game.fields.liking, "love");
    assert_eq!(view.rows[0].game.plays, 1);
    assert_eq!(view.rows[1].game.fields.weight, 3);

    let again = restore(&mut mine, export(&mut hers), "merge");
    assert_eq!((again.games_added, again.games_updated, again.games_removed), (0, 0, 0));
    assert_eq!(names(&shelf(&mut mine, Filter::default())), ["Azul", "Cascadia", "Wingspan"]);
}

#[test]
fn a_deleted_game_stays_deleted_when_an_older_backup_is_restored() {
    let mut engine = empty();
    add(&mut engine, "g", game("Risk"), 10);
    let backup = export(&mut engine);
    engine.handle(Request::DeleteGame { id: "g".to_string(), now: 20 }).expect("the delete lands");
    let summary = restore(&mut engine, backup.clone(), "merge");
    assert_eq!(summary.games, 0);

    let replaced = restore(&mut engine, backup, "replace");
    assert_eq!(replaced.games, 1);
}

#[test]
fn a_backup_that_cannot_be_read_changes_nothing() {
    let mut engine = empty();
    add(&mut engine, "g", game("Azul"), 10);
    for doc in ["", "{", r#"{"format":"something-else"}"#] {
        let refused = engine.handle(Request::Restore { doc: doc.to_string(), mode: "replace".to_string() });
        assert_eq!(refused, Err(Fault::Unreadable));
    }
    let doc = export(&mut engine);
    let refused = engine.handle(Request::Restore { doc, mode: "sideways".to_string() });
    assert_eq!(refused, Err(Fault::BadRequest));
    assert_eq!(names(&shelf(&mut engine, Filter::default())), ["Azul"]);
}

#[test]
fn requests_arrive_as_camel_case_json() {
    let request: Request =
        serde_json::from_str(r#"{"op":"logPlay","id":"p","gameId":"g","now":7}"#).expect("the request parses");
    assert!(matches!(request, Request::LogPlay { ref game_id, .. } if game_id == "g"));
    let bare: Request = serde_json::from_str(r#"{"op":"shelf","filter":{}}"#).expect("an empty filter parses");
    assert_eq!(bare, Request::Shelf { filter: Filter::default() });
}

type MedalRow = (u8, bool, Vec<(u32, Vec<String>)>);

#[test]
fn the_shelf_counts_games_by_class_and_good_player_count() {
    let mut engine = empty();
    let timed = |name: &str, minutes: u16, best: &[u8]| GameFields {
        max_minutes: minutes,
        min_minutes: minutes,
        max_players: 10,
        best_players: best.to_vec(),
        ..game(name)
    };
    add(&mut engine, "a", timed("Patchwork", 30, &[2]), 1);
    add(&mut engine, "b", timed("Acquire", 90, &[3, 4]), 2);
    add(&mut engine, "c", GameFields { occasions: vec!["pair".to_string()], ..timed("Dominion", 45, &[3]) }, 3);
    add(&mut engine, "d", GameFields { occasions: vec!["filler".to_string()], ..timed("Tsuro", 60, &[4]) }, 4);
    add(&mut engine, "e", timed("Pit", 20, &[8, 9]), 5);
    add(&mut engine, "f", timed("Unknown best", 20, &[]), 6);
    add(&mut engine, "g", timed("Unknown time", 0, &[4]), 7);
    add(&mut engine, "h", GameFields { status: "gone".to_string(), ..timed("Sold", 20, &[2]) }, 8);

    add(&mut engine, "i", timed("Lost Cities", 30, &[2]), 9);
    add(&mut engine, "j", timed("Targi", 25, &[2]), 10);

    let spread = shelf(&mut engine, Filter::default()).spread;
    let rows: Vec<MedalRow> = spread
        .rows
        .into_iter()
        .map(|r| {
            (
                r.players,
                r.more,
                r.cells
                    .into_iter()
                    .map(|c| {
                        let mut names: Vec<String> = c.games.into_iter().map(|g| g.name).collect();
                        names.sort();
                        (c.count, names)
                    })
                    .collect(),
            )
        })
        .collect();
    let cell = |names: &[&str]| (names.len() as u32, names.iter().map(|n| n.to_string()).collect::<Vec<_>>());
    assert_eq!(
        rows,
        [
            (2, false, vec![cell(&["Lost Cities", "Patchwork", "Targi"]), cell(&["Dominion"])]),
            (3, false, vec![cell(&[]), cell(&["Acquire", "Dominion"])]),
            (4, false, vec![cell(&["Tsuro"]), cell(&["Acquire"])]),
            (5, false, vec![cell(&[]), cell(&[])]),
            (6, false, vec![cell(&[]), cell(&[])]),
            (7, true, vec![cell(&["Pit"]), cell(&[])]),
        ]
    );
    assert_eq!((spread.unplaced, spread.untimed, spread.short_minutes, spread.places), (1, 1, 30, 3));
    assert_eq!(vocab::CLASS_TOKENS, vocab::CLASSES.iter().map(|c| c.token).collect::<Vec<_>>());
}

#[test]
fn a_crowded_place_draws_games_by_our_liking_then_the_bgg_rating() {
    let mut engine = empty();
    let pair = |name: &str, liking: &str, rating: f32| GameFields {
        min_minutes: 20,
        max_minutes: 20,
        best_players: vec![2],
        liking: liking.to_string(),
        bgg_rating: rating,
        ..game(name)
    };
    add(&mut engine, "a", pair("Loved", "love", 5.0), 1);
    add(&mut engine, "b", pair("Fine", "ok", 9.0), 1);
    add(&mut engine, "c", pair("Rated high", "", 8.0), 1);
    add(&mut engine, "d", pair("Rated low", "", 4.0), 1);
    add(&mut engine, "e", pair("Unrated", "", 0.0), 1);
    add(&mut engine, "f", pair("Awful", "dislike", 9.5), 1);

    let mut drawn = |seed: u32| -> Vec<String> {
        let view = shelf(&mut engine, Filter { seed, ..Filter::default() });
        assert_eq!(view.spread.rows[0].cells[0].count, 6);
        view.spread.rows[0].cells[0].games.iter().map(|g| g.name.clone()).collect()
    };
    assert_eq!(drawn(7), drawn(7));
    let draws: Vec<Vec<String>> = (0..400).map(&mut drawn).collect();
    let times = |name: &str| draws.iter().filter(|names| names.iter().any(|n| n == name)).count();
    assert!(draws.iter().all(|names| names.len() == 3));
    assert!(draws.iter().any(|names| names != &draws[0]));
    assert_eq!(times("Awful"), 0);
    assert!(times("Loved") > times("Fine"));
    assert!(times("Fine") > times("Rated high"));
    assert!(times("Rated high") > times("Unrated"));
    assert!(times("Unrated") > times("Rated low"));
    assert!(times("Rated low") > 0);
}

#[test]
fn a_retired_game_key_is_dropped_when_a_document_opens() {
    let doc =
        format!(r#"{{"format":"{FORMAT}","games":[{{"id":"a","name":"Azul","themes":["Tiles"],"shelfSpot":"top"}}]}}"#);
    let mut engine = Engine::open(doc.as_bytes()).expect("the document opens");
    let out = export(&mut engine);
    assert!(!out.contains("themes"), "{out}");
    assert!(out.contains("shelfSpot"), "{out}");
}

#[test]
fn a_style_on_the_shelf_is_counted_among_the_games_that_fit_and_can_be_dropped() {
    let mut engine = empty();
    let styled =
        |name: &str, style: &str, most: u8| GameFields { style: style.to_string(), max_players: most, ..game(name) };
    add(&mut engine, "a", styled("Agricola", "euro", 4), 1);
    add(&mut engine, "b", styled("Codenames", "party", 8), 1);
    add(&mut engine, "c", styled("Wavelength", "party", 12), 1);
    add(&mut engine, "d", game("Plain"), 1);
    let counted = |view: &ShelfView| view.styles.iter().map(|s| (s.token.clone(), s.count)).collect::<Vec<_>>();
    let pair = |token: &str, count: u32| (token.to_string(), count);
    let open = shelf(&mut engine, Filter::default());
    assert_eq!(counted(&open), [pair("euro", 1), pair("party", 2), pair(vocab::NO_STYLE, 1)]);
    let dropped = Filter { players: 6, without_styles: vec!["party".to_string()], ..Filter::default() };
    let six = shelf(&mut engine, dropped);
    assert_eq!(counted(&six), [pair("euro", 0), pair("party", 2), pair(vocab::NO_STYLE, 0)]);
    assert!(six.rows.is_empty());
    let four = shelf(&mut engine, Filter { without_styles: vec!["party".to_string()], ..Filter::default() });
    assert_eq!(names(&four), ["Agricola", "Plain"]);
    let only = vec!["party".to_string(), vocab::NO_STYLE.to_string()];
    assert_eq!(names(&shelf(&mut engine, Filter { without_styles: only, ..Filter::default() })), ["Agricola"]);
}

#[test]
fn a_game_keeps_its_image_and_only_an_embedded_one_is_shown() {
    let doc = format!(
        r#"{{"format":"{FORMAT}","games":[{{"id":"a","name":"Azul","image":"data:image/jpeg;base64,AAAA"}},{{"id":"b","name":"Risk","image":"https://example.com/risk.jpg"}},{{"id":"c","name":"Pit"}}]}}"#
    );
    let mut engine = Engine::open(doc.as_bytes()).expect("the document opens");
    add(&mut engine, "a", game("Azul"), 5);
    let shown = match engine.handle(Request::Images).expect("the images answer") {
        Answer::Images(found) => found.images,
        other => panic!("not images: {other:?}"),
    };
    assert_eq!(shown.into_iter().collect::<Vec<_>>(), [("a".to_string(), "data:image/jpeg;base64,AAAA".to_string())]);
    let out = export(&mut engine);
    assert!(out.contains("data:image/jpeg;base64,AAAA") && out.contains("https://example.com/risk.jpg"), "{out}");
    assert_eq!(out.matches(r#""image""#).count(), 2, "{out}");
}

#[test]
fn the_shelf_sorts_by_bgg_rating_with_the_unrated_last() {
    let mut engine = empty();
    add(&mut engine, "a", GameFields { bgg_rating: 7.74, liking: "love".to_string(), ..game("Azul") }, 1);
    add(&mut engine, "b", GameFields { bgg_rating: 8.6, ..game("Brass") }, 1);
    add(&mut engine, "c", game("Aardvark"), 1);
    add(&mut engine, "d", GameFields { bgg_rating: 7.7, ..game("Agricola") }, 1);
    let view = shelf(&mut engine, Filter { sort: "rating".to_string(), ..Filter::default() });
    assert_eq!(names(&view), ["Brass", "Agricola", "Azul", "Aardvark"]);
    assert!(view.rows.iter().all(|row| row.reasons.is_empty()));
    assert!(export(&mut engine).contains(r#""bggRating":7.7"#));
    assert_eq!(vocab::SORTS[0], "rating");
}

#[test]
fn the_shelf_ranks_by_fit_and_says_why() {
    let mut engine = empty();
    add(&mut engine, "a", GameFields { liking: "like".to_string(), ..game("Azul") }, 1);
    add(&mut engine, "b", GameFields { liking: "love".to_string(), best_players: vec![4], ..game("Brass") }, 1);
    add(&mut engine, "c", GameFields { liking: "dislike".to_string(), ..game("Aardvark") }, 1);
    add(&mut engine, "d", GameFields { min_minutes: 120, max_minutes: 120, ..game("Long") }, 1);
    let fit =
        |players: u8, minutes: u16| Filter { sort: "fit".to_string(), players, minutes, now: 5, ..Filter::default() };
    let view = shelf(&mut engine, fit(4, 0));
    assert_eq!(names(&view), ["Brass", "Azul", "Long", "Aardvark"]);
    assert_eq!(view.rows[0].reasons, ["best", "love", "new"]);
    assert!(view.rows[3].reasons.is_empty());
    assert_eq!(names(&shelf(&mut engine, fit(4, 60))), ["Brass", "Azul", "Aardvark"]);
    let by_name = shelf(&mut engine, Filter { players: 4, ..Filter::default() });
    assert!(by_name.rows.iter().all(|row| row.reasons.is_empty()));
    assert_eq!(vocab::SORTS, ORDERS.iter().map(|o| o.token).collect::<Vec<_>>());
}

#[test]
fn a_count_marked_not_good_is_never_offered() {
    let mut engine = empty();
    let fields = GameFields {
        best_players: vec![2, 3],
        bad_players: vec![2, 9],
        occasions: vec!["pair".to_string()],
        max_minutes: 20,
        ..game("Codenames")
    };
    add(&mut engine, "a", fields, 1);
    let view = shelf(&mut engine, Filter::default());
    assert_eq!(view.rows[0].game.fields.bad_players, [2]);
    assert_eq!(view.rows[0].game.fields.best_players, [3]);
    assert_eq!(view.spread.rows[0].cells[0].count, 0);
    assert_eq!(view.spread.rows[1].cells[0].count, 1);
    assert!(shelf(&mut engine, Filter { players: 2, ..Filter::default() }).rows.is_empty());
    assert_eq!(shelf(&mut engine, Filter { players: 3, ..Filter::default() }).rows.len(), 1);
    let ask = Ask { players: 2, minutes: 0, occasion: String::new(), now: 5 };
    assert!(tonight(&mut engine, ask).picks.is_empty());
}

const BOX: &str = "data:image/jpeg;base64,/9j/4AAQSkZJRgABAQ==";
const AZUL: &str = "11111111-1111-4111-8111-111111111111";
const REEF: &str = "22222222-2222-4222-8222-222222222222";

fn shared(engine: &mut Engine, request: Request) -> Result<Answer, Fault> {
    engine.handle(request)
}

fn stored(engine: &mut Engine, stored: &str, incoming: &str) -> Result<Stored, Fault> {
    let request = Request::ShareStore { stored: stored.to_string(), incoming: incoming.to_string(), now: 100 };
    match shared(engine, request)? {
        Answer::Stored(stored) => Ok(stored),
        other => panic!("not a stored shelf: {other:?}"),
    }
}

fn merged(engine: &mut Engine, remote: &str, images: &[(&str, &str)], have: &[String]) -> ShareMerged {
    let images = images.iter().map(|(tag, image)| (tag.to_string(), image.to_string())).collect();
    match shared(engine, Request::ShareMerge { remote: remote.to_string(), images, have: have.to_vec() }) {
        Ok(Answer::ShareMerged(merged)) => merged,
        other => panic!("the shelf did not merge: {other:?}"),
    }
}

fn pictured(id: &str, name: &str, image: &str) -> Engine {
    let doc = format!(
        r#"{{"format":"{FORMAT}","games":[{{"id":"{id}","name":"{name}","edited":5,"image":"{image}","rating":9}}],"household":"ours"}}"#
    );
    Engine::open(doc.as_bytes()).expect("the shelf opens")
}

#[test]
fn a_shelf_is_stored_with_only_what_the_format_names() {
    let mut worker = empty();
    let slim = |game: &str| format!(r#"{{"format":"{FORMAT}","games":[{game}],"motd":"hello"}}"#);
    let kept = stored(
        &mut worker,
        "",
        &slim(&format!(r#"{{"id":"{AZUL}","name":" Azul ","notes":"a long story","colour":"blue","edited":5}}"#)),
    )
    .expect("a clean shelf is stored");
    assert!(kept.changed);
    assert!(kept.doc.contains(r#""name":"Azul""#));
    for dropped in ["notes", "a long story", "colour", "motd"] {
        assert!(!kept.doc.contains(dropped), "{dropped} was stored");
    }
    assert!(!stored(&mut worker, &kept.doc, &kept.doc).expect("the same shelf is read").changed);

    let refused = |game: String| stored(&mut empty(), "", &slim(&game)).expect_err("the shelf is refused");
    assert_eq!(refused(r#"{"id":"azul","name":"Azul"}"#.to_string()), Fault::Invalid("id"));
    assert_eq!(refused(format!(r#"{{"id":"{AZUL}","name":"{}"}}"#, "a".repeat(81))), Fault::Invalid("name"));
    assert_eq!(refused(format!(r#"{{"id":"{AZUL}","name":"A\u0000zul"}}"#)), Fault::Invalid("name"));
    assert_eq!(refused(format!(r#"{{"id":"{AZUL}","name":"Azul","style":"epic"}}"#)), Fault::Invalid("style"));
    assert_eq!(refused(format!(r#"{{"id":"{AZUL}","name":"Azul","image":"{BOX}"}}"#)), Fault::Invalid("image"));
    assert_eq!(
        refused(format!(r#"{{"id":"{AZUL}","name":"Azul","subcategories":["{}"]}}"#, "b".repeat(41))),
        Fault::Invalid("subcategories")
    );
    assert_eq!(stored(&mut empty(), "", r#"{"format":"other"}"#).expect_err("another format"), Fault::Unreadable);
    let ahead = 100 + share::CLOCK_SLACK_MS + 1;
    assert_eq!(refused(format!(r#"{{"id":"{AZUL}","name":"Azul","edited":{ahead}}}"#)), Fault::Invalid("stamp"));
    let buried = format!(r#"{{"format":"{FORMAT}","tombstones":[{{"id":"{AZUL}","deleted":{ahead}}}]}}"#);
    assert_eq!(stored(&mut empty(), "", &buried).expect_err("a stone from the future"), Fault::Invalid("stamp"));

    let many = |from: usize| {
        let games: Vec<String> = (from..from + share::MOST_GAMES)
            .map(|n| format!(r#"{{"id":"00000000-0000-4000-8000-{n:012}","name":"Game {n}"}}"#))
            .collect();
        format!(r#"{{"format":"{FORMAT}","games":[{}]}}"#, games.join(","))
    };
    let full = stored(&mut empty(), "", &many(0)).expect("a full shelf is stored");
    assert_eq!(stored(&mut empty(), &full.doc, &many(1)).expect_err("one game too many"), Fault::Invalid("size"));
}

#[test]
fn only_a_small_real_image_is_tagged() {
    let tag = |image: &str| shared(&mut empty(), Request::ShareImage { image: image.to_string() });
    assert_eq!(tag(BOX), Ok(Answer::Tagged(Tagged { tag: share::image_tag(BOX) })));
    assert!(share::is_tag(&share::image_tag(BOX)));
    assert_eq!(tag("data:text/plain;base64,aGVsbG8="), Err(Fault::Invalid("image")));
    assert_eq!(tag("data:image/jpeg;base64,aGVsbG8="), Err(Fault::Invalid("image")));
    assert_eq!(tag("data:image/jpeg;base64,/9j/ hello there"), Err(Fault::Invalid("image")));
    let large = format!("{BOX}{}", "A".repeat(share::LARGEST_IMAGE));
    assert_eq!(tag(&large), Err(Fault::Invalid("image")));
}

#[test]
fn two_devices_sharing_a_shelf_end_up_alike() {
    let mut worker = empty();
    let mut mine = pictured(AZUL, "Azul", BOX);
    let mut hers = empty();
    add(&mut hers, REEF, game("Reef"), 7);

    let first = merged(&mut mine, &format!(r#"{{"format":"{FORMAT}"}}"#), &[], &[]);
    assert!(first.ahead && !first.changed);
    assert_eq!(first.upload.len(), 1);
    assert!(!first.doc.contains(BOX) && !first.doc.contains("household") && !first.doc.contains("rating"));
    let tag = first.upload[0].tag.clone();
    let kept = stored(&mut worker, "", &first.doc).expect("my shelf is stored");
    assert_eq!(kept.tags, std::slice::from_ref(&tag));

    let plan = match shared(&mut hers, Request::SharePlan { remote: kept.doc.clone() }) {
        Ok(Answer::SharePlan(plan)) => plan,
        other => panic!("no plan: {other:?}"),
    };
    assert_eq!(plan.fetch, std::slice::from_ref(&tag));
    let missing = shared(
        &mut hers,
        Request::ShareMerge { remote: kept.doc.clone(), images: Default::default(), have: vec![tag.clone()] },
    );
    assert_eq!(missing, Err(Fault::Invalid("image")));
    let second = merged(&mut hers, &kept.doc, &[(&tag, BOX)], std::slice::from_ref(&tag));
    assert!(second.changed && second.ahead && second.upload.is_empty());
    assert!(export(&mut hers).contains(BOX));
    let both = stored(&mut worker, &kept.doc, &second.doc).expect("her shelf is stored");
    assert!(both.changed);

    let third = merged(&mut mine, &both.doc, &[], std::slice::from_ref(&tag));
    assert!(third.changed && !third.ahead);
    assert_eq!(names(&shelf(&mut mine, Filter::default())), ["Azul", "Reef"]);
    assert!(export(&mut mine).contains(BOX) && export(&mut mine).contains("household"));
    let settled = merged(&mut hers, &both.doc, &[], std::slice::from_ref(&tag));
    assert!(!settled.changed && !settled.ahead);
}

#[test]
fn a_link_is_drawn_as_a_qr_code() {
    let draw = |text: &str| share::qr(text);
    let short = draw("https://example.org/#/join/abc").expect("a link is drawn");
    let long = draw(&format!("https://example.org/#/join/{}", "a".repeat(200))).expect("a long link is drawn");
    assert_eq!((short.size - 21) % 4, 0);
    assert!(long.size > short.size);
    assert!(short.path.starts_with("M0 0h1v1h-1z"));
    assert_eq!(short.quiet, share::QR_QUIET);
    assert_ne!(short.path, draw("https://example.org/#/join/abd").expect("another link is drawn").path);
    assert_eq!(draw(&"a".repeat(5000)).expect_err("too long to draw"), Fault::Invalid("text"));
}

#[test]
fn a_shared_link_names_the_game() {
    let page = "https://boardgamegeek.com/boardgame/266192/wingspan";
    assert_eq!(link::name("", page, ""), "Wingspan");
    assert_eq!(
        link::name("", "", "https://www.boardgamegeek.com/boardgame/420087/a-wild-venture?ref=1#stats"),
        "A Wild Venture"
    );
    assert_eq!(link::name("", &format!("Look at this one\n{page}"), ""), "Wingspan");
    assert_eq!(
        link::name("Istanbul: Mocha & Baksheesh | Board Game | BoardGameGeek", page, ""),
        "Istanbul: Mocha & Baksheesh"
    );
    assert_eq!(link::name(page, page, page), "Wingspan");
    assert_eq!(link::name("", "  Forest   Shuffle \n second line", ""), "Forest Shuffle");
    assert_eq!(link::name("", "https://boardgamegeek.com/boardgame/266192", ""), "");
    assert_eq!(link::name("", "https://example.org/boardgame/266192/wingspan", ""), "");
    assert_eq!(link::name("", "", ""), "");
    assert_eq!(link::name("", &"a".repeat(200), "").chars().count(), share::LONGEST_NAME);
    assert_eq!(
        link::canonical("see http://www.BoardGameGeek.com/boardgame/266192/Wingspan/credits?x=1").as_deref(),
        Some(page)
    );
    assert_eq!(link::canonical("https://boardgamegeek.com/boardgame/266192/%3Cb%3E"), None);
    assert_eq!(link::canonical("https://boardgamegeek.com/boardgame"), None);
    assert_eq!(link::canonical("javascript:alert(1)"), None);
    assert!(link::same(page, "https://boardgamegeek.com/boardgame/266192"));
    assert!(!link::same(page, "https://boardgamegeek.com/boardgame/266193/wingspan"));
    assert!(!link::same("", ""));
    assert_eq!(link::SITE_TOKENS, link::SITES.iter().map(|site| site.token).collect::<Vec<_>>());
}

fn wish(engine: &mut Engine, id: &str, title: &str, text: &str, now: i64) -> Result<Wished, Fault> {
    let asked =
        Request::Wish { id: id.to_string(), title: title.to_string(), text: text.to_string(), url: String::new(), now };
    engine.handle(asked).map(|answer| match answer {
        Answer::Wished(wished) => wished,
        other => panic!("not a wish: {other:?}"),
    })
}

#[test]
fn a_link_adds_a_wished_game_once_and_keeps_the_link() {
    let mut engine = empty();
    let page = "https://boardgamegeek.com/boardgame/266192/wingspan";
    let first = wish(&mut engine, "a", "", &format!("{page}?from=share"), 10).expect("the link is wished");
    assert_eq!(first, Wished { id: "a".to_string(), name: "Wingspan".to_string(), added: true });
    let again =
        wish(&mut engine, "b", "", "https://www.boardgamegeek.com/boardgame/266192", 20).expect("the link is known");
    assert_eq!(again, Wished { id: "a".to_string(), name: "Wingspan".to_string(), added: false });
    assert_eq!(engine.shelf().games.len(), 1);
    let kept = &engine.shelf().games[0];
    assert_eq!(
        (kept.fields.status.as_str(), kept.fields.link.as_str(), kept.added),
        (vocab::WISHLIST_STATUS, page, 10)
    );
    match engine.handle(Request::Game { id: "a".to_string() }).expect("the game answers") {
        Answer::Game(detail) => assert_eq!((detail.link.as_str(), detail.site.as_str()), (page, "bgg")),
        other => panic!("not a game: {other:?}"),
    }
    assert_eq!(wish(&mut engine, "c", "", "https://example.org/some/page", 30), Err(Fault::Invalid("link")));
    assert_eq!(wish(&mut engine, "", "", page, 30), Err(Fault::BadRequest));
    let typed = wish(&mut engine, "d", "", "Forest Shuffle", 40).expect("a name is wished");
    assert_eq!((typed.name.as_str(), typed.added), ("Forest Shuffle", true));
    assert_eq!(engine.shelf().games[1].fields.link, "");
}

#[test]
fn a_game_keeps_only_a_link_to_a_known_site() {
    let mut engine = empty();
    let linked = |link: &str| GameFields { link: link.to_string(), ..game("Wingspan") };
    let save = |engine: &mut Engine, link: &str| {
        engine.handle(Request::SaveGame { id: "a".to_string(), fields: linked(link), now: 1 })
    };
    assert_eq!(save(&mut engine, "javascript:alert(1)"), Err(Fault::Invalid("link")));
    assert_eq!(save(&mut engine, "https://example.org/boardgame/1/x"), Err(Fault::Invalid("link")));
    save(&mut engine, " http://www.boardgamegeek.com/boardgame/266192/wingspan/ratings ").expect("the link is kept");
    assert_eq!(engine.shelf().games[0].fields.link, "https://boardgamegeek.com/boardgame/266192/wingspan");
    let restored =
        r#"{"format":"tonightweplay-shelf-v1","games":[{"id":"z","name":"Trap","link":"javascript:alert(1)"}]}"#;
    let mut opened = Engine::open(restored.as_bytes()).expect("the shelf opens");
    match opened.handle(Request::Game { id: "z".to_string() }).expect("the game answers") {
        Answer::Game(detail) => assert_eq!((detail.link.as_str(), detail.site.as_str()), ("", "")),
        other => panic!("not a game: {other:?}"),
    }
}
