//! The native shell, window, and child arguments for the Linux terminal launcher.

/// Consume the launcher's marker once, preserving arguments after an explicit child request.
#[must_use]
pub fn child_arguments<T: PartialEq<str>>(explicit: bool, arguments: &[T]) -> (bool, &[T]) {
    match arguments {
        [first, remaining @ ..] if !explicit && first == "--child" => (true, remaining),
        _ => (explicit, arguments),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shell {
    Nu,
    Bash,
    Zsh,
}

#[must_use]
pub const fn shell(nu: bool, mac: bool) -> Shell {
    match (nu, mac) {
        (true, _) => Shell::Nu,
        (false, true) => Shell::Zsh,
        (false, false) => Shell::Bash,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Window {
    Kitty,
    Gnome,
}

#[must_use]
pub const fn window(kitty: bool, gnome: bool) -> Option<Window> {
    match (kitty, gnome) {
        (true, _) => Some(Window::Kitty),
        (false, true) => Some(Window::Gnome),
        (false, false) => None,
    }
}

#[cfg(kani)]
#[kani::proof]
#[kani::unwind(16)]
fn the_launcher_consumes_at_most_one_marker() {
    extern crate alloc;
    let explicit = kani::any();
    let marked = kani::any();
    let arg = if marked { "--child" } else { "arg" };
    let args = [alloc::string::String::from(arg)];
    let (child, rest) = child_arguments(explicit, &args);
    assert_eq!(child, explicit || marked);
    assert_eq!(rest.is_empty(), marked && !explicit);
    kani::cover!(marked && explicit && !rest.is_empty());
}

#[cfg(kani)]
#[kani::proof]
fn the_first_available_program_wins() {
    let primary = kani::any();
    let fallback = kani::any();
    let selected = window(primary, fallback);
    assert_eq!(selected == Some(Window::Kitty), primary);
    assert_eq!(selected == Some(Window::Gnome), !primary && fallback);
    assert_eq!(shell(primary, fallback) == Shell::Nu, primary);
    assert_eq!(shell(primary, fallback) == Shell::Zsh, !primary && fallback);
    kani::cover!(selected.is_none());
}

#[cfg(test)]
mod tests {
    extern crate alloc;
    use super::*;

    #[test]
    fn launches_prefer_installed_programs_and_preserve_arguments() {
        for fallback in [false, true] {
            assert_eq!(window(true, fallback), Some(Window::Kitty));
            assert_eq!(shell(true, fallback), Shell::Nu);
        }
        assert_eq!(window(false, false), None);
        assert_eq!(window(false, true), Some(Window::Gnome));
        assert_eq!(shell(false, true), Shell::Zsh);
        assert_eq!(shell(false, false), Shell::Bash);

        let marker = alloc::string::String::from("--child");
        let args = [marker, alloc::string::String::from("example")];
        let (child, rest) = child_arguments(false, &args);
        assert!(child);
        assert_eq!(rest, ["example"]);
        assert_eq!(child_arguments(true, &args), (true, args.as_slice()));
        assert_eq!(child_arguments(false, rest), (false, rest));
    }
}
