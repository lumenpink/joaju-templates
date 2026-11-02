//! # Joaju Templates
//!
//! Canonical academic Typst templates, CSL citation styles, and bibliography assets in Rust.
//! Embeds standard Brazilian academic styles (ABNT, UFSC) and international styles (Vancouver).

/// Canonical SemVer version of the crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub static TEMPLATE_UFSC: &str = include_str!("../data/trabalho-ufsc.typ");
pub static TEMPLATE_ABNT: &str = include_str!("../data/template.typ");
pub static REFERENCIAS_BIB: &str = include_str!("../data/referencias.bib");
pub static TRABALHO_UFSC_CSL: &str = include_str!("../data/trabalho-ufsc.csl");
pub static ABNT_CSL: &str = include_str!("../data/abnt.csl");
pub static VANCOUVER_CSL: &str = include_str!("../data/vancouver.csl");

/// Returns the UFSC academic work template.
pub fn template_ufsc() -> &'static str {
    TEMPLATE_UFSC
}

/// Returns the standard ABNT article template.
pub fn template_abnt() -> &'static str {
    TEMPLATE_ABNT
}

/// Returns default sample references BibTeX file.
pub fn referencias_bib() -> &'static str {
    REFERENCIAS_BIB
}

/// Returns the UFSC citation style CSL.
pub fn trabalho_ufsc_csl() -> &'static str {
    TRABALHO_UFSC_CSL
}

/// Returns the ABNT citation style CSL.
pub fn abnt_csl() -> &'static str {
    ABNT_CSL
}

/// Returns the Vancouver citation style CSL.
pub fn vancouver_csl() -> &'static str {
    VANCOUVER_CSL
}

/// Resolves a template by name or alias.
pub fn get_template(name: &str) -> Option<&'static str> {
    match name.to_lowercase().trim() {
        "trabalho-ufsc" | "ufsc" | "tcc-ufsc" => Some(TEMPLATE_UFSC),
        "abnt" | "artigo" | "template" => Some(TEMPLATE_ABNT),
        _ => None,
    }
}

/// Resolves a CSL citation style by name or alias.
pub fn get_csl(name: &str) -> Option<&'static str> {
    match name.to_lowercase().trim() {
        "trabalho-ufsc" | "ufsc" => Some(TRABALHO_UFSC_CSL),
        "abnt" | "ibge" => Some(ABNT_CSL),
        "vancouver" | "elsevier-vancouver" => Some(VANCOUVER_CSL),
        _ => None,
    }
}

/// Returns list of available template names.
pub fn list_templates() -> &'static [&'static str] {
    &["trabalho-ufsc", "abnt"]
}

/// Returns list of available CSL citation style names.
pub fn list_csl_styles() -> &'static [&'static str] {
    &["trabalho-ufsc", "abnt", "vancouver"]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedded_templates_non_empty() {
        assert!(!template_ufsc().is_empty());
        assert!(!template_abnt().is_empty());
        assert!(!referencias_bib().is_empty());
        assert!(!trabalho_ufsc_csl().is_empty());
        assert!(!abnt_csl().is_empty());
        assert!(!vancouver_csl().is_empty());
    }

    #[test]
    fn test_get_template_lookup() {
        assert!(get_template("ufsc").is_some());
        assert!(get_template("abnt").is_some());
        assert!(get_template("inexistente").is_none());
    }

    #[test]
    fn test_get_csl_lookup() {
        assert!(get_csl("ufsc").is_some());
        assert!(get_csl("abnt").is_some());
        assert!(get_csl("vancouver").is_some());
    }
}
