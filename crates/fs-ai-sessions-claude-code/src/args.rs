//! The argument list of one turn.
//!
//! Pattern: Builder with a closed result - the list is built from two checked values (the model, the session to resume) and nothing
//! else. No tool, no MCP server, no skip of the permission check, no allowed-tools list: the model can only answer in text. A model or a
//! session value that could be read as a flag, or that holds a space or a control character, is refused before any process starts.

/// Why a value could not become part of the argument list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgumentRefusal {
    /// The model name is empty, starts with `-`, or holds a character outside letters, digits, `.`, `-`, `_`, `:`, `[`, `]`.
    BadModel,
    /// The session value is not 8 to 64 characters of letters, digits and `-`, or it starts with `-`.
    BadSession,
}

/// The flags every turn carries, in order. A test holds this list byte for byte (the golden row).
pub const FIXED: [&str; 12] = [
    "-p",
    "--output-format",
    "stream-json",
    "--verbose",
    "--include-partial-messages",
    "--tools",
    "",
    "--strict-mcp-config",
    "--permission-mode",
    "plan",
    "--setting-sources",
    "",
];

/// The flags that must never appear: each opens a door this bridge keeps shut.
pub const FORBIDDEN: [&str; 10] = [
    "--mcp-config",
    "--allowedTools",
    "--allowed-tools",
    "--dangerously-skip-permissions",
    "--add-dir",
    "--permission-prompt-tool",
    "--settings",
    "--plugin-dir",
    "--agents",
    "--allow-dangerously-skip-permissions",
];

fn model_ok(model: &str) -> bool {
    !model.is_empty()
        && model.len() <= 64
        && !model.starts_with('-')
        && model
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':' | '[' | ']'))
}

fn session_ok(session: &str) -> bool {
    (8..=64).contains(&session.len())
        && !session.starts_with('-')
        && session
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// The arguments of one turn: the fixed flags, `--model <model>`, and `--resume <session>` when a session is continued.
///
/// # Errors
/// [`ArgumentRefusal`] when the model or the session value is not an accepted name.
pub fn turn_arguments(model: &str, resume: Option<&str>) -> Result<Vec<String>, ArgumentRefusal> {
    if !model_ok(model) {
        return Err(ArgumentRefusal::BadModel);
    }
    let mut out: Vec<String> = FIXED.iter().map(|s| (*s).to_owned()).collect();
    out.push("--model".to_owned());
    out.push(model.to_owned());
    if let Some(session) = resume {
        if !session_ok(session) {
            return Err(ArgumentRefusal::BadSession);
        }
        out.push("--resume".to_owned());
        out.push(session.to_owned());
    }
    Ok(out)
}
