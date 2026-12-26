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
const UNSTACKED: &str = "each listed stack branch lacks commits of the branch below it; sync the stack, which restacks and publishes it";
const FOREIGN: &str = "the remote holds commits that the local branch never held, and a push would drop them; fetch and merge them, then run pr-workflow stack push";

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
    /// The branch below holds commits that this one lacks.
    needs_rebase: bool,
}

fn unmerged_members(target: &Target) -> Result<Vec<Member>> {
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
    members.retain(|member| !member.is_merged);
    Ok(members)
}

/// A branch that gh-stack pushes, compared with the head that the remote reports now.
struct Branch {
    name: String,
    /// Both heads, as a refusal shows them.
    heads: String,
    remote: Option<RemoteHead>,
}

/// Compares the members that gh-stack pushes, which leave out queued ones.
fn pushed_branches(mut members: Vec<Member>) -> Result<Vec<Branch>> {
    let root = checkout(&std::env::current_dir()?)?;
    members.retain(|member| !member.is_queued);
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

fn require_none<S: AsRef<str>>(evidence: &[S], cause: &str, next: &[&str]) -> Result<()> {
    require(evidence.is_empty(), || {
        let refusal = Refusal::new("pr.stack-publication", cause, command(next));
        let evidence = evidence.iter().map(S::as_ref);
        evidence.fold(refusal, Refusal::evidence)
    })
}

/// Refuses the pushed branches whose remote head `refused` selects.
/// The next step fetches the commits that a push would drop, or repeats the push.
fn refuse(
    target: &Target,
    members: Vec<Member>,
    refused: fn(Option<RemoteHead>) -> bool,
) -> Result<()> {
    let mut branches = pushed_branches(members)?;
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
    let heads = branches.iter().map(|branch| branch.heads.as_str());
    require_none(&heads.collect::<Vec<_>>(), cause, next)
}

/// Refuses a stack whose remote lacks the head of an active member.
/// gh-stack reports a refused push of its `sync` as a warning and still exits 0.
pub(super) fn require_published(target: &Target) -> Result<()> {
    refuse(target, unmerged_members(target)?, unpublished)
}

/// Publishes the head of every active stack branch under the stack lease, without another restack.
/// gh-stack's `sync` leases its push only in the run that rebased, so running it again can't publish the rewritten heads.
/// The bottom branch may lack later trunk commits, because a moving trunk leaves the finished restack valid.
/// A lagging member comes after foreign commits, because the sync that restacks it would push over them.
pub(super) fn push(target: &Target) -> Result<()> {
    require_checkout(target)?;
    let lease = Lease::acquire()?;
    let members = unmerged_members(target)?;
    let lagging = |member: &Member| member.needs_rebase.then(|| member.name.clone());
    let unstacked: Vec<_> = members.iter().skip(1).filter_map(lagging).collect();
    refuse(target, members, drops_foreign_commits)?;
    let sync = ["pr-workflow", "stack", "sync", "--repo", &target.repo];
    require_none(&unstacked, UNSTACKED, &sync)?;
    let pushed = gh_stack(target, Some(&lease), &["push"]);
    require_published(target)?;
    pushed
}
