//! What to do with a file that is already in the app.

use std::borrow::Cow;
use std::fs;
use std::process::Command;

use anyhow::{Context, Result, ensure};

/// The outcome of bringing one file up to date.
pub enum Merge {
    /// There is nothing to do: it is our newest version, or only the user has changed it.
    Keep,
    /// The user hasn't touched it, so ours replaces it.
    Replace(Vec<u8>),
    /// Both sides changed it, in different places.
    Merged(Vec<u8>),
    /// Both sides changed the same lines, or a binary file. Text has git's conflict markers.
    Conflict(Vec<u8>),
}

/// `mine` is the user's file, `base` what we first gave them, and `new` what we have now.
pub fn merge(mine: &[u8], base: &[u8], new: &[u8]) -> Result<Merge> {
    // Git on Windows may have given the user's copy `\r\n` line endings. That isn't an edit.
    let crlf = !is_binary(mine) && contains(mine, b"\r\n") && !contains(new, b"\r\n");
    let unix = if crlf {
        Cow::Owned(String::from_utf8_lossy(mine).replace("\r\n", "\n").into())
    } else {
        Cow::Borrowed(mine)
    };
    let restore = |text: Vec<u8>| {
        if crlf {
            String::from_utf8_lossy(&text)
                .replace('\n', "\r\n")
                .into_bytes()
        } else {
            text
        }
    };

    if *unix == *new || base == new {
        return Ok(Merge::Keep);
    }
    if *unix == *base {
        return Ok(Merge::Replace(restore(new.to_vec())));
    }
    if is_binary(new) {
        return Ok(Merge::Conflict(new.to_vec()));
    }
    let (text, conflicts) = merge_file(&unix, base, new)?;
    let text = restore(text);
    Ok(if conflicts {
        Merge::Conflict(text)
    } else {
        Merge::Merged(text)
    })
}

fn is_binary(bytes: &[u8]) -> bool {
    bytes.contains(&0)
}

fn contains(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

/// Git's own three-way merge. Returns the text, and whether it has conflicts.
fn merge_file(mine: &[u8], base: &[u8], new: &[u8]) -> Result<(Vec<u8>, bool)> {
    let dir = tempfile::tempdir()?;
    for (name, text) in [("mine", mine), ("base", base), ("new", new)] {
        fs::write(dir.path().join(name), text)?;
    }
    let output = Command::new("git")
        .args(["merge-file", "--stdout", "--diff3"])
        .args(["-L", "yours", "-L", "before", "-L", "runecn"])
        .args(["mine", "base", "new"])
        .current_dir(dir.path())
        .output()
        .context("can't run git; is it installed?")?;
    // The number of conflicts, or 255 for an error.
    let code = output.status.code();
    ensure!(
        code.is_some_and(|code| (0..=127).contains(&code)),
        "git can't merge: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok((output.stdout, code != Some(0)))
}
