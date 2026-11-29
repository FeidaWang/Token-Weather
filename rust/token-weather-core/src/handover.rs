//! Advisory thresholds and opt-in draft publication for a local root chat.
use crate::{history::no_links, thread_id};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs::{self, DirBuilder, File, OpenOptions},
    io::{ErrorKind, Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    process::Command,
};

pub fn assess(report: &Value, reading: &Value, planning_limit: Option<u64>) -> Value {
    let forecast = &reading["forecast"];
    let epoch = &report["last_request"]["epoch"];
    let (Some(tokens), Some(epoch), Some(window)) = (
        reading["tokens"].as_u64(),
        epoch.as_u64(),
        reading["observed_window"].as_u64().filter(|n| *n > 0),
    ) else {
        return json!({"stage":"unavailable"});
    };
    if reading["available"] != true
        || reading["stale"] != false
        || reading["collection"]["catching_up"] == true
        || forecast["paused"] != false
        || report["model"].as_str().is_none()
        || report["effort"].as_str().is_none()
    {
        return json!({"stage":"unavailable"});
    }
    let verified = matches!(
        forecast["reference_kind"].as_str(),
        Some("auto_compact" | "sampling_auto_compact")
    )
    .then(|| forecast["reference_limit"].as_u64())
    .flatten()
    .filter(|n| *n > 0);
    let (limit, basis) = match (verified, planning_limit) {
        (Some(boundary), _) => (window.min(boundary), "runtime"),
        (None, Some(target)) if target > 0 => (window.min(target), "planning_target"),
        _ => (window, "observed_window"),
    };

    // Use the largest of the recent completed-turn increases. A slow average
    // hides bursts such as a long tool log just before the proposed handover.
    let mut previous = None::<u64>;
    let peak = forecast["points"]
        .as_array()
        .into_iter()
        .flatten()
        .rev()
        .filter(|p| p["epoch"] == epoch && p["completed"] == true)
        .filter_map(|p| p["tokens"].as_u64())
        .take(9)
        .filter_map(|older| {
            previous
                .replace(older)
                .map(|newer| newer.saturating_sub(older))
        })
        .max()
        .unwrap_or(0);
    let shift = peak.saturating_sub(limit / 15);
    let threshold = |numerator: u128| {
        ((u128::from(limit) * numerator / 15) as u64)
            .saturating_sub(shift)
            .max(1)
    };
    let [watch, prepare, recommend, latest] = [11, 12, 13, 14].map(threshold);
    let stage = if tokens >= latest {
        "switch_soon"
    } else if tokens >= recommend {
        "find_milestone"
    } else if tokens >= prepare {
        "prepare"
    } else if tokens >= watch {
        "watch"
    } else {
        "continue"
    };
    json!({
        "stage":stage,"basis":basis,"reference_limit":limit,"tokens":tokens,
        "model":report["model"],"effort":report["effort"],"epoch":epoch,
        "watch_at":watch,"prepare_at":prepare,"recommend_at":recommend,"latest_at":latest,
        "recent_peak_growth":peak
    })
}

fn directory(path: &Path, private: bool) -> Result<()> {
    match DirBuilder::new()
        .mode(if private { 0o700 } else { 0o755 })
        .create(path)
    {
        Ok(()) => (),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => (),
        Err(error) => return Err(error.into()),
    }
    no_links(path)?;
    let meta = fs::metadata(path)?;
    ensure!(meta.is_dir(), "Draft directory is not a directory");
    if private {
        ensure!(
            meta.uid() == unsafe { libc::getuid() } && meta.mode() & 0o077 == 0,
            "Handover drafts require a private directory"
        );
    }
    Ok(())
}

fn existing_draft(path: &Path) -> Result<bool> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.into()),
    };
    ensure!(
        meta.is_file() && meta.uid() == unsafe { libc::getuid() } && meta.mode() & 0o077 == 0,
        "Handover draft path is occupied by an unexpected file"
    );
    Ok(true)
}

fn read_brief(workspace: &Path, path: &Path) -> Result<String> {
    let path = workspace.join(path);
    no_links(&path)?;
    ensure!(
        path.canonicalize()?.starts_with(workspace),
        "Handover brief must be inside the source workspace"
    );
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    ensure!(
        file.metadata()?.is_file(),
        "Handover brief must be a regular file"
    );
    let mut text = String::new();
    file.take(24_577).read_to_string(&mut text)?;
    ensure!(text.len() <= 24_576, "Handover brief exceeds 24 KiB");
    Ok(text)
}

fn git(workspace: &Path, args: &[&str]) -> Option<String> {
    let mut run = Command::new("git");
    run.current_dir(workspace)
        .args(["--no-optional-locks", "-c", "core.fsmonitor=false"]);
    for (key, _) in std::env::vars_os().filter(|(k, _)| k.to_string_lossy().starts_with("GIT_")) {
        run.env_remove(key);
    }
    let result = run.args(args).output().ok()?;
    result
        .status
        .success()
        .then(|| String::from_utf8_lossy(&result.stdout).trim_end().into())
}

/// Publish once per source epoch and stage. A second watcher sees the same
/// published path. Call only after matching the rollout cwd to the workspace.
pub fn publish(
    workspace: &Path,
    id: &str,
    status: &Value,
    brief: Option<&Path>,
) -> Result<Option<PathBuf>> {
    let stage = status["stage"].as_str().unwrap_or("");
    if !matches!(stage, "prepare" | "find_milestone" | "switch_soon")
        || !matches!(
            status["basis"].as_str(),
            Some("runtime" | "planning_target")
        )
    {
        return Ok(None);
    }
    thread_id(id)?;
    let epoch = status["epoch"]
        .as_u64()
        .context("Missing source context epoch")?;
    let workspace = workspace.canonicalize()?;
    let codex = workspace.join(".codex");
    directory(&codex, false)?;
    let drafts = codex.join("token-weather-handover");
    directory(&drafts, true)?;
    let chat = drafts.join(id);
    directory(&chat, true)?;
    let folder = chat.join(format!("{epoch}-{stage}"));
    directory(&folder, true)?;
    let destination = folder.join("handover.md");
    if existing_draft(&destination)? {
        return Ok(Some(destination));
    }

    let brief = brief.map(|p| read_brief(&workspace, p)).transpose()?;
    let worktree = git(&workspace, &["rev-parse", "--show-toplevel"]);
    let branch = git(&workspace, &["symbolic-ref", "--short", "-q", "HEAD"]);
    let head = git(&workspace, &["rev-parse", "--verify", "HEAD"]);
    let changes = git(
        &workspace,
        &[
            "status",
            "--porcelain=v1",
            "--untracked-files=normal",
            "--",
            ".",
            ":(exclude).codex/token-weather-handover",
        ],
    );
    let state = json!({
        "source_chat":id, "stage":stage, "context_epoch":epoch,
        "workspace":workspace, "git_worktree":worktree, "git_branch":branch, "git_head":head,
        "model":status["model"],"reasoning_effort":status["effort"],
        "git_status":changes.as_ref().map(|s| s.lines().take(40).collect::<Vec<_>>()),
        "git_status_truncated":changes.as_ref().is_some_and(|s| s.lines().count() > 40),
    });
    let content = format!(
        "# Handover draft\n\nReview and finalize at a safe milestone before resuming work.\n\n\
         ## Source and worktree\n\n~~~json\n{}\n~~~\n\n\
         ## Task checkpoint\n\n{}\n\n\
         ## Finalize before switching\n\n\
         - Confirm the original goal, user constraints and granted permissions.\n\
         - Record completed work, decisions, validation evidence and remaining acceptance criteria.\n\
         - Record pending input and in-flight or uncertain operations. Reconcile effects before retrying.\n\
         - Give the next concrete action and paths to any supporting evidence.\n",
        serde_json::to_string_pretty(&state)?,
        brief.as_deref().filter(|s| !s.trim().is_empty()).unwrap_or(
            "Add the goal, progress, decisions, validation results and next steps from the source chat."
        ).trim_end(),
    );
    let temporary = folder.join(format!(".{}.tmp", uuid::Uuid::new_v4()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temporary)?;
    let published = (|| -> Result<()> {
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        match fs::hard_link(&temporary, &destination) {
            Ok(()) => File::open(&folder)?.sync_all()?,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                ensure!(
                    existing_draft(&destination)?,
                    "Concurrent draft disappeared"
                );
            }
            Err(error) => return Err(error.into()),
        }
        Ok(())
    })();
    let cleanup = fs::remove_file(&temporary);
    published?;
    cleanup?;
    Ok(Some(destination))
}
