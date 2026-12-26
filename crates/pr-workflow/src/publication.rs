//! Whether the remote holds the heads of a restacked stack, and the retry of a push that failed.

use super::{
    Lease, Target, commit_of, gh_stack, git_output, require, require_checkout, stack_tool,
};
use anyhow::{Context, Result, ensure};
use platform::issue_context::{checkout, git, is_ancestor};
use platform::refusal::{Refusal, command};
use rules::restack_rules::{RemoteHead, drops_foreign_commits, unpublished};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

const UNPUBLISHED: &str = "the remote lacks the local head of each listed stack branch; fix what refused the push, then publish the same heads";
const FOREIGN: &str = "the remote holds commits that the local branch never held, and a push would drop them; fetch them, merge the ones to keep, and sync the stack";

/// The stack of the checked-out branch from the bottom, as `gh-stack view --json` prints it.
#[derive(Deserialize)]
struct Stack {
    branches: Vec<Member>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Member {
    name: String,
    is_merged: bool,
    is_queued: bool,
}

/// The members that gh-stack pushes, which leave out merged and queued ones.
fn active_members(target: &Target) -> Result<Vec<Member>> {
    let output = stack_tool(target)?.args(["view", "--json"]).output()?;
    ensure!(
        output.status.success(),
        "gh-stack view --json failed with {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let stack: Stack =
        serde_json::from_slice(&output.stdout).context("read the stack that gh-stack prints")?;
    let mut members = stack.branches;
    members.retain(|member| !member.is_merged && !member.is_queued);
    Ok(members)
}

/// An active member's branch, compared with the head that the remote reports now.
struct Branch {
    name: String,
    /// Both heads, as a refusal shows them.
    heads: String,
    remote: Option<RemoteHead>,
}

fn active_branches(target: &Target) -> Result<Vec<Branch>> {
    let root = checkout(&std::env::current_dir()?)?;
    let members = active_members(target)?;
    let references: Vec<_> = members
        .iter()
        .map(|member| format!("refs/heads/{}", member.name))
        .collect();
    let remote = git_output(&["remote", "get-url", "--push", "origin"])?;
    let mut arguments = vec!["ls-remote", remote.trim()];
    arguments.extend(references.iter().map(String::as_str));
    let listing = git_output(&arguments)?;
    let remote_heads: BTreeMap<_, _> = listing
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(commit, reference)| (reference, commit))
        .collect();
    let compare = |(Member { name, .. }, reference): (Member, &String)| {
        let local = commit_of(reference)?;
        let remote = remote_heads.get(reference.as_str()).copied();
        let shown = remote.unwrap_or("no commit");
        Ok(Branch {
            heads: format!("{name}: {local} here, {shown} on the remote"),
            remote: remote
                .map(|remote| shared(&root, reference, remote))
                .transpose()?,
            name,
        })
    };
    members.into_iter().zip(&references).map(compare).collect()
}

/// What `remote` shares with the local head, which is nothing for a commit that this clone lacks.
fn shared(root: &Path, local: &str, remote: &str) -> Result<RemoteHead> {
    let known = commit_of(remote).is_ok();
    Ok(RemoteHead {
        holds_local: known && is_ancestor(root, local, remote)?,
        held_locally: known && held(root, local, remote)?,
    })
}

/// Whether the local branch contains `commit`, or contained it before a rewrite that its reflog records.
/// Git's `--force-if-includes` makes the same check, but an explicit lease like gh-stack's turns it off.
fn held(root: &Path, local: &str, commit: &str) -> Result<bool> {
    let former = git(root, &["rev-list", "--walk-reflogs", local], None)?;
    let heads: Vec<_> = std::iter::once(local).chain(former.lines()).collect();
    let excluded = format!("^{}\n", heads.join("\n^"));
    let arguments = ["rev-list", "--max-count=1", "--stdin", commit];
    Ok(git(root, &arguments, Some(excluded.as_bytes()))?.is_empty())
}

/// Refuses the active branches whose remote head `refused` selects.
/// The next step fetches the commits that a push would drop, or repeats the push.
fn refuse(target: &Target, refused: fn(Option<RemoteHead>) -> bool) -> Result<()> {
    let mut branches = active_branches(target)?;
    branches.retain(|branch| refused(branch.remote));
    let mut foreign: Vec<_> = branches.iter().collect();
    foreign.retain(|branch| drops_foreign_commits(branch.remote));
    let names: Vec<_> = foreign.iter().map(|branch| branch.name.as_str()).collect();
    let push = ["pr-workflow", "stack", "push", "--repo", &target.repo];
    let fetch = [&["git", "fetch", "origin"], names.as_slice()].concat();
    let (cause, next) = if names.is_empty() {
        (UNPUBLISHED, push.as_slice())
    } else {
        (FOREIGN, fetch.as_slice())
    };
    require(branches.is_empty(), || {
        let refusal = Refusal::new("pr.stack-publication", cause, command(next));
        let heads = branches.iter().map(|branch| branch.heads.as_str());
        heads.fold(refusal, Refusal::evidence)
    })
}

/// Refuses a stack whose remote lacks the head of an active member.
/// gh-stack reports a refused push of its `sync` as a warning and still exits 0.
pub(super) fn require_published(target: &Target) -> Result<()> {
    refuse(target, unpublished)
}

/// Publishes the head of every active stack branch under the stack lease, without another restack.
/// gh-stack's `sync` leases its push only in the run that rebased, so running it again can't publish the rewritten heads.
pub(super) fn push(target: &Target) -> Result<()> {
    require_checkout(target)?;
    let lease = Lease::acquire()?;
    refuse(target, drops_foreign_commits)?;
    gh_stack(target, Some(&lease), &["push"])
}
