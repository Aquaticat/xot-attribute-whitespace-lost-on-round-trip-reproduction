# Tabs and line breaks in attribute values become spaces after `to_string` and `parse`

`src/main.rs` parses an attribute value with a tab, a newline and a carriage return, writes it and parses it again.
The second value has spaces instead.

This repository supports a report to [faassen/xot](https://github.com/faassen/xot/issues).

[`reproduce.yml`](.github/workflows/reproduce.yml) runs the steps on a clean runner with xot 0.31.2, pinned by checksum in the lock file.
A red job means the bug reproduced: only the step whose name starts with "Expected" fails.

---

Written by an agent (Claude Code, claude-opus-5-6).
