# Agent client behavior

Each entry describes how a managed client behaves and which settings or permissions affect it.

## Local Codex in ChatGPT on macOS

Open the repository or its linked Git worktree in a local Codex thread in the [ChatGPT desktop app](https://learn.chatgpt.com/docs/app).
Work skips local command hooks with [cloud orchestration](https://learn.chatgpt.com/docs/hooks#hooks-with-cloud-orchestration).
If macOS prompts for access to the external volume, grant ChatGPT access in [Privacy & Security > Files & Folders](https://support.apple.com/guide/mac-help/control-access-to-files-and-folders-on-mac-mchld5a35146/mac).
Unlock [1Password](https://developer.1password.com/docs/ssh/agent/) and approve the SSH signing request when prompted.

After applying the profile, open [`/hooks`](https://learn.chatgpt.com/docs/hooks#review-and-trust-hooks) in the CLI.
Review the `PostToolUse` command for `line-endings hook` and check that it names the absolute path to `~/.local/bin/dotfiles`.
Codex skips a changed hook until you trust its new definition.

A local Codex thread in ChatGPT ran `git status --short --branch` through `/bin/zsh -lc` in a repository on an external volume.
Git reported a clean working tree on `main`.
In a linked worktree, run the same command and check the branch name on the first line before editing.

The [Codex App Server](https://learn.chatgpt.com/docs/app-server) bundled with ChatGPT and the CLI found the same hooks, trust states, and user skills in both checkouts on an external volume.
Without Herdr or Ghostty, a [noninteractive zsh login](https://zsh.sourceforge.io/Doc/Release/Files.html) read `.zprofile` and found the mise shim for `shfmt` and the Git wrapper.
The bundled executable created a signed Git commit through the 1Password SSH agent.
Both clients verified the signature and listed tools from the `1password` and `node_repl` MCP servers.

With sample events, the hooks refused `cat`, flagged an unquoted shell variable, and rejected a reply with two sentences on one line.
The line ending hook converted CRLF to LF even when `PATH` lacked the runtime directory.
The hook tests used `command/exec` directly.
The checks didn't establish how ChatGPT launched or whether macOS prompted for access.

### Return to adapter registration

An earlier adapter installer adds `dotfiles line-endings hook` without removing the absolute command.
Before running that installer, open `~/.codex/hooks.json` and remove only the `PostToolUse` handler that runs `line-endings hook` with the absolute path to `~/.local/bin/dotfiles`.
Remove the group if it becomes empty and keep handlers pinned to other installations.
After setup, review the restored command in `/hooks` and check that it appears once.

## Claude Code permission evaluation in auto mode

With `defaultMode: "auto"`, the auto mode classifier runs before the `deny`, `ask`, and `allow` rules that the [permissions documentation](https://code.claude.com/docs/en/permissions.md) describes.
The classifier refuses a command it judges destructive as "Denied by auto mode classifier" before an `ask` rule can prompt for it.
To verify that an `ask` rule prompts, use a command the classifier judges harmless.
Human confirmation for destructive commands needs `defaultMode: "default"`, because in auto mode the classifier stops them, not `ask`.

## Claude desktop app on macOS

A local session in the Code tab of the Claude desktop app runs the managed setup of a terminal session.
The observations come from Claude 19.39161.4 with Claude Code 2.1.353 and 1Password 8.12.50 on macOS 27.3.

Hooks run `dotfiles` from the managed `PATH`.
The Bash guard refuses a legacy command, and the lint hook returns its findings after an edit.
`CLAUDE_CODE_SESSION_ID` in the Bash tool matches the `session_id` that the hooks receive.

Git signs commits and SSH authenticates to GitHub through the agent socket of 1Password.
macOS refuses to list the directory of the socket, although the socket accepts connections.
Test the agent with `ssh-add -l` instead of a directory listing.

The 1Password, gcloud, and yomydev MCP servers connect, and an external volume is readable and writable.
If macOS closes the 1Password connection, grant the permission in [Configure 1Password](onepassword-mcp.md#grant-an-app-access-to-1password-on-macos-27).

By default, the app shows a macOS banner in the background when Claude needs approval, asks a question, or finishes.

The mode menu of the session sets the permission mode, which can differ from `defaultMode`.
The app creates its worktrees under `.claude/worktrees` in the repository, and the managed Git ignore file excludes `.claude/`.
Archiving a session removes its worktree, including files that Git ignores.

## The Bash tool on Windows

Claude Code's Bash tool on Windows runs Git Bash, separate from the PowerShell tool.
The client refuses a PowerShell cmdlet such as `Remove-Item` or `Copy-Item` in the Bash tool as a way around the PowerShell deny rules.
Use POSIX commands and standalone executables such as `git` and `chezmoi` in the Bash tool, with paths written as `/c/...` or under `"$HOME"`.

## Tool search path for agent shells on Windows

The Bash and PowerShell tools on Windows start without the mise shims on `PATH`, because no shell profile activates mise for them.
Git hooks still find their tools.
The global hooks run `dotfiles`, which starts each hook tool with the mise shims prepended, and this repository's `lefthook.yml` runs `mise x --`.
A command that an agent runs directly needs the shims prepended to `PATH` or `mise x --` in front of it.

## Claude Code host terminal on Windows

Claude Code runs in Windows Terminal, and answers about its key handling assume Windows Terminal.
