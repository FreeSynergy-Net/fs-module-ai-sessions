//! Pattern: Conformance rows (security) – the argument list and the environment of the child are held byte for byte, and the bridge
//! refuses to start on a `claude` that lacks a flag that closes the door.

use std::path::Path;

use fs_ai_sessions_claude_code::args::{ArgumentRefusal, FIXED, FORBIDDEN, turn_arguments};
use fs_ai_sessions_claude_code::environment::child_environment;
use fs_ai_sessions_claude_code::start_check::{REQUIRED, help_accepts};

#[test]
fn the_argument_list_of_a_turn_is_this_and_nothing_else() {
    let args = turn_arguments("claude-opus-5-5", None).unwrap();
    assert_eq!(
        args,
        [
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
            "--model",
            "claude-opus-5-5",
        ]
    );
    let resumed = turn_arguments(
        "claude-opus-5-5",
        Some("0b9d6f3e-1c2a-4f7e-8d55-aa11bb22cc33"),
    )
    .unwrap();
    assert_eq!(resumed[..14], args[..]);
    assert_eq!(
        resumed[14..],
        ["--resume", "0b9d6f3e-1c2a-4f7e-8d55-aa11bb22cc33"]
    );
}

#[test]
fn no_flag_that_opens_a_door_is_ever_built() {
    assert_eq!(FIXED.len(), 12);
    assert_eq!(FORBIDDEN.len(), 10);
    let args = turn_arguments("m", Some("abcdefgh")).unwrap();
    for forbidden in FORBIDDEN {
        assert!(!args.iter().any(|a| a == forbidden), "{forbidden}");
    }
    let tools = args.iter().position(|a| a == "--tools").unwrap();
    assert_eq!(args[tools + 1], "", "the empty list: no built-in tool");
    assert!(args.iter().any(|a| a == "--strict-mcp-config"));
    assert!(!args.iter().any(|a| a.starts_with("--mcp")));
}

#[test]
fn a_model_or_session_that_reads_as_a_flag_or_holds_a_space_is_refused() {
    for bad in ["", "--tools", "-p", "a b", "a\nb", "m;rm", "x\"y"] {
        assert_eq!(
            turn_arguments(bad, None),
            Err(ArgumentRefusal::BadModel),
            "{bad:?}"
        );
    }
    assert_eq!(
        turn_arguments(&"m".repeat(65), None),
        Err(ArgumentRefusal::BadModel)
    );
    for bad in ["", "short", "--allowedTools", "has space 12", "a/b/c/d/e/f"] {
        assert_eq!(
            turn_arguments("m", Some(bad)),
            Err(ArgumentRefusal::BadSession),
            "{bad:?}"
        );
    }
}

#[test]
fn the_child_gets_the_allow_list_and_its_own_folders_only() {
    let parent = [
        ("PATH", "/usr/bin"),
        ("LANG", "de_DE.UTF-8"),
        ("HOME", "/home/person"),
        ("ANTHROPIC_API_KEY", "CANARY-KEY"),
        ("FS_VAULT_PASSPHRASE", "CANARY-VAULT"),
        ("CLAUDE_CONFIG_DIR", "/home/person/.claude"),
        ("LD_PRELOAD", "/tmp/evil.so"),
        ("HTTPS_PROXY", "http://proxy"),
    ]
    .map(|(a, b)| (a.to_owned(), b.to_owned()));
    let env = child_environment(parent, Path::new("/state/home"), Path::new("/state/config"));
    let names: Vec<&str> = env.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["LANG", "PATH", "HOME", "CLAUDE_CONFIG_DIR"]);
    assert!(env.contains(&("HOME".to_owned(), "/state/home".to_owned())));
    assert!(env.contains(&("CLAUDE_CONFIG_DIR".to_owned(), "/state/config".to_owned())));
    assert!(!format!("{env:?}").contains("CANARY"));
}

fn help_without(flag: &str) -> String {
    REQUIRED
        .iter()
        .filter(|f| **f != flag)
        .map(|f| format!("  {f} <value>   something"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_bridge_starts_only_on_a_claude_that_lists_every_required_flag() {
    assert!(help_accepts(&help_without("none")).is_ok());
    for flag in REQUIRED {
        let refused = help_accepts(&help_without(flag)).unwrap_err();
        assert_eq!(refused.0, flag, "a claude without {flag} is refused");
    }
    assert!(help_accepts("--tools-extra --strict-mcp-config-x").is_err());
}
