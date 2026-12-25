use std::collections::BTreeMap;

pub type Strings = BTreeMap<String, String>;

pub struct Language {
    pub code: &'static str,
    pub endonym: &'static str,
    pub rtl: bool,
    pub catalog: &'static str,
}

pub struct Catalogue {
    languages: &'static [Language],
    tables: Vec<Strings>,
}

pub fn format(template: &str, args: &[(&str, &str)]) -> String {
    if !template.contains('{') {
        return template.to_string();
    }
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        match after.find('}') {
            Some(end) => {
                let name = &after[..end];
                match args.iter().find(|(key, _)| *key == name) {
                    Some((_, value)) => out.push_str(value),
                    None => {
                        out.push('{');
                        out.push_str(name);
                        out.push('}');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push('{');
                out.push_str(after);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

impl Catalogue {
    pub fn new(languages: &'static [Language]) -> Result<Catalogue, String> {
        if languages.is_empty() {
            return Err("a catalogue needs a source language".to_string());
        }
        let mut tables = Vec::with_capacity(languages.len());
        for language in languages {
            let table: Strings = serde_json::from_str(language.catalog)
                .map_err(|e| format!("the {} catalogue is not an object of strings: {e}", language.code))?;
            tables.push(table);
        }
        Ok(Catalogue { languages, tables })
    }

    pub fn languages(&self) -> &'static [Language] {
        self.languages
    }

    pub fn source(&self) -> &'static str {
        self.languages[0].code
    }

    fn index(&self, code: &str) -> usize {
        self.languages.iter().position(|l| l.code == code).unwrap_or(0)
    }

    pub fn shipped(&self, tag: &str) -> Option<&'static str> {
        let tag = tag.trim().to_lowercase().replace('_', "-");
        let base = tag.split('-').next().unwrap_or("");
        let exact = self.languages.iter().find(|l| l.code.to_lowercase() == tag);
        exact.or_else(|| self.languages.iter().find(|l| l.code.to_lowercase() == base)).map(|l| l.code)
    }

    pub fn resolve(&self, chosen: &str, device: &str) -> &'static str {
        self.shipped(chosen).or_else(|| self.shipped(device)).unwrap_or(self.source())
    }

    pub fn language(&self, code: &str) -> &'static Language {
        &self.languages[self.index(code)]
    }

    pub fn strings(&self, code: &str) -> Strings {
        let mut merged = self.tables[0].clone();
        let at = self.index(code);
        if at != 0 {
            merged.extend(self.tables[at].iter().map(|(k, v)| (k.clone(), v.clone())));
        }
        merged
    }

    pub fn has(&self, id: &str) -> bool {
        self.tables[0].contains_key(id)
    }

    pub fn template(&self, code: &str, id: &str) -> Option<&str> {
        self.tables[self.index(code)].get(id).or_else(|| self.tables[0].get(id)).map(String::as_str)
    }

    pub fn t(&self, code: &str, id: &str, args: &[(&str, &str)]) -> String {
        self.template(code, id).map_or_else(|| id.to_string(), |template| format(template, args))
    }

    pub fn plural(&self, code: &str, id_one: &str, id_other: &str, n: u64, args: &[(&str, &str)]) -> String {
        let count = n.to_string();
        let mut all: Vec<(&str, &str)> = vec![("n", &count)];
        all.extend_from_slice(args);
        self.t(code, if n == 1 { id_one } else { id_other }, &all)
    }

    pub fn missing(&self, code: &str) -> Vec<String> {
        let table = &self.tables[self.index(code)];
        self.tables[0].keys().filter(|key| !table.contains_key(*key)).cloned().collect()
    }

    pub fn strays(&self, code: &str) -> Vec<String> {
        self.tables[self.index(code)].keys().filter(|key| !self.tables[0].contains_key(*key)).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANGUAGES: &[Language] = &[
        Language {
            code: "en",
            endonym: "English",
            rtl: false,
            catalog: r#"{"hello":"Hello, {name}","plays.one":"{n} play","plays.other":"{n} plays","only":"Only English"}"#,
        },
        Language {
            code: "fr",
            endonym: "Français",
            rtl: false,
            catalog: r#"{"hello":"Bonjour, {name}","plays.one":"{n} partie","plays.other":"{n} parties","extra":"En trop"}"#,
        },
    ];

    #[test]
    fn a_template_is_filled_by_name() {
        assert_eq!(format("{a} and {b}", &[("b", "two"), ("a", "one")]), "one and two");
        assert_eq!(format("{missing} stays", &[]), "{missing} stays");
        assert_eq!(format("an open { brace", &[]), "an open { brace");
    }

    #[test]
    fn a_language_falls_back_to_the_source() {
        let catalogue = Catalogue::new(LANGUAGES).expect("the catalogues parse");
        assert_eq!(catalogue.t("fr", "hello", &[("name", "Ada")]), "Bonjour, Ada");
        assert_eq!(catalogue.t("fr", "only", &[]), "Only English");
        assert_eq!(catalogue.t("fr", "nowhere", &[]), "nowhere");
        assert_eq!(catalogue.plural("fr", "plays.one", "plays.other", 3, &[]), "3 parties");
        assert_eq!(catalogue.plural("en", "plays.one", "plays.other", 1, &[]), "1 play");
        assert_eq!(catalogue.strings("fr")["only"], "Only English");
        assert_eq!(catalogue.missing("fr"), ["only"]);
        assert_eq!(catalogue.strays("fr"), ["extra"]);
    }

    #[test]
    fn the_language_is_the_chosen_one_then_the_device_then_the_source() {
        let catalogue = Catalogue::new(LANGUAGES).expect("the catalogues parse");
        assert_eq!(catalogue.resolve("fr", "en-CA"), "fr");
        assert_eq!(catalogue.resolve("", "fr_CA"), "fr");
        assert_eq!(catalogue.resolve("tlh", "de-DE"), "en");
    }
}
