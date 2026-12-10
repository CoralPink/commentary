use crate::AnyResult;

use std::{fs, path::Path};

pub fn process(root: &Path) -> AnyResult<()> {
    let path = root.join("searchindex.js");
    let source = fs::read_to_string(&path)?;
    let marker = "window.search =";

    let assignment = source
        .split_once(marker)
        .ok_or("searchindex.js does not define window.search")?
        .1
        .trim();

    let data = if let Some(parse_call) = assignment.find("JSON.parse(") {
        let literal = assignment[parse_call + "JSON.parse(".len()..].trim_start();
        let quote = literal
            .chars()
            .next()
            .ok_or("JSON.parse has no string argument")?;
        if quote != '\'' && quote != '"' {
            return Err("JSON.parse argument is not a string literal".into());
        }
        parse_js_string_literal(literal, quote)?.0
    } else {
        assignment
            .strip_suffix(';')
            .unwrap_or(assignment)
            .trim()
            .to_owned()
    };

    let value: serde_json::Value = serde_json::from_str(&data)?;

    fs::write(root.join("searchindex.json"), serde_json::to_vec(&value)?)?;

    Ok(())
}

fn parse_js_string_literal(input: &str, quote: char) -> AnyResult<(String, &str)> {
    let mut chars = input.char_indices().peekable();

    chars.next(); // Opening quote.

    let mut output = String::new();

    while let Some((index, ch)) = chars.next() {
        if ch == quote {
            return Ok((output, &input[index + ch.len_utf8()..]));
        }
        if ch != '\\' {
            output.push(ch);
            continue;
        }

        let (_, escaped) = chars.next().ok_or("unterminated escape in search index")?;

        match escaped {
            '\\' => output.push('\\'),
            '\'' => output.push('\''),
            '"' => output.push('"'),
            'n' => output.push('\n'),
            'r' => output.push('\r'),
            't' => output.push('\t'),
            'b' => output.push('\u{0008}'),
            'f' => output.push('\u{000c}'),
            'v' => output.push('\u{000b}'),
            '0' => output.push('\0'),
            '\n' => {}
            '\r' => {
                if chars.clone().next().is_some_and(|(_, c)| c == '\n') {
                    chars.next();
                }
            }
            'x' => output.push(parse_js_hex_escape(&mut chars, 2)?),
            'u' => output.push(parse_js_hex_escape(&mut chars, 4)?),
            other => output.push(other), // JavaScript permits identity escapes in strings.
        }
    }

    Err("unterminated search index string".into())
}

fn parse_js_hex_escape(
    chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
    digits: usize,
) -> AnyResult<char> {
    let mut value = 0u32;

    for _ in 0..digits {
        let (_, digit) = chars
            .next()
            .ok_or("incomplete hex escape in search index")?;
        value = value * 16
            + digit
                .to_digit(16)
                .ok_or("invalid hex escape in search index")?;
    }

    char::from_u32(value).ok_or_else(|| "invalid unicode escape in search index".into())
}
