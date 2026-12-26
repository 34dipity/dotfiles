//! Whether the remote holds the heads of a restacked stack, and the retry of a push that failed.

use super::{
    Lease, Target, commit_of, gh_stack, git_output, require, require_checkout, stack_tool,
};
use anyhow::{Context, Result, ensure};
use platform::issue_context::{checkout, is_ancestor};
use platform::refusal::{Refusal, command};
use rules::restack_rules::{RemoteHead, unpublished};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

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
    let compare = |(Member { name, .. }, reference): (&Member, &String)| {
        let local = commit_of(reference)?;
        let remote = remote_heads.get(reference.as_str()).copied();
        let shown = remote.unwrap_or("no commit");
        Ok(Branch {
            heads: format!("{name}: {local} here, {shown} on the remote"),
            remote: remote
                .map(|remote| shared(&root, &local, remote))
                .transpose()?,
        })
    };
    members.iter().zip(&references).map(compare).collect()
}

/// What `remote` shares with the local head, which is nothing for a commit that this clone lacks.
fn shared(root: &Path, local: &str, remote: &str) -> Result<RemoteHead> {
    let known = commit_of(remote).is_ok();
    Ok(RemoteHead {
        holds_local: known && is_ancestor(root, local, remote)?,
    })
}

/// Refuses a stack whose remote lacks the head of an active member.
/// gh-stack reports a refused push of its `sync` as a warning and still exits 0.
pub(super) fn require_published(target: &Target) -> Result<()> {
    let mut branches = active_branches(target)?;
    branches.retain(|branch| unpublished(branch.remote));
    require(branches.is_empty(), || {
        let refusal = Refusal::new(
            "pr.stack-publication",
            "the remote lacks the local head of each listed stack branch; fix what refused the push, then publish the same heads",
            command(&["pr-workflow", "stack", "push", "--repo", &target.repo]),
        );
        let heads = branches.into_iter().map(|branch| branch.heads);
        heads.fold(refusal, Refusal::evidence)
    })
}

/// Publishes the head of every active stack branch under the stack lease, without another restack.
/// gh-stack's `sync` leases its push only in the run that rebased, so running it again can't publish the rewritten heads.
pub(super) fn push(target: &Target) -> Result<()> {
    require_checkout(target)?;
    let lease = Lease::acquire()?;
    gh_stack(target, Some(&lease), &["push"])
}
