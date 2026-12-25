pub const SYSTEM: &str = "system";
pub const AA: f64 = 4.5;

pub struct Theme {
    pub token: &'static str,
    pub dark: bool,
    pub colours: &'static [(&'static str, &'static str)],
}

impl Theme {
    pub fn colour(&self, role: &str) -> Option<&'static str> {
        self.colours.iter().find(|(name, _)| *name == role).map(|(_, hex)| *hex)
    }
}

pub struct Themes {
    pub all: &'static [Theme],
    pub light: &'static str,
    pub dark: &'static str,
    pub retired: &'static [(&'static str, &'static str)],
}

fn channel(hex: &str, at: usize) -> Option<f64> {
    let value = f64::from(u8::from_str_radix(hex.get(at..at + 2)?, 16).ok()?) / 255.0;
    Some(if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) })
}

pub fn luminance(hex: &str) -> Option<f64> {
    let hex = hex.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    Some(0.2126 * channel(hex, 0)? + 0.7152 * channel(hex, 2)? + 0.0722 * channel(hex, 4)?)
}

pub fn contrast(a: &str, b: &str) -> Option<f64> {
    let (a, b) = (luminance(a)?, luminance(b)?);
    Some((a.max(b) + 0.05) / (a.min(b) + 0.05))
}

impl Themes {
    pub fn find(&self, token: &str) -> Option<&'static Theme> {
        let token = self.retired.iter().find(|(old, _)| *old == token).map_or(token, |(_, now)| *now);
        self.all.iter().find(|theme| theme.token == token)
    }

    pub fn is_choice(&self, choice: &str) -> bool {
        choice == SYSTEM || self.find(choice).is_some()
    }

    pub fn resolve(&self, choice: &str, system_dark: bool) -> &'static Theme {
        let fallback = if system_dark { self.dark } else { self.light };
        self.find(choice).or_else(|| self.find(fallback)).unwrap_or(&self.all[0])
    }

    pub fn uneven(&self) -> Vec<String> {
        let Some(first) = self.all.first() else {
            return vec!["there are no themes".to_string()];
        };
        let roles = |theme: &Theme| theme.colours.iter().map(|(role, _)| *role).collect::<Vec<_>>();
        let mut out: Vec<String> = self
            .all
            .iter()
            .filter(|theme| roles(theme) != roles(first))
            .map(|theme| format!("{} does not carry the same roles as {}", theme.token, first.token))
            .collect();
        for theme in self.all {
            for (role, hex) in theme.colours {
                if luminance(hex).is_none() {
                    out.push(format!("{} {role} is not a #rrggbb colour: {hex}", theme.token));
                }
            }
        }
        for token in [self.light, self.dark] {
            if self.find(token).is_none() {
                out.push(format!("the default {token} is not a theme"));
            }
        }
        for (old, now) in self.retired {
            if self.all.iter().all(|theme| theme.token != *now) {
                out.push(format!("the retired {old} points at {now}, which is not a theme"));
            }
        }
        out
    }

    pub fn low_contrast(&self, text: &[&str], surfaces: &[&str], floor: f64) -> Vec<String> {
        let mut out = Vec::new();
        for theme in self.all {
            for role in text {
                for surface in surfaces {
                    let ratio = theme.colour(role).zip(theme.colour(surface)).and_then(|(a, b)| contrast(a, b));
                    if ratio.is_none_or(|ratio| ratio < floor) {
                        out.push(format!("{}: {role} on {surface} is {:.2}", theme.token, ratio.unwrap_or(0.0)));
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THEMES: Themes = Themes {
        all: &[
            Theme {
                token: "day",
                dark: false,
                colours: &[("paper", "#ffffff"), ("ink", "#000000"), ("faded", "#999999")],
            },
            Theme {
                token: "night",
                dark: true,
                colours: &[("paper", "#000000"), ("ink", "#ffffff"), ("faded", "#888888")],
            },
        ],
        light: "day",
        dark: "night",
        retired: &[("midnight", "night")],
    };

    #[test]
    fn contrast_follows_wcag() {
        assert!((contrast("#000000", "#ffffff").expect("two colours") - 21.0).abs() < 0.001);
        assert!((contrast("#777777", "#ffffff").expect("two colours") - 4.478).abs() < 0.01);
        assert_eq!(contrast("red", "#ffffff"), None);
    }

    #[test]
    fn a_choice_resolves_to_a_theme() {
        assert_eq!(THEMES.resolve(SYSTEM, true).token, "night");
        assert_eq!(THEMES.resolve(SYSTEM, false).token, "day");
        assert_eq!(THEMES.resolve("midnight", false).token, "night");
        assert_eq!(THEMES.resolve("gone", false).token, "day");
        assert!(THEMES.is_choice("midnight") && !THEMES.is_choice("gone"));
    }

    #[test]
    fn the_table_is_checked() {
        assert!(THEMES.uneven().is_empty());
        assert_eq!(THEMES.low_contrast(&["ink"], &["paper"], AA), Vec::<String>::new());
        assert_eq!(THEMES.low_contrast(&["faded"], &["paper"], AA), ["day: faded on paper is 2.85"]);
    }
}
