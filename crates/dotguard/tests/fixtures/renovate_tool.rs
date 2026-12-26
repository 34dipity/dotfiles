use std::path::Path;

const FIXTURE_ID: u32 = 1000;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let executable = std::env::current_exe().unwrap();
    match executable.file_stem().unwrap().to_str().unwrap() {
        "id" => println!("{FIXTURE_ID}"),
        "docker" => docker(&args),
        "chezmoi" => {
            assert_eq!(
                std::env::var("MISE_NOT_FOUND_AUTO_INSTALL").unwrap(),
                "false"
            );
            assert_eq!(std::env::var("MISE_AUTO_PRUNE").unwrap(), "false");
            assert_eq!(
                args,
                [
                    "execute-template",
                    "{{ .doppler.project }}/{{ .doppler.config }}"
                ]
            );
            println!(
                "{}",
                std::env::var("RENOVATE_FIXTURE_DOPPLER_SCOPE").unwrap()
            );
        }
        "doppler" => {
            let home = std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap();
            let [scope_flag, scope_directory, command @ ..] = args.as_slice() else {
                panic!("missing authentication scope")
            };
            assert_eq!(scope_flag, "--scope");
            assert_eq!(scope_directory, &home);
            assert!(Path::new(&home).is_absolute());
            assert!(!std::env::current_dir().unwrap().starts_with(&home));
            assert_eq!(
                command,
                [
                    "secrets",
                    "get",
                    "RENOVATE_GITHUB_COM_TOKEN",
                    "--plain",
                    "--project",
                    "managed-project",
                    "--config",
                    "prd",
                    "--timeout",
                    "5s",
                    "--no-check-version"
                ]
            );
            std::fs::write(
                std::env::var_os("RENOVATE_FIXTURE_DOPPLER_CALL").unwrap(),
                args.join("\n"),
            )
            .unwrap();
            if std::env::var("RENOVATE_FIXTURE_DOPPLER_FAIL").unwrap() == "1" {
                eprintln!("synthetic-credential-error");
                std::process::exit(1);
            }
            println!(
                "{}",
                std::env::var("RENOVATE_FIXTURE_DOPPLER_TOKEN").unwrap()
            );
        }
        "dotguard-renovate" => {
            assert!(!args.is_empty());
            let status =
                std::process::Command::new(std::env::var_os("RENOVATE_FIXTURE_BACKEND").unwrap())
                    .arg("different-source-build")
                    .args(&args[1..])
                    .status()
                    .unwrap();
            std::process::exit(status.code().unwrap_or(1));
        }
        name => panic!("unexpected fixture executable: {name}"),
    }
}

fn docker(args: &[String]) {
    if let Some(slot) = std::env::var_os("RENOVATE_FIXTURE_SLOT") {
        let slot = Path::new(&slot);
        let cache = args
            .iter()
            .find_map(|arg| arg.strip_suffix(":/cache:rw"))
            .unwrap_or_default();
        std::fs::write(slot, cache).unwrap();
        if !slot.ends_with("again") {
            let peer = slot.with_file_name(if slot.ends_with("first") {
                "second"
            } else {
                "first"
            });
            std::fs::write(slot.with_extension("ready"), "").unwrap();
            let start = std::time::Instant::now();
            while !peer.with_extension("ready").exists() {
                assert!(start.elapsed() < std::time::Duration::from_secs(15));
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            if !cache.is_empty() && std::fs::read_to_string(peer).unwrap() == cache {
                eprintln!("two lookups mounted the same cache");
                std::process::exit(1);
            }
        }
    }
    if let Ok(expected) = std::env::var("RENOVATE_FIXTURE_EXPECT_GITHUB_TOKEN") {
        let actual = std::env::var("GITHUB_COM_TOKEN").ok();
        if expected.is_empty() {
            assert_eq!(actual, None);
            assert!(!args.iter().any(|arg| arg == "GITHUB_COM_TOKEN"));
        } else {
            assert_eq!(actual.as_deref(), Some(expected.as_str()));
            assert!(args.iter().any(|arg| arg == "GITHUB_COM_TOKEN"));
            assert!(!args.iter().any(|arg| arg.contains(&expected)));
        }
    }
    let image = args
        .iter()
        .position(|arg| arg.starts_with("renovate/renovate:"))
        .unwrap();
    std::fs::write(
        std::env::var_os("RENOVATE_FIXTURE_ARGS").unwrap(),
        args[image + 1..].join("\n"),
    )
    .unwrap();
    if args[image + 1..].iter().any(|arg| !arg.starts_with("--")) {
        eprintln!("FATAL: repositories list not supported when platform=local");
        std::process::exit(1);
    }
    let snapshot = Path::new(
        args.iter()
            .find_map(|arg| arg.strip_suffix(":/repo:ro"))
            .unwrap(),
    );
    assert!(
        snapshot.join(".git").is_dir(),
        "snapshot has its own Git directory"
    );
    assert!(
        snapshot.join(".git/index").is_file(),
        "snapshot has its own index"
    );
    assert_eq!(
        std::fs::read_to_string(snapshot.join("Cargo.toml")).unwrap(),
        std::env::var("RENOVATE_FIXTURE_MANIFEST").unwrap(),
    );
    if std::env::var_os("RENOVATE_FIXTURE_FAIL").is_some() {
        if args.iter().any(|arg| arg == "LOG_FORMAT=json") {
            println!("{}", r#"{"level":40,"msg":"private warning"}"#);
            println!(
                "{}",
                r#"{"level":50,"msg":"unhandledRejection","err":{"code":"ENOENT","stack":"private trace"}}"#
            );
            println!(
                "{}",
                r#"{"level":60,"msg":"Lookup\nfailed","headers":"private header"}"#
            );
        }
        eprintln!("fixture: Renovate failed before producing a report");
        std::process::exit(1);
    }
    if let Some(directory) = args.iter().find_map(|arg| arg.strip_suffix(":/report:rw")) {
        let lost = std::env::var_os("RENOVATE_FIXTURE_LOSE_REPORT").is_some();
        if mounted_before(directory) || lost {
            return;
        }
        let name = args
            .iter()
            .find_map(|arg| arg.strip_prefix("RENOVATE_REPORT_PATH=/report/"))
            .unwrap();
        let report = std::env::var_os("RENOVATE_FIXTURE_REPORT").map_or_else(
            || br#"{"repositories":{"local":{"packageFiles":{}}}}"#.to_vec(),
            |path| std::fs::read(path).unwrap(),
        );
        std::fs::write(Path::new(directory).join(name), report).unwrap();
    }
}

/// Records the report directory and returns whether an earlier container mounted the same path.
/// OrbStack can show a container the deleted directory of a repeated path, and the host then never gets the report.
fn mounted_before(directory: &str) -> bool {
    let ledger = std::env::var_os("RENOVATE_FIXTURE_REPORT_MOUNTS").unwrap();
    let mounts = std::fs::read_to_string(&ledger).unwrap_or_default();
    std::fs::write(&ledger, format!("{mounts}{directory}\n")).unwrap();
    mounts.lines().any(|mount| mount == directory)
}
