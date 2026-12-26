//! Preserve host directives and the order of both managed SSH includes.

extern crate alloc;

pub const SSH_INCLUDE: &str = "Include ~/.config/dotfiles/ssh-agent.conf";
/// The generated host logins precede the agent include, because the agent file ends inside `Host *`.
pub const HOSTS_INCLUDE: &str = "Include ~/.local/state/hosts/ssh_config";
const MANAGED_INCLUDES: [&str; 2] = [HOSTS_INCLUDE, SSH_INCLUDE];

/// The lines of `str::lines`, split by byte position, which Kani checks far faster than a character search.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    text.as_bytes()
        .split_inclusive(|byte| *byte == b'\n')
        .map(move |segment| {
            let (line, after) = rest.split_at_checked(segment.len()).unwrap_or((rest, ""));
            rest = after;
            line.strip_suffix('\n')
                .map_or(line, |line| line.strip_suffix('\r').unwrap_or(line))
        })
}

#[must_use]
pub fn ssh_config_preserved(current: &str, rendered: &str) -> bool {
    let host_line =
        |line: &&str| !line.trim().is_empty() && !MANAGED_INCLUDES.contains(&line.trim());
    lines(rendered)
        .map(str::trim)
        .filter(|line| MANAGED_INCLUDES.contains(line))
        .eq(MANAGED_INCLUDES)
        && lines(current)
            .filter(host_line)
            .eq(lines(rendered).filter(host_line))
}

#[cfg(kani)]
mod proofs {
    use super::*;

    #[kani::proof]
    #[kani::unwind(160)]
    fn ssh_merge_preserves_bounded_host_content_and_rejects_deletion() {
        let bytes: [u8; 8] = kani::any();
        let Ok(host) = core::str::from_utf8(&bytes) else {
            return;
        };
        let managed = alloc::format!("{HOSTS_INCLUDE}\n{SSH_INCLUDE}");
        let rendered = alloc::format!("{managed}\n{host}");
        assert!(ssh_config_preserved(host, &rendered));
        assert_eq!(ssh_config_preserved(host, &managed), host.trim().is_empty());
        assert!(!ssh_config_preserved(
            host,
            &alloc::format!("{SSH_INCLUDE}\n{rendered}")
        ));
        assert!(!ssh_config_preserved(
            host,
            &alloc::format!("{SSH_INCLUDE}\n{HOSTS_INCLUDE}\n{host}")
        ));
        kani::cover!(!host.trim().is_empty());
        kani::cover!(host.trim().is_empty());
    }
}
