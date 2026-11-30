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
fn test_bonus_distance() {
    assert_eq!(bonus_distance(5, None), 0);
    assert_eq!(bonus_distance(6, Some(5)), BONUS_CONSECUTIVE);
}

#[test]
fn test_bonus_query_match() {
    assert_eq!(bonus_query_match(&CharClass::Kanji, &CharClass::Kanji), 10);
    assert_eq!(bonus_query_match(&CharClass::Hiragana, &CharClass::Kanji), 5);
    assert_eq!(bonus_query_match(&CharClass::Katakana, &CharClass::Hiragana), 4);
    assert_eq!(bonus_query_match(&CharClass::Lowercase, &CharClass::Lowercase), 6);
    assert_eq!(bonus_query_match(&CharClass::Uppercase, &CharClass::Uppercase), 6);
    assert_eq!(bonus_query_match(&CharClass::Other, &CharClass::Other), 0);
}

#[test]
fn compute_returns_zero_for_empty_or_unmatched_queries() {
    assert_eq!(compute("", "anything"), 0);
    assert_eq!(compute("rust", "wasm"), 0);
    assert!(compute("rust", "rus") < compute("rust", "rust"));
}

#[test]
fn compute_scores_matching_subsequences_and_consecutive_matches() {
    let consecutive = compute("rust", "rust");
    let subsequence = compute(
        "rust",
        "r--------------------u--------------------s--------------------t",
    );

    assert!(consecutive > 0);
    assert!(consecutive > subsequence);
}

#[test]
fn compute_rewards_consecutive_multibyte_matches() {
    let consecutive = compute("猫猫", "猫猫");
    let separated = compute("猫猫", "猫犬猫");

    assert!(consecutive > separated);
}
