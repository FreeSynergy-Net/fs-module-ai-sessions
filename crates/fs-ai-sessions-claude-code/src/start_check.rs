//! The start check: the bridge starts only if the installed `claude` accepts every flag that closes the door.
//!
//! Pattern: Fail-closed guard - the help text of the installed program is read once (`claude --help`) and must name each required flag.
//! The permission mode is never relied on: a `claude` that does not know `--tools` or `--strict-mcp-config` would offer its built-in
//! tools or the person's MCP servers to the model, so the bridge refuses to start.

/// The flags the installed program must list, besides the ones the line reader needs.
pub const REQUIRED: [&str; 8] = [
    "--tools",
    "--strict-mcp-config",
    "--output-format",
    "--include-partial-messages",
    "--setting-sources",
    "--permission-mode",
    "--resume",
    "--model",
];

/// Why the bridge does not start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MissingFlag(pub &'static str);

/// Whether `help` (the output of `claude --help`) lists every required flag.
///
/// # Errors
/// The first required flag the text does not name.
pub fn help_accepts(help: &str) -> Result<(), MissingFlag> {
    for flag in REQUIRED {
        let listed = help.split_whitespace().any(|word| {
            word.trim_matches(|c: char| matches!(c, ',' | '<' | '>' | '[' | ']')) == flag
        });
        if !listed {
            return Err(MissingFlag(flag));
        }
    }
    Ok(())
}
