# Configure 1Password

The agent configuration uses the desktop app's [1Password Environments MCP Server](https://www.1password.dev/environments/mcp-server).
The server manages Environments and secret names without returning stored secret values.

Local Mac and Linux profiles register the integration when the official server is executable through the client's search path.
The server command is `1password-mcp`.
Windows, WSL, SSH sessions, and installations without the executable receive no registration.
Codex removes its managed server registration when the executable becomes unavailable, and Claude Code disables its managed plugin.

In 1Password, enable **Settings > Developer > Integrate with MCP clients**, apply the agent settings, and restart the clients.
Approve connections in the 1Password app when prompted.
Credentials and approval state stay on the machine.

Codex and OpenCode launch the resolved executable through `stdio`.
Claude Code registers the [official 1Password plugin](https://github.com/1Password/1password-claude-plugin) and its marketplace through user settings.
The settings merge preserves other plugins and preferences.
The plugin includes the MCP configuration and a skill that describes how to manage Environments.

Profile manifests render with an empty tool path, so the integration remains absent from those portable snapshots.
The desktop integration check exercises installed and missing executables and local and SSH sessions.

## Grant an app access to 1Password on macOS 27

macOS 27 can block an app from the data of 1Password without a prompt.
The MCP client then reports `MCP error -32000: Connection closed`, even with the integration turned on.

Open **System Settings > Privacy & Security > Files & Folders**, and select the app that runs the session, such as Claude, ChatGPT for Codex, or the terminal.
Turn on the setting that starts with **Data shared by 1Password**, then quit and reopen the app.
Repeat the change for each app that runs agent sessions.
The 1Password documentation describes the [MCP client settings](https://www.1password.dev/environments/mcp-server).

macOS can ask for access to data from other apps at each start of a Claude Code session, as [issue 30 of the plugin](https://github.com/1Password/1password-claude-plugin/issues/30) reports.

## Approve SSH keys for local sessions

Commit signing uses the SSH agent of 1Password, so each commit can require an approval.
Open **Settings > Developer > SSH key approval frequency** in 1Password.
Set **Ask for approval** to **Once for each app**.
Set **Approval lasts** to **8 hours**.
One approval then covers every window and subprocess of the app for each key, and it remains valid after 1Password locks.
1Password 8.12.50 applies these values to new installations and keeps the earlier values of an existing one.
The exception is an earlier lifetime of 4 or 12 hours, which becomes 8 hours.

1Password hides an approval prompt when the requesting app or window is in the background.
To approve the request, select the 1Password icon in the menu bar, taskbar, or system tray, and select **SSH request waiting**.
The 1Password documentation describes the [approval settings](https://www.1password.dev/ssh/agent/authorization).
