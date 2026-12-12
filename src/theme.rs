#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub id: &'static str,
    pub name: &'static str,
    pub dark: bool,
    pub background: &'static str,
    pub surface: &'static str,
    pub elevated: &'static str,
    pub border: &'static str,
    pub text: &'static str,
    pub muted: &'static str,
    pub accent: &'static str,
}

pub const THEMES: &[ThemePalette] = &[
    ThemePalette {
        id: "midnight",
        name: "Midnight",
        dark: true,
        background: "#0B0E14",
        surface: "#111722",
        elevated: "#182231",
        border: "#273243",
        text: "#F4F6FB",
        muted: "#AEB9CA",
        accent: "#7187FF",
    },
    ThemePalette {
        id: "daylight",
        name: "Daylight",
        dark: false,
        background: "#F4F6FA",
        surface: "#FFFFFF",
        elevated: "#F8FAFC",
        border: "#E1E7EF",
        text: "#172234",
        muted: "#536174",
        accent: "#405FE8",
    },
    ThemePalette {
        id: "aurora",
        name: "Aurora",
        dark: true,
        background: "#0B1218",
        surface: "#101E26",
        elevated: "#17313A",
        border: "#25444B",
        text: "#E7F7F3",
        muted: "#9ABDB7",
        accent: "#55D6BE",
    },
    ThemePalette {
        id: "ocean",
        name: "Ocean",
        dark: true,
        background: "#081521",
        surface: "#0D2031",
        elevated: "#143149",
        border: "#23445B",
        text: "#EAF5FF",
        muted: "#9CB9D0",
        accent: "#45B8F0",
    },
    ThemePalette {
        id: "sunset",
        name: "Sunset",
        dark: true,
        background: "#1A1018",
        surface: "#251721",
        elevated: "#38202B",
        border: "#52303B",
        text: "#FFF0E8",
        muted: "#D1A8A1",
        accent: "#FF9278",
    },
    ThemePalette {
        id: "forest",
        name: "Forest",
        dark: true,
        background: "#101711",
        surface: "#18231A",
        elevated: "#243629",
        border: "#354D3A",
        text: "#EEF7EC",
        muted: "#A8BFA7",
        accent: "#91C978",
    },
    ThemePalette {
        id: "lavender",
        name: "Lavender",
        dark: false,
        background: "#F5F2FA",
        surface: "#FFFFFF",
        elevated: "#F0EAF8",
        border: "#E0D7EE",
        text: "#292238",
        muted: "#756B86",
        accent: "#8B69D6",
    },
    ThemePalette {
        id: "rose",
        name: "Rose",
        dark: false,
        background: "#FFF4F5",
        surface: "#FFFFFF",
        elevated: "#FCE9EC",
        border: "#F1D4DA",
        text: "#39212A",
        muted: "#896A74",
        accent: "#D85B7A",
    },
];

pub fn get(id: &str) -> &'static ThemePalette {
    THEMES
        .iter()
        .find(|theme| theme.id == id)
        .unwrap_or(&THEMES[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_theme_falls_back_to_midnight() {
        assert_eq!(get("missing").id, "midnight");
    }

    #[test]
    fn every_theme_has_a_unique_id() {
        for (i, theme) in THEMES.iter().enumerate() {
            assert!(!THEMES[i + 1..]
                .iter()
                .any(|other| other.id == theme.id));
        }
    }
}
