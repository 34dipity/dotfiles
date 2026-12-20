//! The Bash forms that Nushell refuses or runs with another meaning.

/// One fact about a parsed Bash command.
#[derive(Clone, Copy, Debug)]
pub enum Node<'a> {
    Syntax { kind: &'a str, operator: &'a str },
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Form {
    Expansion,
    Substitution,
    List,
    Declaration,
    Compound,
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
    }
}
