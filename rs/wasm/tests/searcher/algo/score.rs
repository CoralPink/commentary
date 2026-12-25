use super::*;

#[test]
fn test_bonus_boundary() {
    let ws = CharClass::Whitespace;
    let dl = CharClass::Delimiter;
    let lc = CharClass::Lowercase;
    let uc = CharClass::Uppercase;
    let other = CharClass::Other;

    assert_eq!(bonus_boundary(&uc, &Some(ws)), BONUS_WHITESPACE);
    assert_eq!(bonus_boundary(&uc, &Some(dl)), BONUS_DELIMITER);
    assert_eq!(bonus_boundary(&uc, &Some(other)), BONUS_NON_WORD);
    assert_eq!(bonus_boundary(&uc, &None), 0);

    // Camel case
    assert_eq!(bonus_boundary(&uc, &Some(lc)), BONUS_CAMEL123);
}

#[test]
fn test_bonus_matrix() {
    let prev = Some(CharClass::Whitespace);
    let curr = CharClass::Kanji;

    assert_eq!(
        bonus_matrix(&curr, &prev),
        BONUS_MATRIX[CharClass::Whitespace.as_index()][CharClass::Kanji.as_index()]
    );

    let prev_none: Option<CharClass> = None;
    assert_eq!(
        bonus_matrix(&curr, &prev_none),
        BONUS_MATRIX[CharClass::Other.as_index()][CharClass::Kanji.as_index()]
    );
}

#[test]
fn test_bonus_cjk() {
    assert_eq!(bonus_cjk(&CharClass::Hiragana, &None), BONUS_HIRAGANA);
    assert_eq!(bonus_cjk(&CharClass::Katakana, &None), BONUS_KATAKANA);
    assert_eq!(bonus_cjk(&CharClass::Kanji, &None), BONUS_KANJI);
    assert_eq!(bonus_cjk(&CharClass::Hangul, &None), BONUS_HANGUL);
    assert_eq!(bonus_cjk(&CharClass::Lowercase, &None), 0);
    assert_eq!(bonus_cjk(&CharClass::Uppercase, &None), 0);
    assert_eq!(bonus_cjk(&CharClass::Other, &None), 0);
}

#[test]
fn compute_rewards_each_consecutive_character_after_the_first() {
    assert_eq!(compute("a", "a"), 22);
    assert_eq!(compute("aa", "aa"), 49);
    assert_eq!(compute("猫猫", "猫猫"), 187);
}

#[test]
fn compute_preserves_case_boundaries_in_the_original_text() {
    assert_eq!(compute("ab", "aB"), 55);
    assert_eq!(compute("AB", "ab"), 49);
}

#[test]
fn test_bonus_query_match() {
    assert_eq!(bonus_query_match(&CharClass::Kanji), 10);
    assert_eq!(bonus_query_match(&CharClass::Katakana), 8);
    assert_eq!(bonus_query_match(&CharClass::Hiragana), 6);
    assert_eq!(bonus_query_match(&CharClass::Lowercase), 6);
    assert_eq!(bonus_query_match(&CharClass::Uppercase), 6);
    assert_eq!(bonus_query_match(&CharClass::Other), 0);
}

#[test]
fn compute_requires_a_contiguous_match_for_the_whole_query() {
    assert_eq!(compute("", "anything"), 0);
    assert_eq!(compute("rust", "wasm"), 0);
    assert_eq!(compute("rust", "rus"), 0);
    assert_eq!(compute("太郎", "太陽"), 0);
    assert!(compute("rust", "rust") > 0);
}

#[test]
fn compute_matches_case_insensitively() {
    assert!(compute("rust", "Rust") > 0);
}

#[test]
fn compute_requires_contiguous_multibyte_matches() {
    assert!(compute("猫猫", "猫猫") > 0);
    assert_eq!(compute("猫猫", "猫犬猫"), 0);
}
