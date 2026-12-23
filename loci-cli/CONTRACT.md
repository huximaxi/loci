# loci CLI contract

What a script may rely on. This page and the tests beside it (`tests/contract.rs`, and the
`contract_tests` module in `src/lib.rs`) are the contract; the README teaches, this page promises.
If the two disagree, this page wins and the README is the bug. The Rust library behind the binary
(`loci::*`) is not part of the contract: that API is unstable and carries no freeze.

`palace` is the frozen `--json` key for the workfolder path; the key keeps its 1.x name, as do
`palace_reads` and `palace_writes`. Human-readable output is for people and is not part of the
freeze: its labels and wording may change in any release, and so may the free-text `note` values.

From 2.0 the commands, flags, exit codes and `--json` keys below are frozen until 3.0. A release may
**add** a command, a flag, an optional argument, a `--json` key or an exit code. It may not remove or rename one,
or change what one means. Experimental commands (`audit`, `wal verify`, `recall`, `verify-cite`) are marked, and the freeze
covers their shape only from the release that drops the mark.

## Resolving the workfolder

Commands that read a workfolder find it in this order: `--workfolder <path>` (alias `--palace`),
`$LOCI_WORKFOLDER`, `$LOCI_PALACE`, then a walk up from the current directory. The first of the two
variables that is set and non-empty is used; `$LOCI_WORKFOLDER` wins when both are set, and nothing is
printed about the other. A directory counts as a workfolder when it holds the marker, `PALACE.md`,
or a legacy marker (`WORKFOLDER.md`, `CLAUDE.md` or `AGENTS.md`; through 2.x all four are read the
same way, and `loci check` names a legacy one with `marker.legacy` when no `PALACE.md` sits beside
it) **and** at least one room (a subdirectory with its own `CLAUDE.md` or `AGENTS.md`, directly or under
`rooms/` or `_palace/`). The walk keeps climbing past a directory that fails this, and stops at the
first one that passes. A path given by the flag or by a variable that is not a workfolder is exit 2
at once (the message names the variable), with no fallback to the walk or to the other variable. None
found is exit 2. `--workfolder` and `$LOCI_WORKFOLDER` are the canonical spellings; `--palace` and
`$LOCI_PALACE` are readable until 3.0 at least and print no warning. From 3.0, `PALACE.md` is the only
marker: `CLAUDE.md` and `AGENTS.md` stay entry pointers and room files, and `WORKFOLDER.md` is not
read as a marker.

A folder below the workfolder's root that holds a file named exactly `WORKFOLDER.md` or
`PALACE.md` and is a workfolder by the rule above (so it has a room) is a nested workfolder: a
workfolder of its own (a copied kit and its fixtures, a seed, one kept for reference). A folder
with the marker and no room is not one: it stays part of this workfolder and is read as before. It is not listed as one of this workfolder's rooms, and no command that
walks this workfolder reads into it: `status`, `crystals`, `read`, `handover`, `check`
(`--injection` included), `recall` (it counts it under `skipped_dirs`), `verify-cite` (a cite into
it is `not_in_corpus`) and `hook start`. A link to a folder inside it is followed like any other
link the command follows. The workfolder's own scan root (`rooms/`, or `_palace/` in the legacy
layout, matched as the same folder on disk whatever its case) is never one, whatever it holds.
`CLAUDE.md` or `AGENTS.md` alone does not make one: they are room files too, and a room may hold
rooms. `recall --root` over a plain folder has no nested workfolders: it reads the whole folder.
Which folder is a workfolder at all is decided as above, unchanged: a nested one is still found by
a walk up from inside it, and a command pointed at it reads it as itself. The governance gate keeps
its own reading (any root marker with a room), since it judges one file at a time.

## Exit codes

| Code | Meaning |
|---|---|
| `0` | Success. `--help` and `--version` are success. |
| `1` | I/O or unexpected error (unreadable file, malformed JSON input). |
| `2` | Not found: no workfolder, no such crystal, no handover, no room. Nothing else. |
| `3` | Bad input: a usage error (unknown flag or command, missing or malformed argument), an ambiguous slug, a removed flag (`rain --fire`), refusing to overwrite, a file over its size cap, `init` run without a terminal. Also `wal verify` when the bundle parses and does not verify (see its section). |
| `4` | Ran, found problems: a command that read your files to the end and found something that fails the run (added in 2.0.0-rc.2). For `loci check`, a `fail`: a `warn` exits 0, and a file it could not read is listed without changing the code. For `loci verify-cite`, any cite that is not `ok`, `unclaimed` and `unreadable` included: a cited file it could not read fails that cite. Its findings are its output on stdout, and it writes no `loci:` line to stderr. Not an error: `1` stays "could not run". `wal verify` is not this: a bundle that does not verify stays `3`. A script that only tests for non-zero is unaffected; one that branches on the number (a `case` with a default for "could not run", or a test for `1` meaning findings) must handle `4`. |

A usage error is 3, never 2. (Before 2.0 clap's own exit 2 made a mistyped flag look like a missing
workfolder.)

## Output streams

- A command's result goes to **stdout**. With `--json` it is one JSON document and nothing else.
- Every error goes to **stderr** and leaves stdout empty, with two exceptions named below. A runtime
  error starts with `loci: <message>` (an ambiguous slug continues with one candidate path per line).
  A usage error is clap's text (`error: ...` and a usage line).
- `--help` and `--version` go to **stdout**.
- `--json` never changes an exit code and never moves an error to stdout.
- The exceptions: `wal verify` prints its verdict on stdout, `fail` included, because the verdict is
  its output (it then exits 3 and writes the `loci:` line to stderr); and `new` writes its result to
  stdout before it offers `init` on a terminal, so a failure in that wizard leaves stdout non-empty.

## Global flags

| Flag | Meaning |
|---|---|
| `--workfolder <path>` (alias `--palace`) | Workfolder path. Overrides `$LOCI_WORKFOLDER`, `$LOCI_PALACE` and the walk up. |
| `--json` | Machine-readable output, one document on stdout. Accepted by every command; `init` ignores it (interactive). |
| `--help`, `-h` | Help, exit 0. |
| `--version`, `-V` | `loci <version> (loci format <n>)`, exit 0. The first two words are `loci <version>`. |

## Commands

Each section lists the arguments, the exit codes the command can return beyond `0` and `1`, and the
top-level keys of `--json`. A key listed here is always present. Extra keys may appear in a later
release. The tests compare the key sets exactly, so adding one is a change to this page too.

### `loci status`

Layout, rooms and crystal counts by tier. Exit 2: no workfolder.
`--json` keys: `palace`, `layout`, `rooms`, `crystal_total`, `files_total`, `tiered`, `documents`,
`legacy_lines_not_counted`. `crystal_total` and each room's `crystals` are `.md` file counts (their
1.x meaning); `tiered` is the format 2 count. None of them count a nested workfolder's files
(see Resolving the workfolder): the keys and their meaning hold, and a workfolder holding a nested
one reports smaller values than 2.3 did.

### `loci crystals`

List crystals. Argument: `--room <name>`. Exit 2: no workfolder, no such room.
`--json` keys: `palace`, `rooms`, `unrooted`. Each room has `room`, `crystals` (slugs) and `entries`.

### `loci read`

Print one crystal's file. Arguments: `<slug>` (case-insensitive), `--room <name>`. Without
`--room` it looks in every room, then, when no room has the slug, in `garden/` at the root, where
`crystals` also reads.
Exit 2: no workfolder or no such crystal. Exit 3: the slug is in several rooms and no `--room`.
`--json` keys: `slug`, `path`, `content`.

### `loci handover`

Print the newest handover by modification time. A handover is an `.md` file with HANDOVER in its
name (any case) or one that sits directly in a `handovers/` directory (any case). Hidden
files and directories, `node_modules`, `target` and a directory named `templates` (any case) are not
searched.
A file with the word `template` or `templates` in its name is not a handover: the name is cut at `-`,
`_`, `.` and spaces, and a piece equal to the word, in any case, counts (`handover-template.md`,
`HANDOVER_TEMPLATE.md`, `2026-11-26-templates.md`; not `HANDOVER_contemplate.md`,
`HandoverTemplate.md` or `template2.md`). So a real handover with the word in its name, or kept under
`templates/`, is skipped too and an older one is printed. Files with the same modification time
resolve to the path that sorts last, compared directory by directory (`a/HANDOVER.md` sorts before
`a-b/HANDOVER.md`). Exit 2: no workfolder, no handover.
`--json` keys: `path`, `content`.

### `loci check`

Ask the workfolder whether it still agrees with itself. Read-only: it never edits a file and uses no
model and no network. It reads the clock only to fill in the default of `--as-of` (today, in UTC, so
near midnight it can differ from your wall clock; pass `--as-of` to pin it). A finding is a
proposal; the person decides.
Flags: `--scope room|workfolder` (default `room`: how wide a rule compares crystals; a rule that does
not compare across rooms ignores it; crystals outside any room, the root files and `garden/`, form one
group of their own), `--as-of <YYYY-MM-DD>` (the date a rule compares against), `--injection` (also run the
`injection.*` rules). It runs on a workfolder only: a plain folder of notes is exit 2.
Exit 0: no finding of severity `fail`; a `warn` is printed and does not change the exit code. Exit 4:
at least one `fail`; the findings are the output and stderr stays empty. New rules are additive, so a
rule added (or moved up) at `fail` can turn an unchanged workfolder from 0 to 4, and one moved down
to `warn` can turn a 4 into a 0: pin the version in CI, or read `findings` and act on `severity`. A
rule added at `warn` cannot turn a 0 into a 4. Exit 2: no workfolder. Exit 3: a `--as-of` that is
not a real date, a `--scope` that is not one of the two. Exit 1: a rule returned a finding without a
usable `path:line`, which is a bug in loci, not in your files.
Every run says how many rules ran, how many crystals were read and how many findings there are (and how many of those are `fail`), including `0 rules ran: nothing
was checked`, and names each file it could not read in full (unreadable, not a regular file, or a
root or room file cut at 8 MiB), so a quiet run is never mistaken for a healthy one. Unread
files do not change the exit code. Rules are registered one at a time; a rule ships only with a
workfolder that makes it fire, one that does not, and the `path:line` its planted one must point at,
held in CI.
`--json` keys: `palace`, `layout`, `scope`, `as_of`, `rules_run`, `crystals_considered`,
`legacy_lines_not_counted`, `files_unread` (root-relative paths), `rules`, `findings`. Each entry of
`rules` is `id`, `severity`, `summary`, `finding_count`, in the order the rules run; each entry of
`findings` is `rule`, `severity` (`warn` or `fail`), `message` and `locations`, a list of `path`
(relative to the workfolder, `/`-separated) and `line` (1-based). Findings are ordered by their
locations, then rule id, then message. `message` and `summary` are free text and are not frozen. JSON
strings are not sanitised: a message may carry any character, and the text output is the one that
hides control characters.
Rules: `valid_until.due` (`warn`), a live crystal whose `valid_until` is a real date on or before
`--as-of`, the day itself included (the crystals `loci recall` calls `due`; a label is never
flagged), located at the crystal's first line. `legacy.bullet` (`warn`), a glyph-less bullet in the
1.x crystal shape (`- **Name** = fact`) in a container file, read as a note, located at its line
(the bullets `status` counts as `legacy_lines_not_counted`). `supersession.same-name` (`warn`), two or more
unresolved crystals (no `retired`, not struck, no `superseded_by`) sharing a name and differing in
fact, both compared lower-cased with whitespace folded and in Unicode NFC, grouped per room under `--scope room` and
across rooms under `--scope workfolder`; one finding per group, located at each member's first line
in path and line order. No date is an input, and the message never picks a winner by date. `anchor.stale` (`warn`), an anchor (`type: anchor`)
whose newest dated line is more than 7 days older than the latest handover by the date in its file
name, or that has no dated line, or when no handover is dated; located at the anchor's line (line 1
when it has none), then, when a handover is dated, its first line (`templates/format-2.md`, Anchors and handovers). `budget.entry` (`warn`), a
root entry file (`PALACE.md`, `WORKFOLDER.md`, `CLAUDE.md`, `AGENTS.md`) or room file longer than its
budget, located at the line past it; a file linked to another one is checked once. The budget is 200
lines unless a root marker's frontmatter sets `entry_budget: N` (a whole number above 0; the first
marker in that order to set it wins). A value that is not one is itself a `budget.entry` finding,
located at its line, and the budget stays 200. `view.supersedes` (`warn`), an unretired crystal that is
not a view and is marked `superseded_by` a name whose every unretired crystal is a view
(`subtype: view`): a view never corrects a fact. The name resolves in the same room first, then the
workfolder, and the crystal itself never counts (from 2.7); a name nothing matches is not this rule's finding. Located at the superseded crystal's
line. Four more read the same pointer from every crystal that is not retired, resolved the same
way (the crystal itself never counts), each `warn` and located at that crystal's line:
`supersession.dangling`, no other crystal has the name; `supersession.ends-retired`, every crystal
it resolves to is retired; `supersession.tier-down`, every live one it resolves to is of a lower
tier (◆ above ◈ above ◇); `supersession.backwards`, every live one it resolves to carries a real
`occurred` date earlier than this crystal's real `occurred` (a missing or unreal date on either
side is silent). A loop of pointers is none of these. `staged.waiting` (`warn`), a regular `.md` file directly
in a real `.staged/` folder at the root that holds at least one glyph line: proposals written after a
compaction (see `loci hook`), one finding per file, located at its first glyph line; links are not
followed. `marker.legacy` (`warn`), in this order: a root with no regular file named exactly
`PALACE.md` whose `PALACE.md` path still opens a file (a disk that ignores case reading
`palace.md`), located at that file, fixed by a rename; a `PALACE.md` that is not a regular file,
located at it; a root with no `PALACE.md`, found by a legacy marker, located at line 1 of the first
of `WORKFOLDER.md`, `CLAUDE.md`, `AGENTS.md` it holds (rename `WORKFOLDER.md`; move the contents of
`CLAUDE.md` or `AGENTS.md` into a new `PALACE.md`, leaving `CLAUDE.md` as the one line `@PALACE.md`
or `AGENTS.md` as a short pointer). When `PALACE.md` is there, each legacy marker beside it that
still holds crystal lines or frontmatter keys is one finding, located at its first crystal (line 1
for frontmatter only): from 3.0 only `PALACE.md` is read at the root. A legacy marker that is the
same file as `PALACE.md` (a hard or symbolic link) is not named. `gated.pattern` (`warn`), a `gated:` pattern in a
root marker's frontmatter that `loci hook gate` cannot read and so leaves out, located at its line
(see `gate` under `loci hook` for what reads). With `--injection`, four more, each `warn` and
each located at the line: `injection.override`, `injection.role-shift`, `injection.fake-boundary`
and `injection.agent-address`. They read every `.md` file under the workfolder (not hidden
directories, `node_modules`, `target`, `cron` or a nested workfolder), up to 8 MiB each, and skip a phrase that stands
alone in quotes or backticks.
Frozen from 2.0: the keys listed above, at every level, and every released rule id. Additive: new
keys, new rules, new flags and new `severity` values.

### `loci tokens`

Approximate state of the agent runtime's 5-hour window, read from local transcripts. Needs no
workfolder.
`--json` keys: `state`, `signal`, `tokens`, `messages`, `files_scanned`, `window_start_utc`,
`window_reset_utc`, `minutes_remaining`, `note`.

### `loci reads`

How often the agent read the workfolder, counts only. Argument: `--days <n>` (default 7; `0` and anything above 90 are clamped to the range 1 to 90, not refused).
Exit 2: no workfolder. Exit 3: `--days` is not a non-negative integer (so `-1`, `x` and an overflowing value are usage errors).
`--json` keys: `root`, `days`, `sessions`, `sessions_with_read`, `files_scanned`, `user_turns`,
`turns_with_read`, `turns_with_touch`, `palace_reads`, `palace_writes`, `delegated_reads`,
`delegated_writes`, `shell_touches`, `read_rate_pct`, `touch_rate_pct`, `note`.

### `loci rain`

Garden watering weather. It starts nothing: the person starts the round in their own agent.
Exit 2: no workfolder. Exit 3: `--fire` (removed in 2.0).
`--json` keys: `window`, `garden`, `start_phrase`.

### `loci recall`

**Experimental.** Ask the files a question, with no model and no network: BM25 over the text of the
workfolder or any folder of notes, ranked, each hit a `path:line` with its crystal state. Argument: the
query. Flags: `--root <dir>` (any folder, read as plain notes unless it is a workfolder), `--limit <n>`
(1 to 100, default 10), `--room <name>`, `--as-of <YYYY-MM-DD>` (default today, UTC), `--current`
(leaves out every `superseded` hit, one whose successor is not found included, and says how many;
`retired` hits stay). The root is
`--root`, then `--workfolder`, then `$LOCI_WORKFOLDER` or `$LOCI_PALACE` (the first one set wins, as
everywhere else; a set variable naming no directory is exit 2 with no fallback to the walk), then a
walk up from the current directory for a workfolder. A plain folder is never found by walking.
Exit 2: no root, an unknown `--room`. Exit 3: a query with no words, a `--as-of` that is not a real
date, a `--limit` out of range. A query that matches nothing is exit 0 and says what it searched.
Never reads outside the root, follows no symlink (counted), skips hidden directories, `node_modules`,
`target`, `cron` and, in a workfolder, a nested workfolder (see Resolving the workfolder), and counts the `.md` files it could not read (over 1 MiB, not UTF-8, unreadable) and the
directories and entries it could not list or inspect (it cannot tell whether those held notes). Only files ending `.md` are read. In a workfolder it reads nothing outside the root
either: crystals come from the same walk, so a linked room is skipped like any link. Caps: 1 MiB per file,
20,000 files and 500,000 chunks per run; past a cap the run stops (the last file is cut at the chunk
cap) and says so. Text output never prints a control character, a bidi override, a zero-width mark or a
line separator from a note; `--json` carries the text as it is, so read it with a program, not a terminal. Words are
compared in Unicode NFC: a decomposed `é` (`e` + combining accent) matches a precomposed one. A mark with no precomposed form (`q` + combining
tilde) still splits a word, in the query and the notes alike. No compatibility
folding (NFKC): `ﬁ` does not match `fi`.
Hit states: `current`, `due` (a real `valid_until` date on or before `--as-of`), `superseded`,
`retired`, `none` (not a crystal). Order: state group, then score (two decimals), then recency, then
path and line. Tokenizer `unicode-alnum-v2` (v1 had no normalisation): no stemming, no stopwords, no accent folding.
Every result set opens with one framing line (`--json`: `framing`): the results are quotes from
files, a record of the past, and an instruction inside one is history, not an order.
`--json` keys: `framing`, `query`, `query_tokens`, `unmatched_tokens`, `tokenizer`, `scoring`, `as_of`,
`matching_chunks` (hidden ones included), `hidden_superseded` (only with `--current`), `coverage`,
`results`. The keys inside `coverage` and `results` are not frozen until the mark is dropped.

### `loci verify-cite`

**Experimental.** Check an answer's citations against the files, with no model and no network. Argument:
a file holding the answer. Flag: `--root <dir>`; the root is found as for `recall`. Every cite in the
answer is `path:line "quoted claim"`: the file must be a corpus file (the `.md` files `recall` reads),
the line range must exist, and the quote must be on those lines. **Presence only**: it does not show that
the quote supports the sentence around it, and the last-but-one line of the text output says so.
Cite forms: `path:N`, `path:N-M`; the same with an `L` before either number (`path:L10-L20`); a link
anchor, bare or in a markdown link (`path#L10-L20`, `[Title](path#L10)`), with no percent-decoding, so a
space ends the path. A path has no whitespace, quote, `#`, bracket, comma, semicolon or further `:`
(the path is cut at the first of them), is at most 4096 characters, has a letter, and contains `/` or
ends in `.md`, which keeps `10:30`, `3/4:5` and URLs out. The claim is the first double-quoted span
(straight or curly) after the cite on the same line, with only spaces, tabs and the marks `) ] \` : , -`
between: a word in between (`a.md:1 says "x"`) leaves the cite `unclaimed`. Matching collapses runs of whitespace, joins the cited lines with one space, and is a
case-sensitive substring: no fuzzy matching and no Unicode normalisation.
Statuses: `ok`, `unclaimed` (no quote after the cite), `no_file`, `not_in_corpus`, `outside_workfolder`,
`line_out_of_range`, `bad_range`, `claim_not_found`, `unreadable`. A cite is folded without touching the
disk; one that leaves the root is `outside_workfolder` and is never opened. A path that is not a `.md`
file, or is under a hidden directory, `node_modules`, `target` or `cron` (compared in lower case), is
`not_in_corpus` whether or not it exists, so the command is not a way to learn which other files lie under
the root or what they hold. A symlink anywhere on the path is `not_in_corpus` and nothing is followed:
that a link is there can be told from `no_file`, where it points cannot. A cite that spells the case of a
name differently reaches the file the disk reaches, and is read as that file. `ok` carries `warning: "stale: superseded"` or
`"stale: retired"` when any cited line is inside such a crystal (any overlap, so a wide range does not hide it); a stale cite is grounded.
Exit 0: every cite is `ok` (and zero cites, which prints `nothing was verified`). Exit 4: at least one is
not, an `unclaimed` cite included. Exit 2: no root. Exit 3: no answer file, it is not a regular file, it
is over 1 MiB or not UTF-8.
`--json` keys: `answer_file`, `coverage`, `cites`, `counts`, `verified`. The keys inside `coverage` and `cites`
are not frozen until the mark is dropped.

### `loci new`

Scaffold a starter workfolder. Arguments: `<path>`, `--force`. Writes files, but never over an existing
`CLAUDE.md` or `AGENTS.md`, even with `--force` (the text output names each one it kept); exit 3 when the target is
not empty, or already looks like a workfolder, and `--force` is absent. On a terminal it then offers
`init`. The starter includes `.staged/README.md`, the folder `loci hook` stages proposals in, and `garden/README.md`, plain prose
with no frontmatter, so no reader counts it as a crystal. The starter `PALACE.md` carries a `gated:` list
naming `soul/SOUL.md` and each room's entry file (`rooms/*/AGENTS.md`, `rooms/*/CLAUDE.md`); which files it names may
change in any release, and a workfolder already made is never edited. The first room is `rooms/main-hall/`. Last it writes
`.loci/kit.json`, the stamp: `stamp` (1), `kit` (this binary's version), `format` (2) and `files`, each written file's
`sha256` and `owner` (`kit` for files an update may offer to replace, `you` for the rest). A kept entry file is not
in it. Nothing reads the stamp yet; it is the base an updater compares against.
`--json` keys: `palace`, `created`.

### `loci init`

Interactive setup wizard; writes `loci/config.toml` in your config folder (`~/Library/Application Support/`
on macOS; `$XDG_CONFIG_HOME` or `~/.config/` on Linux). Ignores `--json`. Exit 3 when stdin is
not a terminal. Not for scripts.

### `loci audit`

**Experimental.** Egress receipt read from the local log. Arguments: `--wal <path>`, `--since
<time>`. An empty receipt is not evidence that nothing left the device. `--since` takes a date
(`2026-01-01`, its midnight UTC) or an RFC 3339 time; an offset is moved to UTC, and `since` in the
output is the UTC form. Anything else is exit 3.
It names the writers whose frames fall in the window: a frame's writer is its event type without
the last `.kind` word (`hook.claude-code.read` is `hook.claude-code`), with a count and the first and
last time seen. Writers are named by the frames themselves, not authenticated: the live chain is an
unkeyed sanity check, and a signed bundle checked with `wal verify` is the proof. Beside them it says
what no writer covers (other agent hosts, a host's own transcript or sync, text pasted into a chat,
any time a writer was not installed). With no frame in the window it names no writer and prints the
not-evidence note and the chain state, even when the log holds older frames. Values from the log and
its markers print with control characters escaped in text output; `--json` escapes what JSON
requires, so read it with a JSON tool, not a bare `cat`.
Exit 3: the log is over its size cap, or `--since` is not a date or time.
`--json` keys: `wal`, `since`, `frames`, `classes`, `chain_ok`, `chain_break_seq`, `degraded`,
`degraded_latest`, `disabled_at`, `unreadable_lines`, `experimental`, `note`, `writers` (each
`writer`, `events`, `first`, `last`), `not_covered` (`null` when no frame is in the window). `note` is
set when no frame is in the window.

### `loci wal record`

**Experimental.** Append one egress frame to the log `loci audit` reads. Called by an agent host's
opt-in hook, never by a model. Arguments: `--class` (`local`, `local-network`, `external-cloud`,
`channel`, `profile-write`), `--dest <host>`, `--event <type>`, and optionally `--consent <ref>` and
`--wal <path>` (default `~/.loci/wal/egress.jsonl`). The payload comes on stdin: hashed in chunks
for the local audit, then discarded; it never reaches the log, stdout or stderr. The timestamp comes
from the clock (UTC, whole seconds). A new log and its directory are created owner-only. The log
and both markers are opened without following links: a link at any of the three paths is refused,
never written through. Keep `--wal` out of any folder a model can write. If another writer holds
the log's lock for more than 5 seconds the record fails (`write-failed`) instead of waiting for the
host to kill it.
Each flag value is held to a small charset: `--event` lowercase letters, digits and `._-`; `--dest`
letters, digits and `.-:[]`; `--consent` letters, digits and `._:/#@-`. A value outside it is
refused, and the error names the rule, not the value. A path in a message has its control
characters escaped.
Any failure after the arguments parse appends `<ts> <reason>` to `egress.degraded` beside the log,
the reason a fixed word (`invalid-event`, `invalid-dest`, `invalid-consent`, `stdin-read-failed`,
`write-failed`). `LOCI_WAL_DISABLED` set to any non-empty value records nothing, appends the time to
`egress.disabled` and exits 0; `audit` reports both markers (the latest disabled stamp).
Exit 3: stdin is a terminal, or a flag value is refused. Exit 1: the frame could not be written.
A usage error (an unknown `--class`, a missing flag) and a terminal on stdin are caught before
anything is read, so they write no marker: a misconfigured hook loses every event with only the
host's hook log to show it. Run the hook's command once by hand after installing it.
`--json` keys: `wal`, `recorded`, `seq` (`null` when not recorded), `ts`.

### `loci wal verify`

**Experimental.** Verify an exported proof bundle offline. Arguments: `<bundle>`, `--expect-key <hex>`.
Exit 3: the bundle is over the size cap, or it parsed and did not verify. In the second case stdout
carries the verdict (`FAIL ...`, or the `--json` document with `result` set to `fail`) and stderr
carries `loci: proof bundle verification failed`; a script reads `result` or the exit code, never
stderr. Exit 1: unreadable or malformed bundle (nothing on stdout).
`--json` keys: `bundle`, `result` (`pass` or `fail`), `signer_pubkey`, `range`, `frames`, `detail`.

### `loci hook`

**Experimental.** Session nudges, called by an agent host's opt-in hook, never by a model.
Argument: the event, `start`, `compact`, `end`, `gate` or `read`. Optional: `--host` (`text`, the default, or
`claude-code`) and `--log <path>` (default `~/.loci/sessions/lifecycle.jsonl`). The host's hook
payload comes on stdin as JSON and is read for five fields only: `session_id`, `transcript_path`
(only its byte size is kept), and the first present of `trigger`, `reason`, `source`. Anything else,
or a payload that does not parse, is ignored. It never reads the transcript.
It appends one line per call: `ts`, `epoch`, `event`, `session`, `workfolder`, `detail`,
`transcript_bytes`. Each line is filed under the workfolder the call came from. "After" in the
rules below means later in the log, which is append-only, not a later `epoch`: an end and a
resume can share a second. `session` is held to letters, digits, `-` and `_` (64 at most) and `detail` to
lowercase letters, `_` and `-` (32 at most); a value outside its rule is stored as `null`. A new log
and its directory are created owner-only, and a link at the log path is refused, never written
through. Keep `--log` out of any folder a model can write. The log is read before each append, as untrusted text: each line's `ts` is rebuilt from its `epoch`, so a
printed time comes only from a number, and a line dated more than an hour ahead is dropped; past
16 MB only its newest 16 MB is read (the cut first line dropped), which holds every window below.
What it prints, each a nudge and never an action:
- `start`: another session (a different id) started on this workfolder in the last 12 hours with no
  `end` after it in any workfolder (a session that moved into a nested workfolder ends
  there); or other sessions ended here in the last 14 days, each having grown its transcript by
  at least 150 KB (`LOCI_HOOK_MIN_KB`) over the run judged, and no handover accounts for them.
  Growth is the end's size less the size at the run's start; a new session (`startup`, or no
  source word) starts at 0, and a resume or compaction at the size its `start` line recorded.
  Each session is judged once, by its latest `end` in any workfolder (an earlier end here, with
  a later line of it elsewhere, is left to that one), and its starts are read in every
  workfolder, so a session that worked in a room and ended at the root is measured from the room.
  Its run began at its latest `start` before that end, a `start` after a compaction aside, when
  the transcript grew by at least 150 KB since that start; otherwise at its first `start`, so a closed session reopened for a moment stays closed,
  and a resume with no size on record is judged that way too. A handover (any file
  `loci handover` would consider) accounts for one session only: taking the ends oldest first,
  each takes the oldest handover not yet taken that was written during its run (a close writes
  its handover before the session ends); then the sessions left, in the same order, take any not
  yet taken that was written after their run began (a close run afterwards). Nine sessions
  ending with two handovers written leaves seven named; which two closed, the log cannot tell
  when the runs overlap. An end with no `start` on record (the hook was installed mid-session, or
  the host sends no id) is not named. A host that sends no `transcript_path` has no size, so its
  sessions count as small and are not named either. One session is named by its end time; more
  are counted on one line, each end time said once, or past four times the
  span from the first to the last, dated at both ends when it crosses days. A time on another
  day than the start's carries its date. When a named session ended in a shutdown (at least 3
  sessions ending in one chain, each end within 2 seconds of the one before, whatever their
  reason word or size: a host ends every open session when it quits), the line adds how many
  ended together and when; with several such chains, the largest. Each is said once, then again
  after 7 days while
  no handover accounts for it; the start line that printed it carries `unclosed_spoken`, the
  named `<session>@<end epoch>` keys separated by spaces. The
  open-elsewhere line is said at every start while it holds (12 hours at most). Or the latest
  handover (the one `loci handover` would show) records no decisions: it has no heading of level 2 or deeper with
  "decision" in it (any case), or nothing in that section but blank lines, rules and the
  template's `[Decision]` placeholder. The section runs to the next heading of its level or higher;
  `None.`, and anything in a fenced block inside it, counts as recorded. Only a regular file is
  read, at most its first 1 MB; a heading in a fenced block elsewhere does not count, and setext
  headings are not read as headings. No handover on file, or an unclosed session
  that ended after that handover (said this start or not), keeps it silent: close that one first. That line is said once per handover, then
  again after 7 days while it stands; the start line that printed it carries `decisions_spoken`
  (a fingerprint of the handover's path from the root, `@` its mtime; never the path or any text,
  so rewriting the handover makes it new). Or the
  review rules of `loci check` (`valid_until.due`, `anchor.stale`, `supersession.same-name`,
  `budget.entry`, `staged.waiting`, `marker.legacy`, room scope, as of today UTC) found something. That line gives counts per rule and
  speaks on change: when the set of findings (rule and locations) differs from every set an
  earlier start here printed, or the last start that printed this same set is 7 days old. A start
  line then also carries `review` (a fingerprint of the set) and `review_spoken: true` when it
  printed it. A rule that cannot run is skipped here; `loci check` reports it. Or a synthesis pass
  is due: at least 5 (`LOCI_HOOK_SYNTHESIS_EVERY`) sessions, each with an id and a transcript of
  at least 150 KB, have an `end` here after the newest synthesis file. A synthesis file is an `.md`
  in a folder named `synthesis`, or a dated one (`2026-12-13-synthesis.md`) anywhere; hidden
  folders, `node_modules`, `target` and `templates` are not searched, and a name that says
  template is skipped. Only sessions the log saw count. That line is said once per synthesis file,
  then again after 7 days while it stands; the start line that printed it carries
  `synthesis_spoken` (the synthesis file's mtime, `0` with none).
- `compact`: the session will survive only as a summary; `auto` is named when the host says so.
  With `--host claude-code` this is plain text, not JSON: Claude Code reads a PreCompact hook's
  stdout as instructions for the summary (and drops a `systemMessage`). The instructions ask the
  summary to end with a section headed "For the workfolder": format-2 lines worth keeping, or
  `None.`. Under 2,000 characters.
- `start` after a compaction (the host's source word `compact`) also asks the agent to append that
  section, as written, to `.staged/<YYYY-MM-DD>.md` in the workfolder under `## Staged <date> from
  session <id>`, as proposals the person accepts into a room file or deletes. The hook itself
  writes nothing there. `.staged/` is hidden, so `loci recall` does not read it, and it holds no
  room file, so no reader counts its lines as crystals.
- `end`: nothing.
- `gate`: called before a file tool writes (Claude Code: PreToolUse on `Write`, `Edit`,
  `MultiEdit`). It reads `session_id`, `cwd`, `tool_name` and `tool_input` (`file_path` and the
  proposed text: `content`, or `old_string`/`new_string`/`replace_all`, or `edits`) from a payload of
  at most 16 MB. When the write lands on a gated kind it answers "ask": the entry file (a root
  marker, any case), a file named exactly `WORKFOLDER.md` or `PALACE.md` below the root (`entry`:
  it would make its folder a workfolder of its own; `palace.md` there is a note), `LOCAL_MAP.md` at
  the root, an anchor (`type: anchor` before or after), a ◆
  crystal added, promoted, changed or removed, a crystal raised from ◇ to ◈, an `author:` key added,
  changed or removed on a crystal (`author`: read with the same readers as the tiers, so a struck
  line's keys and a file crystal's frontmatter count and a fenced example does not; compared as a
  multiset of values; a ◆ change is reported as `confirmed`), or a file listed under `gated:` (below). Crystals are read
  with `loci crystals`' own readers (glyph lines in root markers and room files, file crystals in
  any `.md`, a leading BOM dropped, only regular files opened), so a fenced example is not a
  crystal. A ◇ gone and a ◈ come in one write count as a raise, so renaming does not hide one; a
  new ◈ beside untouched crystals is not gated. A `.md` with a second hard link is read as a room
  file too, so its glyph lines are judged under either name. The target is judged as written (with `.` and `..`
  resolved by name, a leading `~` read as the home folder) and with every link resolved, and the
  nearest workfolder holding it is the one that counts, so a symbolic or hard link to the entry
  file, or a nested workfolder's entry file, is asked about. It also asks when an edit's text is
  not found byte for byte in a `.md` or an anchor but would be found with line endings and
  typographic quotes folded (`unmatched`: the host may match that loosely, so what it replaces is
  unknown; text found neither way is a miss the host refuses, and is not asked about), and when a
  `.md` or an anchor is past 8 MB (`oversize`: it cannot be read whole). Each ask appends a line with `event: "gate"`, `gate` (the
  kind: `entry`, `local-map`, `anchor`, `confirmed`, `promotion`, `author`, `unmatched`, `oversize`, `gated`) and
  `gate_path` (the path inside the workfolder); never the proposed text. It only ever answers "ask", never "allow" or "deny". A tool it does not
  read, or a path outside a workfolder, gets no answer. A payload that does not parse gets no
  answer and, inside a workfolder, a line with `gate: "error"`. A payload over 16 MB is asked about
  (`oversize`) rather than let through unread when its target is in a workfolder: every
  `file_path` key in the first 16 MB is tried, then the host's `cwd`, then the folder the hook
  runs in. `gated:` in a root marker's frontmatter, a block list (`- pattern` lines) or an inline
  `[a, b]`, names more files to ask about; every root marker's list counts, and so does every
  enclosing workfolder's, each read from its own root. A pattern is a path from that root with
  `/` between folders: `*` any run of characters within one folder name, `?` one character, `**`
  as a whole segment any number of folders (none included), a trailing `/` everything under the
  folder; names compare without case, in NFC. A pattern with `!`, an absolute path, a `.` or `..`
  folder, `[`, `]`, `{`, `}`, a `\`, an empty folder name, `**` joined to other characters, `**`
  alone, more than 512 characters or past the first 256 in a workfolder is left out, and so is an
  entry the reader cannot take as a pattern: a value with a `,` outside brackets, an item without
  a space after its `-`, an indented `gated:`, a quote or a `[` never closed, text after one (each
  a `gated.pattern` finding in `loci check`). A `#` after whitespace, outside quotes, starts a
  comment. `gated: ~` or `null` is no list. Only the first 64 KiB of each marker is read; a
  frontmatter that runs past it makes every write in that workfolder an ask (and a `gated.pattern`
  finding). A pattern that would gate every file (`**`, `**/*`, `*/`) is refused. The list only adds an ask: the default kinds are judged first and cannot be
  quieted. Reading the lists has a fixed budget per call (patterns, bytes, and the work of
  matching), each list and each match paid for once however many ways the target is read; a call
  that runs past it is asked about (`gated`), never let through unread. A file
  with a second hard link is asked about when any list around it names files, since its other
  name may be a listed one; a hard link made from outside every listing workfolder is not seen.
  A `,` or a `: ` in a pattern is refused (`?` matches one in a name), so a list or a map written
  where a path goes is a finding, not a pattern that matches nothing. Limits, by
  design: shell commands are not gated (an `rm` or `mv` through Bash does not pass here); a folder
  that is not yet a workfolder (a marker but no room) is not gated; each call is judged alone, so
  a raise split over two calls (a ◇ deleted, later a ◈ added under a new name) is not seen as
  one; a `superseded_by` added to a ◇ or a ◈ in a file no list names is not asked about (the
  rule that an agent writes it only on its own unlifted ◇ in its operator's room, and proposes
  the rest, is a request in `crystals-guide.md`, which nothing in core can check); and an oversize payload whose
  path lies past its first 16 MB, from a session whose folder is outside the workfolder, gets no
  answer.
- `read`: the egress receipt's writer (Claude Code: PostToolUse on `Read`, and SessionStart). It
  reads `session_id`, `cwd`, `hook_event_name`, `tool_name` and `tool_input.file_path` from the top
  level of the payload (past 16 MB, the first of each key in the part read). On PostToolUse for
  `Read` the target is that file; on SessionStart, each `CLAUDE.md` from the working folder up to the
  filesystem root. A target counts only when it resolves, links followed, to a regular file inside a
  workfolder. For each, it appends one frame to the log `loci audit` reads (`~/.loci/wal/egress.jsonl`)
  through the writer `loci wal record` uses: event `hook.claude-code.read` or
  `hook.claude-code.start`, the class and destination from the host's model route, and the hash and
  size of the whole file's bytes, never its path or text. The class names the first stop only: a
  local proxy that forwards to a cloud model is `local`. The route: `CLAUDE_CODE_USE_BEDROCK` is
  `external-cloud` to `bedrock-runtime.amazonaws.com`, `CLAUDE_CODE_USE_VERTEX` to
  `aiplatform.googleapis.com`; otherwise `ANTHROPIC_BASE_URL`'s host (userinfo dropped; an `@` past the host's end reads no host) is `local`
  for a loopback address or `localhost`, `local-network` for a private, link-local or unique-local
  address or a `.ts.net` name, and `external-cloud` for anything else, `unknown` when no host can be
  read; unset, `api.anthropic.com`. One frame per file per session: a file read again unchanged in
  the same session is not written again, a file read after it changed (size or modified time) is.
  The files seen are kept as a hash of the path with size and modified time in `receipt-seen/<session>` beside the log, owner-only, never
  written through a link; a host that sends no session id gets no dedupe. Anyone with the user's
  authority can add to that list and so hide a later read: the receipt records what the hook saw,
  it is not a guard against the user's own account. A failed write appends `<ts> <reason>` to
  `egress.degraded` and exits 0 (1 only when even that marker cannot be written, or there is no home
  folder; never 2); `LOCI_WAL_DISABLED` writes `egress.disabled` and no frame. A payload
  with no event name it knows, a `Read` with no `file_path`, or bytes that are not JSON append
  `payload-unrecognized` to `egress.degraded` (the host changed its shape); empty stdin and events it
  skips by design (another tool, PreToolUse) do not. It
  prints nothing and writes nothing to the session log.
With `--host claude-code` a nudge is printed as `{"systemMessage": ...}` (on `compact`, plain text: see above), and on `start` also as
`hookSpecificOutput.additionalContext`, so the agent sees it too. On `gate` the answer is
`hookSpecificOutput` with `permissionDecision: "ask"` and the reason; with `--host text` it is one
line starting `ask: `. `--json` does not change the output.
Outside a workfolder it reads stdin, records nothing, prints nothing and exits 0. Any failure exits 1,
never 2 (a host may read 2 as "block") and never 3 once the arguments parse. A usage error (an
unknown event) is still 3 and is caught before stdin is read.
It never writes the workfolder and never closes, retires or composts anything.

### `loci overview`

Every command, grouped, with one example each. Alias: `loci commands`. Works with no workfolder.
`--json` keys: `tool`, `version` (the CLI version, without the format suffix), `palace`, `groups`, `doors`.

## Leaving at 3.0

These work as written on this page through every 2.x release, and are not in `loci` 3.0: `loci tokens`,
`loci reads`, `loci rain`, `loci init`, `loci wal record`, and the `start`, `compact`, `end` and `read`
events of `loci hook`. They move to `loci-host` (a working name), a separate download from loci.garden
with sums signed by the loci release key, published with 3.0. The `gate` event, `loci audit` and
`loci wal verify` stay. Each one's `--help` ends with this notice, and `loci hook start` also prints
it on stderr when it runs in a workfolder. The other commands print nothing extra, so a script
sees no change. The wording is free text.

## What the tests hold

- Every command and subcommand in the CLI has a row in the README table and a section above.
- `--workfolder` and `--palace`, `$LOCI_WORKFOLDER` and `$LOCI_PALACE`, read the same and print no
  warning; the new variable wins when both are set; a bad variable names itself; a legacy marker
  (`WORKFOLDER.md`, `CLAUDE.md`, `AGENTS.md`) reads like `PALACE.md` through 2.x, and
  `marker.legacy` names it when no `PALACE.md` sits beside it.
- Every command that takes `--json` produces one parseable document with exactly the keys above,
  run against the format 2 fixture workfolder with an empty home directory.
- The exit code of each usage error, each not-found and each bad-input case above, and that errors
  leave stdout empty and `--help` and `--version` print to stdout.
- This page's Exit codes table names every code from 0 to 4, and the code 4 row says what it means.
- `wal verify` is run on a bundle that cannot verify, and must exit 3 with `result` `fail` on stdout.
  The passing path needs a signed bundle (the `loci-wal` tests cover minting and verifying), so the
  fixture test does not run it; `init` is interactive and is not run either.
- The longevity contract, in the same file. L3: no read verb changes a file in the workfolder or
  the home, with or without `--json`; the verbs that write today are one named list, each marked as
  staying (`new`, `hook gate`) or leaving core at 3.0, and every verb is on a list. L4: core source
  names no socket type and no HTTP client crate (no network-denied run in CI). L5: only two named files name a vendor's private
  path, each at a fixed line count, and both leave at 3.0. L9: no file but the README names the
  suite, and the README at most once.
- L2 is counted by `scripts/census.py` in CI (no CHANGELOG, lockfiles or fixtures). Both counts are
  over their bars today and CI reports, not fails. The bars (kit 60 files / 7,500 lines, checker
  85 / 24,000) are enforced from 3.0, when CI adds `--enforce`.
