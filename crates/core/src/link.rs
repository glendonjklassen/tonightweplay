use crate::share::LONGEST_NAME;

pub struct Site {
    pub token: &'static str,
    pub host: &'static str,
    pub slug_at: usize,
}

pub const SITES: &[Site] = &[Site { token: "bgg", host: "boardgamegeek.com", slug_at: 2 }];

pub const SITE_TOKENS: &[&str] = &["bgg"];

pub const TITLE_BREAK: &str = " | ";
pub const SCHEMES: &[&str] = &["https://", "http://"];
pub const SAFE_SCHEME: &str = "https://";
pub const HOST_PREFIX: &str = "www.";
pub const SLUG_BREAK: char = '-';

struct Found {
    site: &'static Site,
    parts: Vec<String>,
}

impl Found {
    fn address(&self) -> String {
        format!("{SAFE_SCHEME}{}/{}", self.site.host, self.parts.join("/"))
    }

    fn key(&self) -> &[String] {
        &self.parts[..self.site.slug_at]
    }

    fn name(&self) -> Option<String> {
        let slug = self.parts.get(self.site.slug_at)?;
        Some(slug.split(SLUG_BREAK).map(capital).collect::<Vec<_>>().join(" "))
    }
}

fn address(text: &str) -> Option<&str> {
    text.split_whitespace().find_map(|word| SCHEMES.iter().find_map(|scheme| word.strip_prefix(scheme)))
}

fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

fn find(text: &str) -> Option<Found> {
    let mut parts = address(text)?.split(['?', '#']).next()?.split('/');
    let host = parts.next()?;
    let host = host.strip_prefix(HOST_PREFIX).unwrap_or(host);
    let site = SITES.iter().find(|site| site.host.eq_ignore_ascii_case(host))?;
    let parts: Vec<String> =
        parts.filter(|part| !part.is_empty()).take(site.slug_at + 1).map(str::to_ascii_lowercase).collect();
    let plain = parts.iter().all(|part| part.chars().all(|c| c.is_ascii_alphanumeric() || c == SLUG_BREAK));
    (plain && parts.len() >= site.slug_at).then_some(Found { site, parts })
}

fn tidy(text: &str) -> String {
    let kept: String = text.chars().filter(|c| c.is_whitespace() || !c.is_control()).collect();
    let joined = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.chars().take(LONGEST_NAME).collect::<String>().trim_end().to_string()
}

pub fn canonical(text: &str) -> Option<String> {
    find(text).map(|found| found.address())
}

pub fn site(link: &str) -> &'static str {
    find(link).map_or("", |found| found.site.token)
}

pub fn same(a: &str, b: &str) -> bool {
    match (find(a), find(b)) {
        (Some(a), Some(b)) => a.site.token == b.site.token && a.key() == b.key(),
        _ => false,
    }
}

pub fn name(title: &str, text: &str, url: &str) -> String {
    let heading = title.split(TITLE_BREAK).next().unwrap_or_default();
    let line = text.lines().next().unwrap_or_default();
    let words = |plain: &str| Some(tidy(plain)).filter(|name| !name.is_empty() && address(plain).is_none());
    words(heading)
        .or_else(|| [url, text].into_iter().filter_map(find).find_map(|found| found.name()))
        .or_else(|| words(line))
        .unwrap_or_default()
}
