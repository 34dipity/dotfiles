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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AgentCheck {
    Skip,
    Report,
    Probe,
}

/// Only a known missing or invalid socket justifies a warning without a probe.
#[must_use]
pub const fn agent_check(is_socket: Option<bool>, time_left: bool) -> AgentCheck {
    match is_socket {
        Some(false) => AgentCheck::Report,
        Some(true) if time_left => AgentCheck::Probe,
        None | Some(true) => AgentCheck::Skip,
    }
}

/// Only exit status 2 of `ssh-add` means the agent was unreachable.
#[must_use]
pub const fn agent_unreachable(code: Option<i32>) -> bool {
    const NO_CONTACT: i32 = 2;
    matches!(code, Some(NO_CONTACT))
}

#[cfg(kani)]
mod proofs {
    use super::*;

    #[kani::proof]
    fn a_timeout_or_unknown_socket_cannot_trigger_a_restart_warning() {
        let socket: Option<bool> = kani::any();
        let time = kani::any();
        let action = agent_check(socket, time);
        assert_eq!(action == AgentCheck::Report, socket == Some(false));
        assert_eq!(action == AgentCheck::Probe, socket == Some(true) && time);
        kani::cover!(action == AgentCheck::Skip);
        kani::cover!(action == AgentCheck::Report);
        kani::cover!(action == AgentCheck::Probe);
    }

    #[kani::proof]
    fn only_failed_agent_contact_is_conclusive() {
        let code: Option<i32> = kani::any();
        assert_eq!(agent_unreachable(code), code == Some(2));
        kani::cover!(agent_unreachable(code));
        kani::cover!(!agent_unreachable(code));
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssh_merge_changes_only_the_two_managed_includes_in_order() {
        let host = "Include ~/.orbstack/ssh/config\nHost local\n HostName fixture.invalid\n";
        let rendered = alloc::format!("{HOSTS_INCLUDE}\n{SSH_INCLUDE}\n{host}");
        assert!(ssh_config_preserved(host, &rendered));
        assert!(ssh_config_preserved(&rendered, &rendered));
        assert!(ssh_config_preserved(
            &alloc::format!("{SSH_INCLUDE}\n{host}"),
            &rendered
        ));
        assert!(!ssh_config_preserved(
            host,
            &rendered.replace("fixture.invalid", "changed.invalid")
        ));
        assert!(!ssh_config_preserved(host, SSH_INCLUDE));
        assert!(!ssh_config_preserved(host, host));
        assert!(!ssh_config_preserved(
            host,
            &alloc::format!("{SSH_INCLUDE}\n{host}")
        ));
        assert!(!ssh_config_preserved(
            host,
            &alloc::format!("{SSH_INCLUDE}\n{HOSTS_INCLUDE}\n{host}")
        ));
    }

    #[test]
    fn lines_split_like_the_standard_library() {
        const TOKENS: [&str; 5] = ["a", " ", "\r", "\n", "é"];
        let alphabet: alloc::vec::Vec<u8> = (0..).zip(TOKENS).map(|(index, _)| index).collect();
        for word in crate::domain::words(&alphabet, 5) {
            let text: alloc::string::String = word
                .iter()
                .filter_map(|&index| TOKENS.get(usize::from(index)).copied())
                .collect();
            assert!(lines(&text).eq(text.lines()), "{text:?}");
        }
    }
}
