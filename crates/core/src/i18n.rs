use std::sync::OnceLock;

use kit_catalogue::{Catalogue, Language};

pub const LANGUAGES: &[Language] =
    &[Language { code: "en", endonym: "English", rtl: false, catalog: include_str!("i18n/en.json") }];

pub fn catalogue() -> &'static Catalogue {
    static CATALOGUE: OnceLock<Catalogue> = OnceLock::new();
    CATALOGUE.get_or_init(|| Catalogue::new(LANGUAGES).expect("every shipped catalogue is an object of strings"))
}
