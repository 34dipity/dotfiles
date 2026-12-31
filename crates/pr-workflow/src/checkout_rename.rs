//! Check the local origin before carrying a checkout through a GitHub login change.

use super::review_policy;
use anyhow::{Context, Result, ensure};
use platform::issue_context::{self as state, git};
use std::path::Path;

fn replacement(root: &Path, former: &str, current: &str) -> Result<String> {
    let configured = git(
        root,
        &["config", "--local", "--get-all", "remote.origin.url"],
        None,
    )?;
    let url = configured.lines().next().context("missing local origin")?;
    ensure!(configured.lines().eq([url]), "expected one local origin");
    let slug = rules::origin_rules::github_slug(url).context("expected a GitHub origin")?;
    ensure!(
        slug.eq_ignore_ascii_case(former) || slug.eq_ignore_ascii_case(current),
        "the origin belongs to a different repository"
    );
    let entries = git(
        root,
        &["config", "--get-regexp", r"^remote\.origin\.(url|pushurl)$"],
        None,
    )?;
    let proposed = url.replacen(slug, current, 1);
    let option = format!("remote.origin.url={proposed}");
    let routes_match = |arguments: &[&str]| -> Result<bool> {
        let command = ["-c", &option, "remote", "get-url"];
        let routes = git(root, &[command.as_slice(), arguments].concat(), None)?;
        let mut urls = routes.lines();
        Ok([url, proposed.as_str()].into_iter().all(|expected| {
            urls.next()
                .is_some_and(|actual| rules::origin_rules::same_origin(expected, actual))
        }) && urls.next().is_none())
    };
    ensure!(
        entries.lines().eq([format!("remote.origin.url {url}")])
            && routes_match(&["--all", "origin"])?
            && routes_match(&["--push", "--all", "origin"])?,
        "migration needs one local origin for fetching and pushing"
    );
    Ok(proposed)
}

pub(super) fn preview(repo: &str, from: &str) -> Result<()> {
    let (github, target, former) = review_policy::verify_rename(repo, from)?;
    let root = state::checkout(&std::env::current_dir()?)?;
    let origin = replacement(&root, &former, repo)?;
    let signers = super::context::signers_for_login(&github, &github.login)?;
    let rename = state::rename::Rename {
        former: &former,
        current: state::Destination {
            repository: repo.to_owned(),
            repository_id: target.repository_id,
            owner_id: target.owner_id,
            required: true,
        },
        signers: signers.path(),
    };
    let home = super::evidence::home()?;
    rename.check(&root, &home)?;
    review_policy::copy_policy(&home, repo, &former, false)?;
    println!("The proposed origin for {repo} is {origin}.");
    Ok(())
}
