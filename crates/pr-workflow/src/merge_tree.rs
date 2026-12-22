//! Reads the conflicts that `git merge-tree --write-tree --name-only -z` reports.

use anyhow::{Context, Result, ensure};

const CONFLICT_MESSAGE: &str = "CONFLICT";

/// Every path a conflict involves: each conflicted file and each path a `CONFLICT` message names.
/// Git reports some conflicts, such as a directory rename split, without a conflicted file.
pub(crate) fn conflicts(output: &str) -> Result<Vec<String>> {
    let mut fields = output.split('\0').skip(1);
    let mut paths: Vec<String> = fields
        .by_ref()
        .take_while(|field| !field.is_empty())
        .map(str::to_owned)
        .collect();
    while let Some(count) = fields.next().filter(|field| !field.is_empty()) {
        let count: usize = count
            .parse()
            .with_context(|| format!("read the merge-tree path count {count:?}"))?;
        let involved: Vec<&str> = fields.by_ref().take(count).collect();
        ensure!(involved.len() == count, "merge-tree ended inside a message");
        let kind = fields.next().context("merge-tree message lacks its type")?;
        fields.next().context("merge-tree message lacks its text")?;
        if kind.starts_with(CONFLICT_MESSAGE) {
            paths.extend(involved.into_iter().map(str::to_owned));
        }
    }
    paths.sort();
    paths.dedup();
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::conflicts;

    #[test]
    fn conflicts_include_paths_that_only_a_conflict_message_names() -> anyhow::Result<()> {
        let output = concat!(
            "5aeed77ece4db22361436a1004834e41e291f3ec\0README\0\0",
            "1\0README\0Auto-merging\0Auto-merging README\n\0",
            "1\0README\0CONFLICT (contents)\0CONFLICT (content): Merge conflict in README\n\0",
            "2\0dir\0x\0CONFLICT (directory rename split)\0Unclear where to rename dir to\n\0",
            "1\0clean.txt\0Auto-merging\0Auto-merging clean.txt\n\0",
        );
        assert_eq!(conflicts(output)?, ["README", "dir", "x"]);
        Ok(())
    }
}
