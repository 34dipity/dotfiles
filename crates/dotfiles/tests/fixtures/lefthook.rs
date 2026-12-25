//! A stand-in for lefthook that fails to load its configuration.
//! With `FIXTURE_LEFTHOOK_JOB` it loads the configuration and fails that job, as Lefthook prints a failure on standard output.
//! With `FIXTURE_LEFTHOOK_REFUSAL` set as well, the job prints a refusal record of its own.
//! With `FIXTURE_LEFTHOOK_NEEDS_TRUST` it starts as a mise shim does in paranoid mode.
//! It fails until the log that the variable names holds a `trust --quiet` call of the stand-in for mise.
//! After that call, `dump` prints a configuration without the running hook.

fn main() {
    if let Some(log) = std::env::var_os("FIXTURE_LEFTHOOK_NEEDS_TRUST") {
        let trusted = std::fs::read_to_string(log)
            .is_ok_and(|calls| calls.lines().any(|call| call.starts_with("trust --quiet ")));
        if !trusted {
            eprintln!("fixture: the mise configuration is not trusted");
            std::process::exit(1);
        }
        if std::env::args().nth(1).as_deref() == Some("dump") {
            println!("pre-push: {{}}");
        }
        return;
    }
    let job = std::env::var("FIXTURE_LEFTHOOK_JOB").ok();
    match (std::env::args().nth(1).as_deref(), job) {
        (Some("dump"), None) => {
            eprintln!("fixture: invalid lefthook configuration");
            std::process::exit(1);
        }
        (Some("dump"), Some(_)) => println!("pre-push: {{}}"),
        (Some("run"), Some(job)) => {
            println!("\u{1f94a} lefthook v2.2.1 hook: pre-push");
            println!("\u{1b}[1mchecking the change\u{1b}[0m");
            println!("the change lacks an issue");
            if std::env::var_os("FIXTURE_LEFTHOOK_REFUSAL").is_some() {
                println!(
                    "dotfiles-refusal/2 {{\"rule\":\"tool.stale\",\"cause\":\"the installed tool is stale\",\"evidence\":[\"fixture\"],\"next\":\"just install-pr-workflow\",\"bypass\":null}}"
                );
            }
            println!("\nexit status 1");
            println!("\u{1f94a} {job} (0.03 seconds)");
            std::process::exit(1);
        }
        _ => {}
    }
}
