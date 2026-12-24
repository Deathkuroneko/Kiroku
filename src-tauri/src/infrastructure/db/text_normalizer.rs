use unicode_normalization::UnicodeNormalization;

/// Checks whether a Unicode scalar value is a Latin/combining diacritical mark
/// (accents, tildes, macrons, diaereses, etc.) while preserving Japanese
/// dakuten/handakuten combining marks (`U+3099`, `U+309A`).
fn is_latin_diacritic(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0xFE20..=0xFE2F
    )
}

/// Normalizes text for accent-insensitive and case-insensitive search while
/// keeping Japanese scripts (hiragana, katakana, kanji) intact and collapsing
/// repeated whitespace into single spaces.
pub fn normalize_for_search(input: &str) -> String {
    let stripped: String = input
        .to_lowercase()
        .nfd()
        .filter(|c| !is_latin_diacritic(*c))
        .nfc()
        .collect();

    stripped
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
}

/// Helper to join multiple optional text fragments into a single normalized
/// searchable text payload.
pub fn build_searchable_text(parts: &[Option<&str>]) -> String {
    let combined = parts
        .iter()
        .flatten()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<&str>>()
        .join(" ");

    normalize_for_search(&combined)
}
