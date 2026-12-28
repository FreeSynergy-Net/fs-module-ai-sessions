//! Pattern: Conformance rows – the lines of the child become `Line` values; usage is as reported; bad lines are refused.

use fs_ai_sessions_claude_code::lines::{Done, Line, LineRefusal, parse_line};

const MAX: usize = 4096;

#[test]
fn the_session_of_the_init_line_is_read() {
    let line = r#"{"type":"system","subtype":"init","session_id":"0b9d6f3e-1c2a","tools":[]}"#;
    assert_eq!(
        parse_line(line, MAX),
        Ok(Line::Session("0b9d6f3e-1c2a".to_owned()))
    );
}

#[test]
fn a_text_delta_is_text_and_other_deltas_are_not() {
    let text = r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hel"}}}"#;
    assert_eq!(parse_line(text, MAX), Ok(Line::Text("Hel".to_owned())));
    let thinking = r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"thinking_delta","thinking":"hm"}}}"#;
    assert_eq!(parse_line(thinking, MAX), Ok(Line::Other));
}

#[test]
fn the_result_line_carries_usage_as_reported_and_nothing_is_guessed() {
    let full = r#"{"type":"result","subtype":"success","is_error":false,"stop_reason":"end_turn","session_id":"s-1234567","usage":{"input_tokens":12,"output_tokens":34,"cache_read_input_tokens":5,"cache_creation_input_tokens":6}}"#;
    assert_eq!(
        parse_line(full, MAX),
        Ok(Line::Done(Done {
            is_error: false,
            stop_reason: Some("end_turn".to_owned()),
            session: Some("s-1234567".to_owned()),
            input: Some(12),
            output: Some(34),
            cache_read: Some(5),
            cache_write: Some(6),
        }))
    );
    let bare = r#"{"type":"result","is_error":true}"#;
    assert_eq!(
        parse_line(bare, MAX),
        Ok(Line::Done(Done {
            is_error: true,
            stop_reason: None,
            session: None,
            input: None,
            output: None,
            cache_read: None,
            cache_write: None,
        }))
    );
}

#[test]
fn an_unknown_kind_is_other_and_a_bad_line_is_refused() {
    assert_eq!(
        parse_line(r#"{"type":"rate_limit_event"}"#, MAX),
        Ok(Line::Other)
    );
    assert_eq!(
        parse_line(r#"{"type":"assistant","message":{}}"#, MAX),
        Ok(Line::Other)
    );
    assert_eq!(parse_line("not json", MAX), Err(LineRefusal::NotJson));
    assert_eq!(parse_line("[1,2]", MAX), Err(LineRefusal::NotJson));
    assert_eq!(parse_line("", MAX), Err(LineRefusal::NotJson));
    let long = format!(r#"{{"type":"x","pad":"{}"}}"#, "a".repeat(MAX));
    assert_eq!(parse_line(&long, MAX), Err(LineRefusal::TooLong));
}
