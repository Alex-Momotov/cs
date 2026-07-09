# cs (Claude Sessions)

List, rename, and delete [Claude Code](https://claude.com/claude-code) sessions tied to
the current directory — cleanly, including the file-history checkpoints and subagent
data that a plain `rm` on the transcript leaves orphaned.

Claude Code has no built-in delete command; the usual workaround is removing the
session's `.jsonl` transcript by hand, which leaves its `file-history/` checkpoints,
subagent/tool-result data, and `session-env/` state behind. `cs` removes all of it
together, and refuses to modify a session that's currently open in another terminal
unless you tell it to anyway.

Session deletion is a long-standing Claude Code feature request
([#13514](https://github.com/anthropics/claude-code/issues/13514),
[#25304](https://github.com/anthropics/claude-code/issues/25304),
[#30078](https://github.com/anthropics/claude-code/issues/30078),
[#35036](https://github.com/anthropics/claude-code/issues/35036),
[#53342](https://github.com/anthropics/claude-code/issues/53342)) — until it ships
natively, `cs` fills the gap.

### Install

macOS (arm64, x86_64) and Linux (arm64, x86_64):

```sh
curl -fsSL https://raw.githubusercontent.com/Alex-Momotov/cs/main/install.sh | sh
```

Installs to `~/.local/bin/cs` (override with `CS_INSTALL_DIR`).

### Usage

```text
cs ls                       list sessions for the current directory: id + name
cs rename <id|name> <name>  rename a session
cs rm <id|name>...          delete one or more sessions and their associated files — no prompt
cs rm --all                 delete every session for the current directory — prompts first

  -y, --yes    skip the confirmation prompt (only relevant with --all)
  --force      also act on a session that's currently open in another terminal
```

`<id|name>` accepts a full session id, an unambiguous id prefix, or its exact display
name; an ambiguous name (shared by more than one session) is rejected in favor of the id.
Deleting explicitly-named sessions never prompts — you already said which ones — and `cs rm`
resolves every argument before deleting anything, so an unrecognised id aborts the whole
command rather than leaving it half-applied. `--all` always prompts unless `-y` is passed,
since a typo in the working directory could otherwise wipe out sessions you meant to keep.

A session marked `(live)` in `cs ls` is currently open elsewhere. `cs rm` refuses to
delete it unless `--force` is passed; `cs rename` will warn but still allow it, since a
live session may overwrite the new name on its own next turn regardless.

### Safety

Every command first checks that the on-disk layout it depends on
(`~/.claude/projects`, `~/.claude/file-history`) actually exists, and refuses to proceed
if it doesn't. Claude Code's session storage format is internal and undocumented, and
can change between versions — `cs` is built against a snapshot of that format, not an
official API, so it fails closed rather than guessing when something looks unfamiliar.
