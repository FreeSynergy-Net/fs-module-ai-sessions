//! One line of what the child prints (`--output-format stream-json`: one JSON object per line).
//!
//! Pattern: Adapter (reader) - a line becomes one [`Line`]; a line that is not JSON, or longer than the limit, is refused and the caller
//! ends the turn. Only what the bridge uses is read (the session id, a text delta, the final result with its usage); every other kind of
//! line is [`Line::Other`], never an error, so a newer `claude` that adds a kind does not break the turn. Usage is taken as reported:
//! a number that is not there is `None`, never a guess.

use serde_json::Value;

/// What the final line of a turn says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    /// The program says the turn failed.
    pub is_error: bool,
    /// The stop reason as the program wrote it, when it wrote one.
    pub stop_reason: Option<String>,
    /// The session id of the turn, when the line carries it.
    pub session: Option<String>,
    /// Input tokens as reported.
    pub input: Option<u64>,
    /// Output tokens as reported.
    pub output: Option<u64>,
    /// Cache read tokens as reported.
    pub cache_read: Option<u64>,
    /// Cache write tokens as reported.
    pub cache_write: Option<u64>,
}

/// One line, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// The session the program started or continued.
    Session(String),
    /// A piece of the answer text.
    Text(String),
    /// The turn ended.
    Done(Done),
    /// A kind of line the bridge does not use.
    Other,
}

/// Why a line was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineRefusal {
    /// The line is longer than the limit (checked before it is parsed).
    TooLong,
    /// The line is not one JSON object.
    NotJson,
}

fn count(value: &Value, key: &str) -> Option<u64> {
    value.get(key).and_then(Value::as_u64)
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// Read one line; `max_bytes` is the limit of a line.
///
/// # Errors
/// [`LineRefusal`] for a line over the limit or one that is not a JSON object.
pub fn parse_line(line: &str, max_bytes: usize) -> Result<Line, LineRefusal> {
    if line.len() > max_bytes {
        return Err(LineRefusal::TooLong);
    }
    let value: Value = serde_json::from_str(line).map_err(|_| LineRefusal::NotJson)?;
    if !value.is_object() {
        return Err(LineRefusal::NotJson);
    }
    let kind = value.get("type").and_then(Value::as_str).unwrap_or("");
    Ok(match kind {
        "system" if value.get("subtype").and_then(Value::as_str) == Some("init") => {
            text(&value, "session_id").map_or(Line::Other, Line::Session)
        }
        "stream_event" => {
            let event = value.get("event").unwrap_or(&Value::Null);
            let delta = event.get("delta").unwrap_or(&Value::Null);
            let is_delta = event.get("type").and_then(Value::as_str) == Some("content_block_delta")
                && delta.get("type").and_then(Value::as_str) == Some("text_delta");
            if is_delta {
                text(delta, "text").map_or(Line::Other, Line::Text)
            } else {
                Line::Other
            }
        }
        "result" => {
            let usage = value.get("usage").unwrap_or(&Value::Null);
            Line::Done(Done {
                is_error: value
                    .get("is_error")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                stop_reason: text(&value, "stop_reason"),
                session: text(&value, "session_id"),
                input: count(usage, "input_tokens"),
                output: count(usage, "output_tokens"),
                cache_read: count(usage, "cache_read_input_tokens"),
                cache_write: count(usage, "cache_creation_input_tokens"),
            })
        }
        _ => Line::Other,
    })
}
