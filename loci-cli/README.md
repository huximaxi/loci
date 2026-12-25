# loci-cli

A small terminal-native door into your local workfolder.

```
$ loci status
workfolder : /Users/you/workfolder
layout : rooms-at-root
rooms  : 4
         home                     (37 crystals: 20 ◆ · 12 ◈ · 5 ◇ · 2 retired)
         ideas                    (12 crystals: 3 ◆ · 6 ◈ · 3 ◇)
         research                 (18 crystals: 6 ◆ · 8 ◈ · 4 ◇)
         soul                     (9 crystals: 9 ◆)
total  : 76 crystals (38 ◆ · 26 ◈ · 12 ◇ · 2 retired)
files  : 142 .md files, 66 not crystals
```

A crystal is a tiered line (`◆ Name: fact`) or a file with `type: crystal`, as
[`templates/format-2.md`](../templates/format-2.md) defines it. Other `.md` files are documents:
counted as files, never as crystals.

## What it is

`loci` is the read-shaped CLI for a loci workfolder: a small Rust binary that walks
the workfolder structure (PALACE.md / CLAUDE.md / rooms / crystals) and prints what
it finds. Most commands only read. `loci new` lays down a workfolder, and the opt-in
`loci hook gate` adds a line under `~/.loci/` each time it asks. The CLI never starts an
agent. No network, no inference, no daemons. Your AI does the thinking; the CLI shows the files.

## Install

Each 2.x [release](https://github.com/huximaxi/loci/releases) carries a macOS arm64 binary with a
signed `SHA256SUMS`. [`docs/RELEASING.md`](../docs/RELEASING.md) shows how to check it.
Everywhere else, build it.

Prerequisite: a stable Rust toolchain via [rustup](https://rustup.rs) (one
command: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`).
Then, from the repository root:

```bash
cargo install --path loci-cli
```

## Layouts it accepts

Three shapes:

- **rooms-inside-`_palace`/**: the original loci layout
- **rooms-inside-`rooms/`**: the shape the templates kit and the setup guides
  build (`rooms/<room>/AGENTS.md`; a room's `CLAUDE.md` still counts)
- **rooms-at-root**: workfolders ported from older organic structures (rooms grew
  at root, never moved into `_palace/`)

Any of the three works. The root holds `PALACE.md`, the one marker. Through 2.x a `WORKFOLDER.md`,
`CLAUDE.md` or `AGENTS.md` still marks a workfolder, read the same way, and `loci check` names it
(`marker.legacy`); from 3.0 only `PALACE.md` does. Migrate by moving, not copying: a crystal line in
two marker files is read twice.

## Workfolder resolution

Each command resolves the workfolder in this order:

1. `--workfolder <path>` (explicit override; `--palace` is the same flag)
2. `$LOCI_WORKFOLDER`, then `$LOCI_PALACE` (environment variables; the first one set and non-empty is used)
3. Walk up from the current directory until a workfolder marker is found

The old spellings (`--palace`, `$LOCI_PALACE`) stay readable until 3.0 at least, with no warning. Tools
that set only `LOCI_PALACE` need no change. If both variables are set, `LOCI_WORKFOLDER` wins and
nothing is printed about the other, so unset it (or use `--workfolder`) for a per-run override.

## Commands

| Command | What it does |
|---|---|
| `loci status` | Workfolder path, layout, and crystal counts by room and tier, with the `.md` file count beside them |
| `loci crystals` | List every crystal across all rooms, with its tier |
| `loci crystals --room <name>` | Restrict to one room |
| `loci read <slug>` | Print a crystal's contents |
| `loci read <slug> --room <name>` | Disambiguate when the same slug lives in two rooms |
| `loci handover` | Print the most recent handover by mtime |
| `loci check` | Ask the workfolder whether it still agrees with itself: findings as `path:line`, and how many rules ran and crystals were read. Read-only; exit 4 when a rule found a `fail`, and a `warn` is printed with exit 0. `--scope room\|workfolder`, `--as-of <YYYY-MM-DD>`, and `--injection` to also scan for text written to an agent (the quarantine skill's shapes) |
| `loci recall <query>` | Ask the files a question, no model, no network (experimental): BM25 ranked hits as `path:line`, each with its crystal state (current, due, superseded, retired). `--root <dir>` reads any folder of notes; `--limit`, `--room`, `--as-of` narrow it; `--current` hides superseded crystals and says how many (on main, not in the 2.7.0 release) |
| `loci verify-cite <answer-file>` | Check an answer's citations against the files, no model (experimental): each `path:line "quoted text"` is looked up, and the quote must be on those lines. It proves the quote is present, not that it supports the answer. Exit 0 when every cite holds, 4 when one does not. `--root <dir>` as for `recall` |
| `loci new <path>` | Scaffold a starter workfolder at `<path>`. `--force` writes into a non-empty directory, never over an existing `CLAUDE.md` or `AGENTS.md` |
| `loci audit` | Egress receipt (experimental): what a runtime recorded as leaving the device, grouped by class, with a hash-chain check. `--wal <path>` and `--since <ISO-8601>` narrow it |
| `loci wal verify <bundle>` | Verify an exported proof bundle offline (experimental). `--expect-key <hex>` pins the signer for provenance |
| `loci hook gate` | The write gate for an agent host's opt-in hook (experimental): before a file tool writes, asks you first when the write would change the entry file, the local map, an anchor or a ◆ crystal, or raise a tier (file tools only, not the shell). Appends one metadata line per ask to `~/.loci/sessions/lifecycle.jsonl`, never the text. `--host claude-code` prints the host's JSON; silent outside a workfolder |
| `loci overview` | Every command, grouped, with one example each (alias `loci commands`) |

Add `--json` to any read command for machine-readable output.

Some 2.x commands left `loci` at 3.0: [`CONTRACT.md`](CONTRACT.md#leaving-at-30) lists them and says
where they went.

`status --json` keeps its old keys with their old meaning: `crystal_total` and each room's
`crystals` are still the number of `.md` files. The tiered counts are new keys beside them
(`tiered`, per room and in total; `files_total`; `documents`; `legacy_lines_not_counted`).
`crystals --json` keeps each room's `crystals` slug list and adds `entries`, the crystals as the
spec reads them.

## The egress receipt

**Experimental, opt-in.** loci itself sends nothing anywhere; the agent host does, when it reads
workfolder files into a model's context. A receipt records those moments, so `loci audit` can
show what went where instead of asking you to take it on trust.

Nothing in `loci` writes the receipt. A separate program does, called from a hook you add to your
agent host yourself. `loci audit` names the writers it saw and says that anything none of them saw is
not covered. An empty receipt is not evidence that nothing left the device. The receipt records what
a hook saw; it is not a guard against your own account, which can edit the files the hook keeps.

`~/.loci/wal/egress.jsonl` is an append-only write-ahead log, payload-free by construction: the
optional content hash and byte count stay in the local log and never travel in an exported
bundle. Frames are hash-chained, so an interior edit, a reorder, or a dropped frame breaks the
chain; `loci audit` reports the break by sequence number. The chain alone is not keyed
tamper-evidence (a tail edit or a wholesale re-chain is not caught without a key); for
cryptographic proof, a runtime that holds the signing key exports a signed bundle, and you check
it with `loci wal verify`. The primitive lives in the `loci-wal` crate; see its crate docs for the
exact guarantees.

## Exit codes

| Code | Meaning |
|---|---|
| `0` | Clean (for `loci check`: no `fail` finding; a `warn` is printed and still exits 0. For `loci verify-cite`: every cite is `ok`, or there were none, which it says) |
| `1` | I/O or unexpected error |
| `2` | Workfolder or crystal not found (nothing else) |
| `3` | Bad input: a usage error (unknown flag or command, missing argument), an ambiguous slug |
| `4` | Ran, found problems: the command read your files and a finding failed the run (for `loci check`, a `fail`; for `loci verify-cite`, a cite that is not `ok`); the findings are its output, not an error |

Errors go to stderr and leave stdout empty, with or without `--json`. The full contract, with each
command's flags and `--json` keys, is [`CONTRACT.md`](CONTRACT.md); tests hold it.

## What's not here

This is the safest sure-needed slice. The following live behind future
releases:

- One-shot inference (`-z "<prompt>"`)
- Non-local AI backends (Anthropic, OpenAI)
- Chat TUI (`loci chat`)
- MCP server (`loci serve`)
- Sync / reindex (`loci sync`)
- Full diagnostic feedback flow

The CLI's job at this tier is to be the door into your workfolder from the
terminal, not to host the conversation. The templates kit is one door;
this is the other.

## License

MIT. See the workspace `LICENSE`.
