use kit_palette::{Theme, Themes};

pub const TEXT_ROLES: &[&str] = &["ink", "faded", "accent", "danger", "good"];
pub const SURFACE_ROLES: &[&str] = &["paper", "card"];

pub const THEMES: Themes = Themes {
    all: &[
        Theme {
            token: "nord-light",
            dark: false,
            colours: &[
                ("paper", "#eceff4"),
                ("card", "#e5e9f0"),
                ("ink", "#2e3440"),
                ("faded", "#4c566a"),
                ("rule", "#c8ced9"),
                ("accent", "#6b5210"),
                ("danger", "#a3303f"),
                ("good", "#3b6327"),
            ],
        },
        Theme {
            token: "nord",
            dark: true,
            colours: &[
                ("paper", "#2e3440"),
                ("card", "#292e39"),
                ("ink", "#eceff4"),
                ("faded", "#9aa5b8"),
                ("rule", "#434c5e"),
                ("accent", "#ebcb8b"),
                ("danger", "#e08a94"),
                ("good", "#a3be8c"),
            ],
        },
        Theme {
            token: "sepia",
            dark: false,
            colours: &[
                ("paper", "#f4ecd8"),
                ("card", "#efe6cf"),
                ("ink", "#433422"),
                ("faded", "#6b5a44"),
                ("rule", "#d8caa8"),
                ("accent", "#7a5c1e"),
                ("danger", "#9c3a1e"),
                ("good", "#4a6030"),
            ],
        },
        Theme {
            token: "gruvbox-light",
            dark: false,
            colours: &[
                ("paper", "#fbf1c7"),
                ("card", "#f2e5bc"),
                ("ink", "#3c3836"),
                ("faded", "#665c54"),
                ("rule", "#d5c4a1"),
                ("accent", "#83550b"),
                ("danger", "#9d0006"),
                ("good", "#5f5b0a"),
            ],
        },
        Theme {
            token: "gruvbox",
            dark: true,
            colours: &[
                ("paper", "#282828"),
                ("card", "#32302f"),
                ("ink", "#ebdbb2"),
                ("faded", "#b0a189"),
                ("rule", "#3c3836"),
                ("accent", "#fabd2f"),
                ("danger", "#fb6a5a"),
                ("good", "#b8bb26"),
            ],
        },
        Theme {
            token: "rose-pine-dawn",
            dark: false,
            colours: &[
                ("paper", "#faf4ed"),
                ("card", "#fffaf3"),
                ("ink", "#575279"),
                ("faded", "#696580"),
                ("rule", "#dfdad9"),
                ("accent", "#8f5c10"),
                ("danger", "#a14d65"),
                ("good", "#286983"),
            ],
        },
        Theme {
            token: "rose-pine",
            dark: true,
            colours: &[
                ("paper", "#191724"),
                ("card", "#1f1d2e"),
                ("ink", "#e0def4"),
                ("faded", "#a7a3c4"),
                ("rule", "#403d52"),
                ("accent", "#f6c177"),
                ("danger", "#eb6f92"),
                ("good", "#9ccfd8"),
            ],
        },
        Theme {
            token: "everforest",
            dark: true,
            colours: &[
                ("paper", "#2d353b"),
                ("card", "#343f44"),
                ("ink", "#d3c6aa"),
                ("faded", "#a1ada4"),
                ("rule", "#475258"),
                ("accent", "#dbbc7f"),
                ("danger", "#ea9193"),
                ("good", "#a7c080"),
            ],
        },
    ],
    light: "nord-light",
    dark: "nord",
    retired: &[],
};
