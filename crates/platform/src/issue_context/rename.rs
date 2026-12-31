//! Validate issue contexts before an account rename.

use super::{
    Destination, EXPANDED_MANIFEST, Local, SCHEMA, STATE, authenticate, common_git, existing_state,
};
use anyhow::{Context as _, Result, ensure};
use std::fs;
use std::path::{Path, PathBuf};

struct Snapshot {
    path: PathBuf,
    bytes: Vec<u8>,
    local: Local,
}

impl Snapshot {
    fn read(root: &Path, home: &Path) -> Result<Option<Self>> {
        if !home.join(STATE).try_exists()? {
            return Ok(None);
        }
        let Some(path) = existing_state(root, home)? else {
            return Ok(None);
        };
        ensure!(
            fs::symlink_metadata(&path)?.is_file(),
            "expected an issue-context file"
        );
        let bytes = fs::read(&path)?;
        let local = serde_json::from_slice(&bytes)?;
        Ok(Some(Self { path, bytes, local }))
    }

    fn unchanged(&self, root: &Path, home: &Path) -> Result<()> {
        ensure!(
            existing_state(root, home)?.as_ref() == Some(&self.path)
                && fs::symlink_metadata(&self.path)?.is_file()
                && fs::read(&self.path)? == self.bytes,
            "issue contexts changed during the checkout migration"
        );
        Ok(())
    }
}

fn history(state: &Path, receipt: &super::Receipt) -> Result<()> {
    let path = state.with_file_name(&receipt.object);
    match fs::symlink_metadata(&path) {
        Ok(info) => {
            ensure!(info.is_file(), "expected an issue-context history file");
            let saved: super::Receipt = serde_json::from_slice(&fs::read(path)?)?;
            ensure!(saved == *receipt, "signed issue-context history differs");
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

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

    fn validate(&self, root: &Path, snapshot: &Snapshot) -> Result<()> {
        let local = &snapshot.local;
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
            history(&snapshot.path, receipt)?;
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

    /// Hold the repository lock while changing its local origin.
    ///
    /// # Errors
    /// Rejects a registered checkout or an unsuccessful change.
    pub fn apply(
        &self,
        root: &Path,
        home: &Path,
        move_origin: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        let state = super::state_for(root, home)?;
        let lock = fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(state.with_extension("lock"))?;
        lock.lock()?;
        ensure!(
            Snapshot::read(root, home)?.is_none(),
            "{} has registered contexts that need new signatures",
            self.current.repository
        );
        move_origin()
    }

    /// Check every registered branch before changing any of them.
    ///
    /// # Errors
    /// Rejects an untrusted signature, repository, or local manifest.
    pub fn check(&self, root: &Path, home: &Path) -> Result<()> {
        if let Some(snapshot) = Snapshot::read(root, home)? {
            self.validate(root, &snapshot)?;
            snapshot.unchanged(root, home)?;
        }
        Ok(())
    }
}
