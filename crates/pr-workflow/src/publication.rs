//! The publication of a finished restack whose push failed.

use super::{Lease, Target, gh_stack, require_checkout};
use anyhow::Result;

/// Publishes the head of every active stack branch under the stack lease, without another restack.
/// gh-stack's `sync` leases its push only in the run that rebased, so running it again can't publish the rewritten heads.
pub(super) fn push(target: &Target) -> Result<()> {
    require_checkout(target)?;
    let lease = Lease::acquire()?;
    gh_stack(target, Some(&lease), &["push"])
}
