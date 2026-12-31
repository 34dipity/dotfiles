//! Validate issue contexts before an account rename.

use super::{
    Destination, EXPANDED_MANIFEST, Local, SCHEMA, STATE, authenticate, common_git, existing_state,
};
use anyhow::{Context as _, Result, ensure};
use std::fs;
use std::path::Path;

/// The two names of one personal repository and its trusted signing keys.
#[derive(Debug)]
pub struct Rename<'a> {
    pub former: &'a str,
    pub current: Destination,
    pub signers: &'a Path,
}

impl Rename<'_> {
    fn matches(&self, name: &str) -> bool {
        name.eq_ignore_ascii_case(self.former)
            || name.eq_ignore_ascii_case(&self.current.repository)
    }

    fn validate(&self, root: &Path, local: &Local) -> Result<()> {
        let name = rules::origin_rules::github_slug(local.origin.trim())
            .context("expected a GitHub origin in the issue contexts")?;
        ensure!(
            self.matches(name)
                && local.common_git == common_git(root)?
                && matches!(local.manifest.schema, SCHEMA | EXPANDED_MANIFEST),
            "owner-local issue-context identity differs"
        );
        for receipt in &local.manifest.receipts {
            authenticate(root, receipt, self.signers)?;
            let context = &receipt.context;
            let target = &context.destination;
            ensure!(
                self.matches(&target.repository)
                    && target.repository_id == self.current.repository_id
                    && target.owner_id == self.current.owner_id
                    && target.required
                    && context.issue.is_some_and(|issue| issue != 0)
                    && !context.scopes.is_empty(),
                "issue context belongs to a different destination or lacks an issue or scope"
            );
        }
        Ok(())
    }

    /// Check every registered branch before changing any of them.
    ///
    /// # Errors
    /// Rejects an untrusted signature, repository, or local manifest.
    pub fn check(&self, root: &Path, home: &Path) -> Result<()> {
        if home.join(STATE).try_exists()?
            && let Some(path) = existing_state(root, home)?
        {
            ensure!(
                fs::symlink_metadata(&path)?.is_file(),
                "expected an issue-context file"
            );
            self.validate(root, &serde_json::from_slice(&fs::read(path)?)?)?;
        }
        Ok(())
    }
}
