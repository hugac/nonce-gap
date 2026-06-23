use std::fmt;

#[derive(Debug)]
pub enum JsonError {
    Unterminated,
    BadEscape,
    BadNumber,
    ExpectedColon,
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsonError::Unterminated => write!(f, "unterminated string"),
            JsonError::BadEscape => write!(f, "bad escape sequence"),
            JsonError::BadNumber => write!(f, "bad number"),
            JsonError::ExpectedColon => write!(f, "expected colon after key"),
        }
    }
}

impl std::error::Error for JsonError {}

fn skip_ws(bytes: &[u8], i: &mut usize) {
    while *i < bytes.len() && matches!(bytes[*i], b' ' | 10 | 13 | 9) {
        *i += 1;
    }
}

fn parse_string(bytes: &[u8], mut i: usize) -> Result<(String, usize), JsonError> {
    if bytes.get(i) != Some(&b'"') {
        return Err(JsonError::Unterminated);
    }
    i += 1;
    let mut out = String::new();
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return Ok((out, i + 1)),
            92 => {
                i += 1;
                let escaped = *bytes.get(i).ok_or(JsonError::Unterminated)?;
                match escaped {
                    34 => out.push(char::from(34)),
                    92 => out.push(char::from(92)),
                    47 => out.push(char::from(47)),
                    110 => out.push(char::from(10)),
                    114 => out.push(char::from(13)),
                    116 => out.push(char::from(9)),
                    _ => return Err(JsonError::BadEscape),
                }
                i += 1;
            }
            b if b < 0x20 => return Err(JsonError::BadEscape),
            b => {
                out.push(b as char);
                i += 1;
            }
        }
    }
    Err(JsonError::Unterminated)
}

fn field_start(input: &str, key: &str) -> Option<usize> {
    let mut pattern = String::new();
    pattern.push(char::from(34));
    pattern.push_str(key);
    pattern.push(char::from(34));
    let pos = input.find(&pattern)?;
    Some(pos + pattern.len())
}

pub fn string_field(input: &str, key: &str) -> Result<Option<String>, JsonError> {
    let Some(mut i) = field_start(input, key) else {
        return Ok(None);
    };
    let bytes = input.as_bytes();
    skip_ws(bytes, &mut i);
    if bytes.get(i) != Some(&b':') {
        return Err(JsonError::ExpectedColon);
    }
    i += 1;
    skip_ws(bytes, &mut i);
    let (value, _) = parse_string(bytes, i)?;
    Ok(Some(value))
}

pub fn u64_field(input: &str, key: &str) -> Result<Option<u64>, JsonError> {
    let Some(mut i) = field_start(input, key) else {
        return Ok(None);
    };
    let bytes = input.as_bytes();
    skip_ws(bytes, &mut i);
    if bytes.get(i) != Some(&b':') {
        return Err(JsonError::ExpectedColon);
    }
    i += 1;
    skip_ws(bytes, &mut i);
    let mut value = 0u64;
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        let digit = (bytes[i] - b'0') as u64;
        value = value.checked_mul(10).ok_or(JsonError::BadNumber)?;
        value = value.checked_add(digit).ok_or(JsonError::BadNumber)?;
        i += 1;
    }
    if i == start {
        return Err(JsonError::BadNumber);
    }
    Ok(Some(value))
}