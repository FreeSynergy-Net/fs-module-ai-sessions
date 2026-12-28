//! The environment of the child process.
//!
//! Pattern: Allow list - the child gets ONLY the names below from the parent, plus two it is given (`HOME` and `CLAUDE_CONFIG_DIR`, both
//! folders of the bridge). Nothing else crosses: no vault variable, no API key, no `FS_*`, no `ANTHROPIC_*`, no proxy, no `LD_PRELOAD`. The
//! login of the subscription lives in the config folder of the bridge (the holder logs in once with that folder), never in the person's own
//! `~/.claude`, whose hooks, skills and settings the bridge must not read.

use std::path::Path;

/// The names taken over from the parent, when it has them.
pub const INHERITED: [&str; 6] = ["PATH", "LANG", "LC_ALL", "LC_CTYPE", "TERM", "TZ"];

/// The environment of one child: the inherited names that are set, then `HOME` and `CLAUDE_CONFIG_DIR`.
///
/// `parent` is the environment of this process as pairs (a test passes its own).
pub fn child_environment<I>(parent: I, home: &Path, config_dir: &Path) -> Vec<(String, String)>
where
    I: IntoIterator<Item = (String, String)>,
{
    let mut out: Vec<(String, String)> = parent
        .into_iter()
        .filter(|(name, _)| INHERITED.contains(&name.as_str()))
        .collect();
    out.sort();
    out.dedup_by(|a, b| a.0 == b.0);
    out.push(("HOME".to_owned(), home.to_string_lossy().into_owned()));
    out.push((
        "CLAUDE_CONFIG_DIR".to_owned(),
        config_dir.to_string_lossy().into_owned(),
    ));
    out
}
