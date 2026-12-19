//! pnpm declarations that select no registry release.

use super::report::Record;
use serde_json::{Map, Value};

const MANAGER: &str = "npm";
/// Each value names [whichever version the workspace holds](https://pnpm.io/workspaces#publishing-workspace-packages).
const WORKSPACE_VALUES: [&str; 3] = ["workspace:*", "workspace:^", "workspace:~"];
const OVERRIDES: &str = "pnpm-workspace.overrides";
/// The override value that [removes a dependency](https://pnpm.io/settings/dependency-resolution#dependency-type-selectors).
const REMOVED: &str = "-";

/// A package manifest and the pnpm lockfile that owns it, as the producer extracted them.
pub(super) struct Package {
    file: String,
    name: String,
    lock: String,
}

/// Incomplete metadata supplies no package, so its declarations stay unverified.
pub(super) fn packages(managers: &Map<String, Value>) -> Vec<Package> {
    managers
        .get(MANAGER)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|file| {
            let text = |value: Option<&Value>| value.and_then(Value::as_str).map(str::to_owned);
            let metadata = file.get("managerData")?;
            Some(Package {
                file: text(file.get("packageFile"))?,
                name: text(metadata.get("packageJsonName"))?,
                lock: text(metadata.get("pnpmLockFile"))?,
            })
        })
        .collect()
}

pub(super) fn covers(packages: &[Package], record: &Record) -> bool {
    let dependency = &record.dependency;
    if record.manager != MANAGER
        || dependency.skip_reason.as_deref() != Some("unspecified-version")
        || dependency.current_digest.is_some()
        || dependency.locked_version.is_some()
    {
        return false;
    }
    let Some(value) = dependency.current_value.as_deref() else {
        return false;
    };
    if dependency.dep_type.as_deref() == Some(OVERRIDES) {
        return value == REMOVED;
    }
    WORKSPACE_VALUES.contains(&value)
        && dependency.package_name.as_deref() == Some(dependency.dep_name.as_str())
        && local_package(packages, &record.file, &dependency.dep_name)
}

fn local_package(packages: &[Package], file: &str, name: &str) -> bool {
    packages
        .iter()
        .find(|package| package.file == file)
        .is_some_and(|importer| {
            packages
                .iter()
                .filter(|package| {
                    package.file != file && package.name == name && package.lock == importer.lock
                })
                .count()
                == 1
        })
}

#[cfg(test)]
mod tests {
    use super::super::report::parse;
    use serde_json::{Value, json};

    const TYPES: &str = "minor patch pin pinDigest";
    const LOCK: &str = "console/pnpm-lock.yaml";

    fn manifest(file: &str, name: &str, lock: &str, deps: &Value) -> Value {
        json!({
            "packageFile": file,
            "managerData": {"packageJsonName": name, "pnpmLockFile": lock},
            "deps": deps,
        })
    }

    fn report(files: &Value) -> Value {
        json!({"repositories": {"local": {"packageFiles": {"npm": files}}}})
    }

    fn workspace() -> Value {
        report(&json!([
            manifest(
                "console/package.json",
                "console",
                LOCK,
                &json!([{
                    "depType": "dependencies", "depName": "@example/settings",
                    "packageName": "@example/settings", "currentValue": "workspace:*",
                    "skipReason": "unspecified-version", "updates": [],
                }]),
            ),
            manifest(
                "console/packages/settings/package.json",
                "@example/settings",
                LOCK,
                &json!([]),
            ),
        ]))
    }

    fn removed_override() -> Value {
        report(&json!([{
            "packageFile": "console/pnpm-workspace.yaml",
            "managerData": {"pnpmLockFile": LOCK},
            "deps": [{
                "depName": "parent>child", "packageName": "child",
                "depType": "pnpm-workspace.overrides", "currentValue": "-",
                "skipReason": "unspecified-version", "updates": [],
            }],
        }]))
    }

    fn files(report: &mut Value) -> &mut Value {
        &mut report["repositories"]["local"]["packageFiles"]["npm"]
    }

    fn admitted(report: &Value) -> bool {
        parse(&serde_json::to_vec(report).unwrap(), TYPES).is_ok()
    }

    fn refuses_each(base: &Value, changes: &[(&str, Value)]) {
        for (field, value) in changes {
            let mut altered = base.clone();
            files(&mut altered)[0]["deps"][0][*field] = value.clone();
            assert!(!admitted(&altered), "{field}: {value}");
        }
    }

    #[test]
    fn a_workspace_package_under_the_same_lockfile_needs_no_lookup() {
        let mut report = workspace();
        for value in ["workspace:*", "workspace:^", "workspace:~"] {
            files(&mut report)[0]["deps"][0]["currentValue"] = json!(value);
            assert!(admitted(&report), "{value}");
        }
    }

    #[test]
    fn a_workspace_declaration_without_one_local_package_is_refused() {
        for (path, value) in [
            ("/1/managerData/packageJsonName", json!("@example/other")),
            ("/1/managerData/packageJsonName", Value::Null),
            ("/1/managerData/pnpmLockFile", json!("web/pnpm-lock.yaml")),
            ("/1/managerData/pnpmLockFile", Value::Null),
            ("/1/managerData", Value::Null),
            ("/0/managerData/pnpmLockFile", Value::Null),
            ("/0/managerData", json!("unsupported metadata")),
        ] {
            let mut report = workspace();
            *files(&mut report).pointer_mut(path).unwrap() = value.clone();
            assert!(!admitted(&report), "{path}: {value}");
        }

        let mut absent = workspace();
        files(&mut absent).as_array_mut().unwrap().truncate(1);
        assert!(!admitted(&absent));

        let mut itself = absent;
        files(&mut itself)[0]["managerData"]["packageJsonName"] = json!("@example/settings");
        assert!(!admitted(&itself));

        let mut ambiguous = workspace();
        let mut duplicate = files(&mut ambiguous)[1].clone();
        duplicate["packageFile"] = json!("console/packages/copy/package.json");
        files(&mut ambiguous)
            .as_array_mut()
            .unwrap()
            .push(duplicate);
        assert!(!admitted(&ambiguous));
    }

    #[test]
    fn a_workspace_declaration_with_version_evidence_is_refused() {
        refuses_each(
            &workspace(),
            &[
                ("currentValue", json!("*")),
                ("currentValue", json!("workspace:")),
                ("currentValue", json!("workspace:^1.2.3")),
                ("currentValue", json!("workspace:@example/settings@*")),
                ("currentValue", json!("workspace:../settings")),
                ("currentDigest", json!("sha512-AA==")),
                ("lockedVersion", json!("1.0.0")),
                ("packageName", json!("@example/other")),
                ("warnings", json!([{"message": "lookup failed"}])),
                (
                    "updates",
                    json!([{"updateType": "patch", "newValue": "1.0.1"}]),
                ),
                ("skipReason", json!("invalid-value")),
                ("skipReason", json!("unknown-registry")),
            ],
        );
    }

    #[test]
    fn a_removed_override_needs_no_lookup() {
        assert!(admitted(&removed_override()));
    }

    #[test]
    fn an_override_that_still_selects_a_package_is_refused() {
        refuses_each(
            &removed_override(),
            &[
                ("currentValue", json!("")),
                ("currentValue", json!("--")),
                ("currentValue", json!("$child")),
                ("depType", json!("dependencies")),
                ("depType", Value::Null),
                ("currentDigest", json!("sha512-AA==")),
                ("lockedVersion", json!("1.0.0")),
                ("warnings", json!([{"message": "lookup failed"}])),
                (
                    "updates",
                    json!([{"updateType": "patch", "newValue": "1.0.1"}]),
                ),
                ("skipReason", json!("invalid-value")),
            ],
        );
    }

    #[test]
    fn another_manager_gains_no_pnpm_exception() {
        for base in [workspace(), removed_override()] {
            let mut report = base;
            let entries = files(&mut report).take();
            report["repositories"]["local"]["packageFiles"] = json!({"future-manager": entries});
            assert!(!admitted(&report));
        }
    }
}
