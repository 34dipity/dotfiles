//! Validate issue contexts before an account rename.

use super::{
    Destination, EXPANDED_MANIFEST, Local, SCHEMA, STATE, authenticate, common_git, existing_state,
};
use anyhow::{Context as _, Result, ensure};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Eq, PartialEq)]
struct Consumed {
    path: PathBuf,
    bytes: Vec<u8>,
    record: super::AdoptionApproval,
}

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

fn history(state: &Path, receipt: &super::Receipt) -> Result<bool> {
    let path = state.with_file_name(&receipt.object);
    match fs::symlink_metadata(&path) {
        Ok(info) => {
            ensure!(info.is_file(), "expected an issue-context history file");
            let saved: super::Receipt = serde_json::from_slice(&fs::read(path)?)?;
            ensure!(saved == *receipt, "signed issue-context history differs");
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.into()),
    }
    Ok(true)
}

fn retain_history(state: &Path, receipt: &super::Receipt) -> Result<()> {
    use std::io::Write as _;

    if !history(state, receipt)? {
        let mut file = tempfile::NamedTempFile::new_in(
            state.parent().context("missing issue-context directory")?,
        )?;
        serde_json::to_writer(file.as_file_mut(), receipt)?;
        file.as_file_mut().write_all(b"\n")?;
        file.as_file().sync_all()?;
        file.persist_noclobber(state.with_file_name(&receipt.object))?;
        ensure!(history(state, receipt)?, "missing signed history");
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

    fn consumed(&self, root: &Path, home: &Path) -> Result<Option<Consumed>> {
        if !home.join(STATE).try_exists()? {
            return Ok(None);
        }
        let path = super::checkout_state_for(root, home)?.with_extension("adopted.json");
        match fs::symlink_metadata(&path) {
            Ok(info) => ensure!(info.is_file(), "expected a consumed adoption file"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        }
        let bytes = fs::read(&path)?;
        let record: super::AdoptionApproval = serde_json::from_slice(&bytes)?;
        let baseline = &record.baseline;
        let target = &baseline.destination;
        let origin = rules::origin_rules::github_slug(record.origin.trim());
        ensure!(
            record.checkout == root
                && record.common_git == common_git(root)?
                && origin.is_some_and(|name| self.matches(name))
                && baseline.schema == SCHEMA
                && !baseline.adopted
                && baseline.issue.is_some_and(|issue| issue != 0)
                && !baseline.scopes.is_empty()
                && self.matches(&target.repository)
                && target.required
                && target.repository_id == self.current.repository_id
                && target.owner_id == self.current.owner_id,
            "consumed adoption belongs to a different checkout or destination"
        );
        Ok(Some(Consumed {
            path,
            bytes,
            record,
        }))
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
    /// Rejects a registration, signature, or checkout that fails validation.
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
        let saved = self.consumed(root, home)?;
        let move_origin = || -> Result<()> {
            let unchanged = || -> Result<()> {
                let current = self.consumed(root, home)?;
                ensure!(saved == current, "consumed adoption changed");
                Ok(())
            };
            unchanged()?;
            move_origin()?;
            unchanged()?;
            let Some(mut saved) = saved else {
                return Ok(());
            };
            let origin = super::binding(root)?.origin;
            let name = rules::origin_rules::github_slug(origin.trim());
            ensure!(
                name.is_some_and(|slug| slug.eq_ignore_ascii_case(&self.current.repository)),
                "the migrated adoption origin differs"
            );
            let repository = &mut saved.record.baseline.destination.repository;
            let renamed = !repository.eq_ignore_ascii_case(&self.current.repository);
            if renamed {
                repository.clone_from(&self.current.repository);
            }
            if renamed || saved.record.origin != origin {
                saved.record.origin = origin;
                super::write(&saved.path, &saved.record)?;
            }
            Ok(())
        };
        let Some(mut snapshot) = Snapshot::read(root, home)? else {
            return move_origin();
        };
        self.validate(root, &snapshot)?;
        let mut changed = false;
        for receipt in &mut snapshot.local.manifest.receipts {
            retain_history(&snapshot.path, receipt)?;
            let repository = &receipt.context.destination.repository;
            if !repository.eq_ignore_ascii_case(&self.current.repository) {
                let mut context = receipt.context.clone();
                context
                    .destination
                    .repository
                    .clone_from(&self.current.repository);
                let replacement = super::signed(root, context)?;
                authenticate(root, &replacement, self.signers)?;
                retain_history(&snapshot.path, &replacement)?;
                *receipt = replacement;
                changed = true;
            }
        }
        snapshot.unchanged(root, home)?;
        move_origin()?;
        let binding = super::binding(root)?;
        let local = &snapshot.local;
        ensure!(
            binding.common_git == local.common_git
                && rules::origin_rules::github_slug(binding.origin().trim())
                    .is_some_and(|name| name.eq_ignore_ascii_case(&self.current.repository)),
            "the migrated checkout differs from its registered destination"
        );
        snapshot.unchanged(root, home)?;
        if changed || local.origin != binding.origin() {
            snapshot.local.origin = binding.origin;
            super::write(&snapshot.path, &snapshot.local)?;
            ensure!(
                super::local_for(root, home)?.receipts == snapshot.local.manifest.receipts,
                "the migrated issue contexts differ"
            );
        }
        Ok(())
    }

    /// Check every registered branch before changing any of them.
    ///
    /// # Errors
    /// Rejects an untrusted signature, repository, or local manifest.
    pub fn check(&self, root: &Path, home: &Path) -> Result<()> {
        self.consumed(root, home)?;
        if let Some(snapshot) = Snapshot::read(root, home)? {
            self.validate(root, &snapshot)?;
            snapshot.unchanged(root, home)?;
        }
        Ok(())
    }
}
