//! ISO 10303-21 跨行语句、字符串和块注释词法切分。

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rcmg_core::{RcmgError, Result};

pub(crate) fn statements(content: &str) -> Result<Vec<String>> {
    let mut output = Vec::new();
    let mut current = String::new();
    let mut characters = content.chars().peekable();
    let mut in_string = false;
    let mut in_comment = false;
    while let Some(character) = characters.next() {
        if in_comment {
            if character == '*' && characters.peek() == Some(&'/') {
                characters.next();
                in_comment = false;
            }
            continue;
        }
        if in_string {
            current.push(character);
            if character == '\'' {
                if characters.peek() == Some(&'\'') {
                    current.push(characters.next().unwrap_or('\''));
                } else {
                    in_string = false;
                }
            }
            continue;
        }
        if character == '/' && characters.peek() == Some(&'*') {
            characters.next();
            in_comment = true;
            continue;
        }
        if character == '\'' {
            in_string = true;
            current.push(character);
            continue;
        }
        if character == ';' {
            current.push(character);
            let statement = current.trim();
            if !statement.is_empty() { output.push(statement.to_string()); }
            current.clear();
            continue;
        }
        current.push(character);
    }
    if in_comment {
        return Err(RcmgError::ParseError("Unterminated STEP block comment".to_string()));
    }
    if in_string {
        return Err(RcmgError::ParseError("Unterminated STEP string".to_string()));
    }
    if !current.trim().is_empty() {
        return Err(RcmgError::ParseError("Unterminated STEP statement".to_string()));
    }
    Ok(output)
}
