use std::fmt::Write as _;

use serde_json::{Map, Value};

pub fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        let unescaped = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if unescaped {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

fn append_form_value(pairs: &mut Vec<String>, key: &str, value: &Value) {
    match value {
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                let child_key = if child.is_object() {
                    format!("{key}[{index}]")
                } else {
                    format!("{key}[]")
                };
                append_form_value(pairs, &child_key, child);
            }
        }
        Value::Object(map) => {
            for (child_key, child) in map {
                append_form_value(pairs, &format!("{key}[{child_key}]"), child);
            }
        }
        Value::Null => {
            pairs.push(format!("{}=", percent_encode(key)));
        }
        Value::String(text) => {
            pairs.push(format!("{}={}", percent_encode(key), percent_encode(text)));
        }
        Value::Bool(flag) => {
            let text = if *flag { "true" } else { "false" };
            pairs.push(format!("{}={text}", percent_encode(key)));
        }
        Value::Number(num) => {
            pairs.push(format!(
                "{}={}",
                percent_encode(key),
                percent_encode(&num.to_string())
            ));
        }
    }
}

pub fn encode_rdm_form(values: &Map<String, Value>) -> String {
    let mut pairs = Vec::new();
    for (key, value) in values {
        append_form_value(&mut pairs, key, value);
    }
    pairs.join("&")
}

pub fn build_multipart_upload(boundary: &str, file_name: &str, bytes: &[u8]) -> Vec<u8> {
    let safe_name: String = file_name
        .chars()
        .filter(|&ch| ch != '"' && ch != '\r' && ch != '\n')
        .collect();
    let header = format!(
        "--{boundary}\r\n\
         Content-Disposition: form-data; name=\"file\"; filename=\"{safe_name}\"\r\n\
         Content-Type: application/octet-stream\r\n\r\n"
    );
    let footer = format!("\r\n--{boundary}--\r\n");
    let mut body = Vec::with_capacity(header.len() + bytes.len() + footer.len());
    body.extend_from_slice(header.as_bytes());
    body.extend_from_slice(bytes);
    body.extend_from_slice(footer.as_bytes());
    body
}
