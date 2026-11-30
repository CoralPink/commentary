use super::*;

#[test]
fn test_classify_basic() {
    assert_eq!(CharClass::classify(' '), CharClass::Whitespace);
    assert_eq!(CharClass::classify('\n'), CharClass::Whitespace);
    assert_eq!(CharClass::classify('/'), CharClass::Delimiter);
    assert_eq!(CharClass::classify('a'), CharClass::Lowercase);
    assert_eq!(CharClass::classify('Z'), CharClass::Uppercase);
    assert_eq!(CharClass::classify('0'), CharClass::Digit);
    assert_eq!(CharClass::classify('あ'), CharClass::Hiragana);
    assert_eq!(CharClass::classify('ア'), CharClass::Katakana);
    assert_eq!(CharClass::classify('漢'), CharClass::Kanji);
    assert_eq!(CharClass::classify('가'), CharClass::Hangul);
    assert_eq!(CharClass::classify('%'), CharClass::Other);
}
