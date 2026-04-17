use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Clone, Deserialize)]
pub struct Frontmatter {
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub slug: Option<String>,
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("missing frontmatter delimiters (expected ---)")]
    MissingDelimiters,
    #[error("invalid YAML frontmatter: {0}")]
    InvalidYaml(#[from] serde_yaml::Error),
}

impl Frontmatter {
    /// Parse YAML frontmatter and markdown body from raw file content.
    ///
    /// Expects content in the form:
    /// ```text
    /// ---
    /// title: "Page Title"
    /// description: "Page description"
    /// ---
    /// Markdown body here...
    /// ```
    pub fn parse(raw: &str) -> Result<(Frontmatter, String), ParseError> {
        let trimmed = raw.trim_start();

        if !trimmed.starts_with("---") {
            return Err(ParseError::MissingDelimiters);
        }

        let after_open = &trimmed[3..];
        let close_pos = after_open
            .find("\n---")
            .ok_or(ParseError::MissingDelimiters)?;

        let yaml_block = &after_open[..close_pos];
        let body_start = close_pos + 4; // skip "\n---"
        let body = after_open[body_start..].trim_start_matches('\n').to_string();

        let fm: Frontmatter = serde_yaml::from_str(yaml_block)?;
        Ok((fm, body))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_valid_frontmatter_all_fields() {
        let raw = r#"---
title: "Hello"
description: "A test page"
slug: "hello-world"
---
# Hello World

Some content here.
"#;
        let (fm, body) = Frontmatter::parse(raw).unwrap();
        assert_eq!(fm.title, "Hello");
        assert_eq!(fm.description, "A test page");
        assert_eq!(fm.slug.as_deref(), Some("hello-world"));
        assert!(body.contains("# Hello World"));
        assert!(body.contains("Some content here."));
    }

    #[test]
    fn parse_valid_frontmatter_optional_slug_missing() {
        let raw = r#"---
title: "No Slug"
description: "Page without slug"
---
Body text.
"#;
        let (fm, body) = Frontmatter::parse(raw).unwrap();
        assert_eq!(fm.title, "No Slug");
        assert!(fm.slug.is_none());
        assert!(body.contains("Body text."));
    }

    #[test]
    fn parse_empty_body() {
        let raw = r#"---
title: "Empty"
description: "No body"
---
"#;
        let (fm, body) = Frontmatter::parse(raw).unwrap();
        assert_eq!(fm.title, "Empty");
        assert!(body.is_empty() || body.trim().is_empty());
    }

    #[test]
    fn parse_no_delimiters() {
        let raw = "Just some text without frontmatter.";
        let err = Frontmatter::parse(raw).unwrap_err();
        assert!(matches!(err, ParseError::MissingDelimiters));
    }

    #[test]
    fn parse_only_opening_delimiter() {
        let raw = "---\ntitle: \"Oops\"\ndescription: \"No closing\"\n";
        let err = Frontmatter::parse(raw).unwrap_err();
        assert!(matches!(err, ParseError::MissingDelimiters));
    }

    #[test]
    fn parse_malformed_yaml() {
        let raw = "---\n: broken: yaml: [[\n---\nBody.";
        let err = Frontmatter::parse(raw).unwrap_err();
        assert!(matches!(err, ParseError::InvalidYaml(_)));
    }
}
