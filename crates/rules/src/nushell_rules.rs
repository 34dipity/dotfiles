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
                "source" | "." | "eval" | "unset" | "alias" => return Some(Form::Builtin),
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
