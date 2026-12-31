use crate::share::LONGEST_NAME;

pub struct Site {
    pub host: &'static str,
    pub slug_at: usize,
}

pub const SITES: &[Site] = &[Site { host: "boardgamegeek.com", slug_at: 2 }];

pub const TITLE_BREAK: &str = " | ";
pub const SCHEMES: &[&str] = &["https://", "http://"];
pub const HOST_PREFIX: &str = "www.";
pub const SLUG_BREAK: char = '-';

fn link(text: &str) -> Option<&str> {
    text.split_whitespace().find_map(|word| SCHEMES.iter().find_map(|scheme| word.strip_prefix(scheme)))
}

fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

fn slug(address: &str) -> Option<String> {
    let mut parts = address.split(['?', '#']).next()?.split('/');
    let host = parts.next()?;
    let host = host.strip_prefix(HOST_PREFIX).unwrap_or(host);
    let site = SITES.iter().find(|site| site.host.eq_ignore_ascii_case(host))?;
    let slug = parts.nth(site.slug_at)?;
    if !slug.chars().all(|c| c.is_ascii_alphanumeric() || c == SLUG_BREAK) {
        return None;
    }
    Some(slug.split(SLUG_BREAK).map(capital).collect::<Vec<_>>().join(" "))
}

fn tidy(text: &str) -> String {
    let kept: String = text.chars().filter(|c| c.is_whitespace() || !c.is_control()).collect();
    let joined = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.chars().take(LONGEST_NAME).collect::<String>().trim_end().to_string()
}

pub fn name(title: &str, text: &str, url: &str) -> String {
    let heading = title.split(TITLE_BREAK).next().unwrap_or_default();
    let line = text.lines().next().unwrap_or_default();
    let words = |plain: &str| Some(tidy(plain)).filter(|name| !name.is_empty() && link(plain).is_none());
    words(heading)
        .or_else(|| [url, text].into_iter().filter_map(link).find_map(slug))
        .or_else(|| words(line))
        .unwrap_or_default()
}
