//! UK spelling checker using hunspell dictionaries.
//!
//! Uses a two-stage approach:
//! 1. A built-in map of known US→UK spelling patterns identifies candidate words
//! 2. The system hunspell en_GB dictionary validates that the US form is indeed
//!    not valid UK English and the UK form is accepted
//!
//! If the dictionary files are not installed, the checker falls back to the
//! built-in map alone (no hunspell validation step).

use hunspell_rs::{CheckResult, Hunspell};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use once_cell::sync::Lazy;

/// Safety: `Hunspell` is an FFI wrapper around a C library pointer that is not
/// marked `Send`/`Sync`. We wrap it in a `Mutex` so only one thread accesses
/// the handle at a time, making cross-thread use safe.
struct SendHunspell(Hunspell);
unsafe impl Send for SendHunspell {}

/// Standard paths where hunspell dictionaries are installed.
const DICT_SEARCH_PATHS: &[&str] = &[
    "/usr/share/hunspell",
    "/usr/share/myspell",
    "/usr/share/myspell/dicts",
    "/usr/local/share/hunspell",
];

/// Find the en_GB dictionary on the system.
fn find_en_gb_dict() -> Option<(String, String)> {
    for dir in DICT_SEARCH_PATHS {
        let aff = format!("{}/en_GB.aff", dir);
        let dic = format!("{}/en_GB.dic", dir);
        if Path::new(&aff).exists() && Path::new(&dic).exists() {
            return Some((aff, dic));
        }
    }
    None
}

static CHECKER: Lazy<Option<Mutex<SendHunspell>>> = Lazy::new(|| {
    find_en_gb_dict().map(|(aff, dic)| {
        Mutex::new(SendHunspell(Hunspell::new(&aff, &dic)))
    })
});

/// Built-in map of US spellings to their UK equivalents.
///
/// These are lowercase word pairs. The checker handles case matching
/// by lowercasing the identifier word before lookup.
static US_TO_UK: Lazy<HashMap<&'static str, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    // -or vs -our
    m.insert("color", "colour");
    m.insert("favor", "favour");
    m.insert("flavor", "flavour");
    m.insert("honor", "honour");
    m.insert("humor", "humour");
    m.insert("labor", "labour");
    m.insert("neighbor", "neighbour");
    m.insert("behavior", "behaviour");
    // -ize vs -ise
    m.insert("analyze", "analyse");
    m.insert("authorize", "authorise");
    m.insert("customize", "customise");
    m.insert("initialize", "initialise");
    m.insert("maximize", "maximise");
    m.insert("minimize", "minimise");
    m.insert("normalize", "normalise");
    m.insert("optimize", "optimise");
    m.insert("organize", "organise");
    m.insert("recognize", "recognise");
    m.insert("serialize", "serialise");
    m.insert("synchronize", "synchronise");
    m.insert("utilize", "utilise");
    m.insert("prioritize", "prioritise");
    m.insert("summarize", "summarise");
    m.insert("categorize", "categorise");
    m.insert("tokenize", "tokenise");
    m.insert("randomize", "randomise");
    m.insert("memorize", "memorise");
    m.insert("finalize", "finalise");
    m.insert("localize", "localise");
    m.insert("generalize", "generalise");
    m.insert("specialize", "specialise");
    m.insert("realize", "realise");
    m.insert("visualize", "visualise");
    m.insert("paralyze", "paralyse");
    // -er vs -re
    m.insert("center", "centre");
    m.insert("meter", "metre");
    m.insert("liter", "litre");
    m.insert("fiber", "fibre");
    m.insert("caliber", "calibre");
    // -ense vs -ence
    m.insert("defense", "defence");
    m.insert("offense", "offence");
    m.insert("license", "licence");
    // -og vs -ogue
    m.insert("catalog", "catalogue");
    m.insert("dialog", "dialogue");
    // misc
    m.insert("gray", "grey");
    m.insert("judgment", "judgement");
    m.insert("acknowledgment", "acknowledgement");
    m.insert("canceled", "cancelled");
    m.insert("modeling", "modelling");
    m.insert("traveled", "travelled");
    m.insert("signaling", "signalling");
    m
});

/// Returns `true` if the hunspell en_GB dictionary is available.
pub(crate) fn is_available() -> bool {
    CHECKER.is_some()
}

/// Check whether a single word is valid UK English via hunspell.
///
/// Returns `true` if the word is accepted, or if the dictionary is unavailable.
fn hunspell_check(word: &str) -> bool {
    match CHECKER.as_ref() {
        Some(mtx) => {
            let hs = mtx.lock().unwrap();
            matches!(hs.0.check(word), CheckResult::FoundInDictionary)
        }
        None => true,
    }
}

/// Split a snake_case or CamelCase identifier into individual words.
pub(crate) fn split_identifier(ident: &str) -> Vec<String> {
    let mut words = Vec::new();
    for part in ident.split('_') {
        if part.is_empty() {
            continue;
        }
        let mut current = String::new();
        for ch in part.chars() {
            if ch.is_uppercase() && !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            current.push(ch);
        }
        if !current.is_empty() {
            words.push(current);
        }
    }
    words
}

/// Check an identifier for US spellings.
///
/// Returns `Some((us_word, uk_word))` for the first word that matches a known
/// US→UK spelling pattern. When the hunspell dictionary is available, it also
/// validates that the US form is rejected and the UK form is accepted by en_GB.
///
/// Returns `None` if all words pass or if no known US spelling is found.
pub fn find_us_spelling(ident: &str) -> Option<(String, String)> {
    let words = split_identifier(ident);
    for word in &words {
        let lower = word.to_lowercase();
        if let Some(&uk_lower) = US_TO_UK.get(lower.as_str()) {
            // If hunspell is available, double-check: US form should be rejected
            // and UK form should be accepted by en_GB.
            if is_available() {
                if hunspell_check(&lower) {
                    // The en_GB dictionary accepts this word — not a US spelling issue
                    continue;
                }
                if !hunspell_check(uk_lower) {
                    // The UK form is also not in the dictionary — skip
                    continue;
                }
            }

            // Preserve original case for the US word in the report
            let uk_word = if word.chars().next().map_or(false, |c| c.is_uppercase()) {
                let mut chars = uk_lower.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().to_string() + chars.as_str(),
                    None => uk_lower.to_string(),
                }
            } else {
                uk_lower.to_string()
            };

            return Some((word.clone(), uk_word));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_identifier_snake_case() {
        assert_eq!(split_identifier("my_color_value"), vec!["my", "color", "value"]);
    }

    #[test]
    fn test_split_identifier_camel_case() {
        assert_eq!(split_identifier("MyColorValue"), vec!["My", "Color", "Value"]);
    }

    #[test]
    fn test_is_available() {
        let available = is_available();
        if available {
            println!("hunspell en_GB dictionary is available");
        } else {
            println!("hunspell en_GB dictionary is NOT available");
        }
    }

    #[test]
    fn test_hunspell_validates_uk() {
        if !is_available() {
            return;
        }
        assert!(!hunspell_check("color"));
        assert!(hunspell_check("colour"));
        assert!(!hunspell_check("analyze"));
        assert!(hunspell_check("analyse"));
    }

    #[test]
    fn test_find_us_spelling_color() {
        let result = find_us_spelling("background_color");
        assert!(result.is_some(), "Expected US spelling detection for 'background_color'");
        let (us, uk) = result.unwrap();
        assert_eq!(us, "color");
        assert_eq!(uk, "colour");
    }

    #[test]
    fn test_find_us_spelling_camel() {
        let result = find_us_spelling("BackgroundColor");
        assert!(result.is_some());
        let (us, uk) = result.unwrap();
        assert_eq!(us, "Color");
        assert_eq!(uk, "Colour");
    }

    #[test]
    fn test_find_us_spelling_analyze() {
        let result = find_us_spelling("analyze_behavior");
        assert!(result.is_some());
    }

    #[test]
    fn test_find_us_spelling_uk_passes() {
        assert!(find_us_spelling("background_colour").is_none());
        assert!(find_us_spelling("analyse_behaviour").is_none());
    }

    #[test]
    fn test_find_us_spelling_no_match() {
        assert!(find_us_spelling("process_data").is_none());
    }

    #[test]
    fn test_find_us_spelling_programming_terms_pass() {
        // Common programming terms should not be flagged
        assert!(find_us_spelling("Config").is_none());
        assert!(find_us_spelling("build").is_none());
        assert!(find_us_spelling("Result").is_none());
        assert!(find_us_spelling("process").is_none());
    }
}
