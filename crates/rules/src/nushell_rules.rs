//! The Bash forms that Nushell refuses or runs with another meaning.

/// One fact about a parsed Bash command.
#[derive(Clone, Copy, Debug)]
pub enum Node<'a> {
    Syntax {
        kind: &'a str,
        operator: &'a str,
    },
    Assignment,
    Redirection,
    Background,
    LineJoin,
    Unquoted(&'a str),
    Call {
        name: &'a str,
        arguments: &'a [&'a str],
    },
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(kani, derive(kani::Arbitrary))]
pub enum Form {
    Expansion,
    Substitution,
    List,
    Declaration,
    Compound,
    Redirection,
    Background,
    Escape,
    Continuation,
    Builtin,
    Shadowed,
}

/// Whether the user would paste a fenced block into the interactive shell.
#[must_use]
pub fn handed_over(language: &str, text: &str) -> bool {
    matches!(language, "sh" | "bash" | "zsh" | "shell") && !text.starts_with("#!")
}

/// The measured difference between Bash and Nushell 0.116 at one node.
#[must_use]
pub fn misread(node: Node<'_>) -> Option<Form> {
    match node {
        Node::Syntax { kind, operator } => match kind {
            "ParamExp" | "ArithmExp" => Some(Form::Expansion),
            "CmdSubst" | "ProcSubst" => Some(Form::Substitution),
            "DeclClause" => Some(Form::Declaration),
            "IfClause" | "WhileClause" | "ForClause" | "CaseClause" | "FuncDecl" | "TestClause"
            | "ArithmCmd" | "LetClause" | "Block" => Some(Form::Compound),
            "BinaryCmd" if operator != "|" => Some(Form::List),
            _ => None,
        },
        Node::Assignment => Some(Form::Declaration),
        Node::Redirection => Some(Form::Redirection),
        Node::Background => Some(Form::Background),
        Node::LineJoin => Some(Form::Continuation),
        Node::Unquoted(text) => text.contains('\\').then_some(Form::Escape),
        Node::Call { name, arguments } => {
            let shadowed = match name {
                "[" => return Some(Form::Compound),
                "source" | "." | "eval" | "unset" | "alias" | "set" | "shopt" | "trap"
                | "pushd" | "popd" => return Some(Form::Builtin),
                "find" | "open" | "ps" | "sort" | "uniq" | "date" | "sleep" | "split" | "watch"
                | "join" | "tee" => !arguments.is_empty(),
                "mkdir" | "du" | "echo" | "kill" => {
                    arguments.iter().any(|argument| argument.starts_with('-'))
                }
                "cp" => arguments
                    .iter()
                    .filter_map(|argument| argument.strip_prefix('-'))
                    .any(|flags| flags.contains(|flag| !matches!(flag, 'r' | 'f' | 'v'))),
                _ => false,
            };
            shadowed.then_some(Form::Shadowed)
        }
    }
}

/// The correction for a form, in the words the agent reads.
#[must_use]
pub const fn advice(form: Form) -> &'static str {
    match form {
        Form::Expansion => {
            "Nushell refuses `$NAME` and leaves it as text inside double quotes, so write the value."
        }
        Form::Substitution => {
            "Nushell doesn't run `$(...)`, backticks, or `<(...)`, so write the result."
        }
        Form::List => "Nushell refuses `&&` and `||`, so put each command on its own line.",
        Form::Declaration => {
            "Nushell has no `export` or lone `NAME=value`, so put `NAME=value` before the command that reads it."
        }
        Form::Compound => "Nushell reads Bash conditions, loops, and blocks differently.",
        Form::Redirection => {
            "Nushell passes `>` and `<` to the command as text, so use the command's own file option."
        }
        Form::Background => "Nushell passes `&` to the command as text, so remove it.",
        Form::Escape => "Nushell keeps a backslash outside quotes, so quote the word.",
        Form::Continuation => "Nushell doesn't join lines at a backslash, so write one line.",
        Form::Builtin => "Nushell doesn't have this Bash built-in.",
        Form::Shadowed => {
            "A Nushell command of the same name takes other arguments, so write `^` before the name."
        }
    }
}

#[cfg(kani)]
mod proofs {
    use super::*;

    #[kani::proof]
    #[kani::unwind(12)]
    fn a_pipe_is_the_only_operator_both_shells_share() {
        let kind = "BinaryCmd";
        let operator = match kani::any::<u8>() {
            0 => "|",
            1 => "&&",
            2 => "||",
            _ => "|&",
        };
        let form = misread(Node::Syntax { kind, operator });
        assert!(form.is_none() == (operator == "|"));
        kani::cover!(form.is_none());
        kani::cover!(form == Some(Form::List));
    }

    #[kani::proof]
    #[kani::unwind(8)]
    fn a_shell_block_reaches_the_user_unless_it_starts_with_a_shebang() {
        let (language, shell) = match kani::any::<u8>() {
            0 => ("sh", true),
            1 => ("bash", true),
            2 => ("zsh", true),
            3 => ("shell", true),
            4 => ("nu", false),
            _ => ("", false),
        };
        let bytes: [u8; 2] = kani::any();
        if let Ok(text) = core::str::from_utf8(&bytes) {
            let handed = handed_over(language, text);
            assert!(handed == (shell && bytes != *b"#!"));
            kani::cover!(handed);
            kani::cover!(!handed);
        }
    }

    #[kani::proof]
    fn every_form_has_advice() {
        let form: Form = kani::any();
        assert!(!advice(form).is_empty());
        kani::cover!(form == Form::Expansion);
        kani::cover!(form == Form::Shadowed);
    }

    #[kani::proof]
    #[kani::unwind(4)]
    fn an_unquoted_byte_keeps_its_meaning_unless_it_is_a_backslash() {
        let bytes: [u8; 1] = kani::any();
        if let Ok(text) = core::str::from_utf8(&bytes) {
            let escaped = misread(Node::Unquoted(text)) == Some(Form::Escape);
            assert!(escaped == (bytes == *b"\\"));
            kani::cover!(escaped);
            kani::cover!(!escaped);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_bash_form_names_its_difference() {
        for (kind, form) in [
            ("ParamExp", Some(Form::Expansion)),
            ("ArithmExp", Some(Form::Expansion)),
            ("CmdSubst", Some(Form::Substitution)),
            ("ProcSubst", Some(Form::Substitution)),
            ("DeclClause", Some(Form::Declaration)),
            ("IfClause", Some(Form::Compound)),
            ("WhileClause", Some(Form::Compound)),
            ("ForClause", Some(Form::Compound)),
            ("CaseClause", Some(Form::Compound)),
            ("FuncDecl", Some(Form::Compound)),
            ("TestClause", Some(Form::Compound)),
            ("ArithmCmd", Some(Form::Compound)),
            ("LetClause", Some(Form::Compound)),
            ("Block", Some(Form::Compound)),
            ("CallExpr", None),
            ("Subshell", None),
            ("DblQuoted", None),
        ] {
            let node = Node::Syntax { kind, operator: "" };
            assert_eq!(misread(node), form, "{kind}");
        }
        for (operator, form) in [
            ("|", None),
            ("&&", Some(Form::List)),
            ("||", Some(Form::List)),
            ("|&", Some(Form::List)),
        ] {
            let kind = "BinaryCmd";
            assert_eq!(misread(Node::Syntax { kind, operator }), form, "{operator}");
        }
        for (node, form) in [
            (Node::Assignment, Some(Form::Declaration)),
            (Node::Redirection, Some(Form::Redirection)),
            (Node::Background, Some(Form::Background)),
            (Node::LineJoin, Some(Form::Continuation)),
            (Node::Unquoted("a\\ b"), Some(Form::Escape)),
            (Node::Unquoted("a/b"), None),
        ] {
            assert_eq!(misread(node), form, "{node:?}");
        }
    }

    #[test]
    fn a_shared_name_keeps_its_meaning_until_its_arguments_differ() {
        let call = |name, arguments| misread(Node::Call { name, arguments });
        assert_eq!(call("[", &["-f", "x", "]"]), Some(Form::Compound));
        for name in [
            "source", ".", "eval", "unset", "alias", "set", "shopt", "trap", "pushd", "popd",
        ] {
            assert_eq!(call(name, &["x"]), Some(Form::Builtin), "{name}");
        }
        for name in [
            "find", "open", "ps", "sort", "uniq", "date", "sleep", "split", "watch", "join", "tee",
        ] {
            assert_eq!(call(name, &["x"]), Some(Form::Shadowed), "{name}");
            assert_eq!(call(name, &[]), None, "{name}");
        }
        for name in ["mkdir", "cp", "du", "echo", "kill"] {
            assert_eq!(call(name, &["x", "-p"]), Some(Form::Shadowed), "{name}");
            assert_eq!(call(name, &["x-p"]), None, "{name}");
        }
        assert_eq!(call("cp", &["-rf", "a", "b"]), None);
        assert_eq!(call("cp", &["-R", "a", "b"]), Some(Form::Shadowed));
        assert_eq!(call("just", &["--list"]), None);
    }

    #[test]
    fn only_a_shell_block_without_a_shebang_reaches_the_user() {
        for language in ["sh", "bash", "zsh", "shell"] {
            assert!(handed_over(language, "ls"));
            assert!(!handed_over(language, "#!/bin/sh\nls"));
        }
        assert!(!handed_over("nu", "ls"));
        assert!(!handed_over("", "ls"));
    }

    #[test]
    fn every_form_gives_its_own_advice() {
        for (form, word) in [
            (Form::Expansion, "`$NAME`"),
            (Form::Substitution, "`$(...)`"),
            (Form::List, "`&&`"),
            (Form::Declaration, "`export`"),
            (Form::Compound, "loops"),
            (Form::Redirection, "`>`"),
            (Form::Background, "`&`"),
            (Form::Escape, "quotes"),
            (Form::Continuation, "one line"),
            (Form::Builtin, "built-in"),
            (Form::Shadowed, "`^`"),
        ] {
            assert!(advice(form).contains(word), "{form:?}");
        }
    }
}
