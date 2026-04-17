use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct ThemeConfig {
    pub color_primary: String,
    pub color_bg: String,
    pub color_text: String,
    pub color_accent: String,
    pub font_body: String,
    pub font_heading: String,
    pub spacing_unit: String,
}

impl ThemeConfig {
    /// Deserialize a `ThemeConfig` from a TOML string.
    pub fn from_toml(raw: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_toml() -> &'static str {
        r##"
color_primary = "#2563eb"
color_bg = "#ffffff"
color_text = "#1a1a1a"
color_accent = "#f59e0b"
font_body = "system-ui, -apple-system, sans-serif"
font_heading = "system-ui, -apple-system, sans-serif"
spacing_unit = "1rem"
"##
    }

    #[test]
    fn deserialize_valid_theme() {
        let config = ThemeConfig::from_toml(valid_toml()).unwrap();
        assert_eq!(config.color_primary, "#2563eb");
        assert_eq!(config.color_bg, "#ffffff");
        assert_eq!(config.color_text, "#1a1a1a");
        assert_eq!(config.color_accent, "#f59e0b");
        assert!(config.font_body.contains("system-ui"));
        assert_eq!(config.spacing_unit, "1rem");
    }

    #[test]
    fn missing_required_field() {
        let partial = r##"
color_primary = "#2563eb"
color_bg = "#ffffff"
"##;
        let err = ThemeConfig::from_toml(partial);
        assert!(err.is_err());
    }

    #[test]
    fn extra_fields_ignored() {
        let extended = format!("{}\nextra_field = \"ignored\"", valid_toml());
        let config = ThemeConfig::from_toml(&extended).unwrap();
        assert_eq!(config.color_primary, "#2563eb");
    }
}
