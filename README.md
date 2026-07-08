# cs

List, rename, and delete [Claude Code](https://claude.com/claude-code) sessions tied to
the current directory — cleanly, including the file-history checkpoints and subagent
data that a plain `rm` on the transcript leaves orphaned.

Claude Code has no built-in delete command; the usual workaround is removing the
session's `.jsonl` transcript by hand, which leaves its `file-history/` checkpoints and
subagent/tool-result data behind. `cs` removes all of it together, and refuses to modify
a session that's currently open in another terminal unless you tell it to anyway.

### Install

```sh
curl -fsSL https://raw.githubusercontent.com/Alex-Momotov/cs/main/install.sh | sh
```

Installs to `~/.local/bin/cs` (override with `CS_INSTALL_DIR`).

### Usage

```text
cs ls                    list sessions for the current directory: id + name
cs rename <id> <name>    rename a session
cs rm <id>               delete a session and its associated files
cs rm --all              delete every session for the current directory

  -y, --yes    skip the confirmation prompt
  --force      also act on a session that's currently open in another terminal
```

A session marked `(live)` in `cs ls` is currently open elsewhere. `cs rm` refuses to
delete it unless `--force` is passed; `cs rename` will warn but still allow it, since a
live session may overwrite the new name on its own next turn regardless.

### Safety

Every command first checks that the on-disk layout it depends on
(`~/.claude/projects`, `~/.claude/file-history`) actually exists, and refuses to proceed
if it doesn't. Claude Code's session storage format is internal and undocumented, and
can change between versions — `cs` is built against a snapshot of that format, not an
official API, so it fails closed rather than guessing when something looks unfamiliar.
