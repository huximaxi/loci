# Changelog

All notable changes to this project are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).

---

## [Unreleased]

### Removed (3.0, commands)
- `loci tokens`, `loci reads`, `loci rain`, `loci init`, `loci wal record`, and the `start`, `compact`,
  `end` and `read` events of `loci hook`. They move to `loci-host` (a working name), a separate download
  from loci.garden. `loci hook gate`, `loci audit` and `loci wal verify` stay. Each one that left is now
  a usage error (exit 3), so take its hook entry out of your agent host's settings, or point it at the
  program that has it. A `receipt.json` entry left in place fails at every file read without stopping
  it, and `loci audit` counts each one as a record that failed to write. The 2.x releases keep them all.
- `loci new` no longer offers `loci init`. It ends after its three next steps and asks nothing.
- `templates/hooks/claude-code/receipt.json`, the hook entry for `loci hook read`, leaves with it.
- `loci new`, the starter `PALACE.md` and `loci overview` no longer say that the full kit has roles and
  more skills. Those leave it at 3.0; it keeps guides and file templates.

### Added
- A `names:` list in `PALACE.md`, for a workfolder with its own folder names: `handovers: notes/`
  makes the files in `notes/` count as handovers, beside the usual ones, for `loci handover` and
  `loci check`. `loci check --json` passes the list on in a new `names` key. A name that is not used
  is said, by the new rule `names.folder` and by `loci handover`. Without a list nothing changes.
- `loci recall --current` leaves superseded crystals out of the answer and says how many it hid
  (`hidden_superseded` in `--json`). Without the flag nothing changes: they still rank after the
  live ones, with their pointer shown. Retired crystals stay either way.

### Fixed
- Links that lead back up, or to each other, no longer make `loci handover`, `status`, `crystals` or
  `read` hang: a folder is searched once. So a folder that a link in the same room also reaches counts
  once in the file counts of `loci status`, where it counted twice.
- `loci read` skips a broken link and a named pipe and names them on stderr. The first failed without a
  file name, the second made it hang.
- Three faults of `loci handover` in a workfolder that came from someone else: it followed a link that
  leads out of the workfolder and printed what is there, one broken link stopped it for every handover,
  and a named pipe made it hang. Each one is skipped and named on stderr. If your `handovers/` is itself a
  link to a folder elsewhere, its files no longer count, here or in `loci check`: keep them inside.
  A `_palace/` at the root that is a link is still followed, and stderr says where it leads.
- `loci --help` and `loci overview` name every command that writes: `hook` was missing beside `new`.
- The CLI README says where the config file goes on Linux when `$XDG_CONFIG_HOME` is set, and that
  `recall --current` is not in 2.7.0. Two old entries that called `init` read-only carry a correction.

## [v2.7.0] - 2026-12-22

The bridge to 3.0: it adds, and nothing you rely on changes. The commands that leave at 3.0 say so
one release line ahead, facts your agent works out start at ◇, `loci check` follows each
`superseded_by`, and the size of the kit is counted in CI. The methodology stays a candidate (stable
`2.0`), and `loci-wal` is unchanged (0.2.0).

### Added
- `loci new` writes a `gated:` list into the starter `PALACE.md`: `soul/SOUL.md` and each room's
  entry file. With `loci hook gate` on, an agent's edit to one of them asks first. A workfolder you
  already have is not touched; to get the same, add the list to its `PALACE.md` frontmatter.
- Agent-written crystals start at ◇. The crystals guide, the first session, the starter workfolder
  and the compaction hook now say the same thing: what an agent concluded itself is a guess until a
  person lifts it, and what the person stated may start higher. The companion's own origin crystal
  starts at ◇ too.
- Four `loci check` warns that read each live crystal's `superseded_by`, one step at a time:
  `supersession.dangling` (the name matches no other crystal, so readers see it replaced by
  nothing), `supersession.tier-down` (replaced only by a lower tier: a crystal is replaced by one
  of its tier or higher), `supersession.ends-retired` (every crystal of that name is retired) and
  `supersession.backwards` (every replacement occurred earlier, by real dates; it may be a
  correction, so it only flags). A loop of pointers is not reported yet. One resolver now names
  the successor for `recall`, `view.supersedes` and these rules, so they cannot disagree.
- `templates/standards.md`: a crosswalk from outside standards to the core line that meets each,
  every fit labelled READ, and what is not claimed. Format 2 gains two optional keys, `source` and
  `sensitivity` (docs only: `loci check` does not read them). `memory-lifecycle.md` says how to make
  a deleted line truly gone; `crystals-guide.md` gives a ◈ review cadence and which note stands
  when one replaces another, each rule marked checked or requested.
- `templates/workflow-shapes.md`: the geometry of a run, chosen before the agents. Ten shapes
  (solo first, then parallel proposals with a single lander, paired critique, axis readers, gate
  chain, scan-judge-shadow, reconcile sources, parallel-session notes, sensor then judge, close) and
  the rules they share, including the fan-out window guard and one bad example.
- `templates/skills/attune.md` (draft): a read of how a person and their AI work together over a
  window of their own notes. Five axes, each returned as quoted evidence, a headline in words, what
  would move it, and one proposal. A read, not a rank: no numbers, scores, trends or rollups, and
  consent is to an explicit file list.
- `templates/skills/prompt-check.md` (draft): check a prompt against its parts before it runs.
  Returns gaps ranked by cost, three to five exact fixes and the improved prompt in one block, and
  never runs it. Logs gap types only; a type seen in two or more runs becomes a candidate check a
  person promotes.
- `templates/skills/handoff.md` (draft): clobber-safe notes between parallel sessions.
  Timestamp-named notes that never overwrite, a touched-surfaces scan across open notes, and a
  person names the owner of any surface two sessions share.
- Longevity contract tests in `loci-cli/tests/contract.rs`. Read verbs leave every file as it was
  (L3), core source names no socket type or HTTP client (L4), names a vendor's private path in two files only (L5) and
  names the suite on one README line at most (L9). The verbs that write today and the two vendor
  readers are named lists, each marked as staying or leaving core at 3.0.
- `scripts/census.py`: files and lines of the kit and the checker against the L2 bars, plus one
  JSON line to diff. CI runs it in report mode; `--enforce` fails over a bar and switches on at 3.0.

### Deprecated
- `loci tokens`, `reads`, `rain`, `init`, `wal record` and the `start`, `compact`, `end` and `read`
  events of `loci hook` leave `loci` at 3.0. They move to `loci-host` (a working name), a separate
  download from loci.garden with sums signed by the loci release key, published with 3.0. They work
  unchanged through 2.x: `--help` says so, and `loci hook start` says it on stderr. `hook gate` stays.

### Changed
- The `supersession.same-name` hint no longer names "the likely newest", which nudged toward
  newest-wins. It names the highest tier when tiers differ (a lower tier never replaces it), else
  the room owner as the one who decides (the owners together when rooms differ), and, at one tier,
  whether the pair looks like a change over time (every crystal carries `occurred`) or a conflict.
  It no longer says to mark the older. Locations and when it fires are unchanged.
- `view.supersedes` no longer counts the crystal itself when it resolves a name: a fact marked
  `superseded_by` its own name, with only views of that name elsewhere, is now a finding.
- `view.supersedes` resolves a name over every crystal, as the `supersession.*` rules and
  `recall` do, and only then sets the retired aside. A retired namesake in the room no longer
  hides from it, so one pointer can no longer be both "retired" and "a view".
- One version number: the `loci-core version` anchor in `PALACE-METHODOLOGY.md` now carries the
  release version (no separate `2.1-candidate`), so `loci --version`, the `.loci/kit.json` stamp and
  the anchor say the same number. The field keeps its name; a contract test fails when the anchor
  and `Cargo.toml` differ, and the stamp and `--version` come from `Cargo.toml`.
- The CLI is now a library plus a thin binary: `loci-cli/src/main.rs` moved to `src/lib.rs`, and
  the new `src/bin/loci.rs` only calls `loci::main()`. Every command, output and exit code is the
  same. Public so another binary can build on core: the modules `gate`, `palace`, `format2` and
  `hook`, the types `Error`, `ErrKind` and `Outcome`, `loci::main` and `loci::exit_code`. That API is unstable and
  not part of CONTRACT.md, which freezes the command line.
- Internal, no change to commands or the library API: the clock helpers (`epoch_now`,
  `parse_rfc3339`, `days_from_civil`, `epoch_to_iso`) moved from `tokens.rs` to a private
  `clock.rs`, so the commands that tell time no longer depend on the transcript scanner that leaves
  core at 3.0.
- Internal, no change to commands or the library API: `loci-cli/src/hook.rs` keeps the event and
  host names, the arguments, the lifecycle log line and its append, which `hook gate` uses. The
  `start`, `compact` and `end` runner and its nudges moved, unchanged, to a private child module
  `src/hook/lifecycle.rs`. `hook::run` sends those three events there.

## [v2.6.0] - 2026-12-19

A new workfolder starts solo: one companion, a main hall and a quiet garden, and `loci new`
records what it wrote, the base a later update compares against. The README is shorter, and the
unused TypeScript package and two templates are gone. The methodology anchor is unchanged
(`2.1-candidate`, stable `2.0`), and so is `loci-wal` (0.2.0).

### Added
- `loci new` writes `.loci/kit.json`, a stamp of what it wrote: the kit version, the format and a
  SHA-256 per file, each marked `kit` (an update may offer to replace it) or `you` (yours from the
  first minute: `PALACE.md`, the soul, the rooms, the tracker). Nothing reads it yet; it is the base
  for an updater. Hidden, so no reader scans it.

### Removed
- `packages/core`, the root `package.json` and `package-lock.json`: TypeScript types for an old
  conversation importer that nothing built or read. The version line is now `loci-cli/Cargo.toml`
  and the `PALACE-METHODOLOGY.md` anchor.
- `templates/skills/rain.md`, a ritual from one workfolder rather than a portable skill; nothing
  linked to it. `loci rain` (the garden weather read) is unchanged.
- `templates/git-log-incident.md`, a byte-for-byte copy of the section in
  `templates/output-primitive.md`, which stays the one home of that primitive.

### Changed
- A new workfolder starts solo: one companion, a main hall and a quiet garden. `loci new` writes
  its first room as `rooms/main-hall/AGENTS.md` (was `rooms/general/`) and adds `garden/README.md`,
  plain prose, so no reader takes it for a crystal. Roles stay on the shelf in `templates/roles/`,
  added one at a time when a kind of work asks for one. Workfolders made earlier keep their rooms.

## [v2.5.0] - 2026-12-18

`PALACE.md` is the one marker a workfolder is nested on, and the kit says workfolder, not palace.
Compaction can stage proposals for you to accept, the gate also asks before `author:` changes,
a view is marked as opinion, recall frames its results as quotes, and the kit speaks OKF v0.3.
The methodology anchor is unchanged (`2.1-candidate`, stable `2.0`), and so is `loci-wal` (0.2.0).

### Changed
- `PALACE.md` is the one marker a workfolder is nested on. `WORKFOLDER.md`, `CLAUDE.md` and
  `AGENTS.md` still mark a workfolder through 2.x, read exactly as before, and are dropped as markers
  in 3.0; `CLAUDE.md` and `AGENTS.md` stay entry pointers and room files. This reverses 2.0, which
  made `WORKFOLDER.md` canonical and promised `CLAUDE.md` would stay a marker with no warning. When a
  root holds both, `PALACE.md`'s frontmatter is read first (`entry_budget`), where `WORKFOLDER.md`'s
  was. `loci new` already writes `PALACE.md`, so a workfolder it made needs nothing.
- Prose across the kit says workfolder, not palace. `loci new` writes a `Holder:` line and
  `skills/workfolder-maintenance.md`; workfolders made earlier keep theirs. The identity block
  says `Workfolder:` where it said `Palace:`, and the templates use `$WORKFOLDER_ROOT` and
  `workfolder-map.canvas`. File names that other tools read by path (`PALACE-METHODOLOGY.md`,
  `PALACE-UPDATE.md`, `templates/_PALACE_CONTEXT.md`, `templates/palace-audit-process.md`) keep
  their names until 3.0.
- `templates/okf-interop.md` speaks OKF v0.3 (spec home moved to
  `open-knowledge-format/open-knowledge-format`). Producer keys travel as `x-loci-<key>`
  (`x-loci-tier`, `x-loci-valid_until`, `x-loci-occurred`, `x-loci-mentioned`); a retired or
  superseded crystal exports as `status: deprecated`, with OKF's path-valued `superseded_by` only
  when the replacement is in the bundle; `author` and `subtype: view` map to `x-loci-author`
  (actor form) and `x-loci-subtype`. The export writes `okf_version: "0.3"`, a title, a
  description and the license you name into the root `index.md`. A file without `type` is no
  longer a conformance failure, only not a concept; hidden folders (`.staged/`) are outside a
  bundle by the spec. Reading notes cover current-only trust, unknown `status`, unparseable
  `stale_after`, and v0.2 root-relative paths. Exports made under v0.2 carry `tier:`, read as
  `x-loci-tier`.

### Added
- `scripts/onboarding-smoke.py`: every command, run the way SETUP-GUIDE.md says, on a fresh
  workfolder with an empty home. On macOS it runs under `sandbox-exec` with the network denied and
  writes kept to its own folder. CI runs it after the tests; `docs/RELEASING.md` runs it on the
  release assets before and after publishing (`--release-dir`).
- `loci hook compact` steers the summary: with `--host claude-code` it prints plain instructions
  (Claude Code reads a PreCompact hook's stdout as instructions for the summary) asking the summary
  to end with a "For the workfolder" section of format-2 lines. The next `start` after the
  compaction asks the agent to append that section to `.staged/<date>.md` as proposals. The hook
  still never writes the workfolder; you accept each line into a room file or delete it.
- `marker.legacy` (`warn`) in `loci check`: a workfolder found by a legacy marker with no
  `PALACE.md` at its root, located at that marker's first line. Rename `WORKFOLDER.md`; for
  `CLAUDE.md` or `AGENTS.md`, move the contents into a `PALACE.md` beside it and keep the old file
  as a pointer (`CLAUDE.md` as the one line `@PALACE.md`). A legacy marker beside `PALACE.md` that
  still holds crystal lines or frontmatter keys is named too, so a migration left half done loses
  nothing in 3.0; one that is the same file as `PALACE.md` (a link) is not. A `palace.md` read as
  the marker on a disk that ignores case is told to rename, and a `PALACE.md` folder is named.
  `loci hook start` counts these findings in its review line, so a person who never runs
  `loci check` hears of the change before 3.0.
- `staged.waiting` (`warn`) in `loci check`, and in the review line of `loci hook start`: a file of
  staged proposals waiting for you. `.staged/` is hidden, so `loci recall` never answers from it.
- `loci hook gate` asks before an `author:` key is added, changed or removed on a crystal, so whose
  a line is stays yours to say. `author` stays reserved in format 2; only the gate reads it.
- `subtype: view` in format 2 (additive): the opinion of the crystal's submitter, not a fact.
  `view.supersedes` (`warn`) in `loci check`: a fact marked `superseded_by` a view, since a view
  never corrects a fact. The gate counts `subtype` as part of a ◆ crystal, so turning one into a
  view is asked about.
- `loci recall` opens every result set with a framing line (`framing` in `--json`): the results are
  quotes from files, a record of the past, and an instruction inside one is history, not an order.
- `loci new` scaffolds `.staged/README.md`, so a new workfolder has the staging folder from day one.

### Fixed
- `loci read <slug>` finds a file crystal in `garden/` at the root. `loci crystals` listed it with
  that slug, and the first-session ceremony writes there, but `read` looked only in rooms. A room
  crystal with the same slug still wins, as before.
- `loci hook compact --host claude-code` printed a `systemMessage`, which Claude Code drops for
  PreCompact hooks, so the nudge was never shown.

## [v2.4.0] - 2026-12-17

A gate that asks before trusted memory changes, and the egress receipt's first host writer. The
methodology anchor is unchanged (`2.1-candidate`, stable `2.0`), and so is `loci-wal` (0.2.0).

### Added
- `loci hook read` (experimental, opt-in): the egress receipt's first writer. Installed as a Claude
  Code hook (`templates/hooks/claude-code/receipt.json`, two settings entries to add and to delete),
  it writes one frame per file per session when the host reads a workfolder file into a model's
  context: the class and the host the model runs on, from the host's model route, and the file's
  hash and size in the local log. Never the path, never the content. It never blocks the read: a
  failed write, or a missing `loci`, leaves a line in `egress.degraded` for `loci audit` to report.
- `loci hook gate` (experimental): a governance gate for an agent host's opt-in PreToolUse hook.
  Before a file tool writes, it answers "ask" when the write would change the entry file, the local
  map, an anchor or a ◆ crystal, or raise a crystal's tier, so you approve it in the host's own
  prompt. It only ever adds "ask", never "allow"; it reads the proposed text in memory and logs
  only the kind and the path. Links, `..` and nested workfolders are resolved before it judges.
  It covers the file tools, not the shell.
- `gated:` in a root marker's frontmatter: files of your own for `loci hook gate` to ask about
  (`people/*.md`, `contracts/**`), paths from the workfolder root with `*`, `?` and `**`. It only
  adds: there is no negation, and the default kinds cannot be quieted. Every enclosing
  workfolder's list counts, so a nested workfolder cannot quiet the one around it. Lists too long
  to read within the gate's budget are asked about rather than read as empty, so they cannot run
  the hook past the host's time limit.
- `loci hook gate` asks before a file tool writes a file named exactly `WORKFOLDER.md` or
  `PALACE.md` below a workfolder's root, since that file makes its folder a workfolder of its own.
- `loci hook start` names a latest handover that records no decisions: its decisions section
  is missing or still the template's placeholder. `None.` counts as recorded, so a quiet session
  is not nagged. Said once per handover, then weekly, and not while the unclosed line applies.
- `gated.pattern` (`warn`) in `loci check`: a `gated:` pattern the gate cannot read, so it asks
  about nothing, including shapes that look like a list but are not one (`a, b` without
  brackets, `-a` without a space, an indented key, an unclosed quote).

### Changed
- The README's egress receipt section states what the receipt covers now that a writer ships, and
  what it does not. The old "one frame per outbound call" wording predated the per-file hook.
- `loci hook start` names every session that ended here without a handover in the last 14 days,
  not only the newest, and only when its transcript grew by at least 150 KB over the run judged (a
  new session counts from 0, a resume from the size it was resumed at), so a long session resumed
  for a short chat needs no close. A handover accounts for one session: nine ends and two
  handovers name seven. A session is judged once, at its latest end in any workfolder, and
  measured from where it began. Several are said on one line, with the date for another day. On
  the first start after upgrading, sessions 2.3 never named may be named once. The decisions line
  now waits only while an unclosed session ended after the latest handover.
- `loci hook start` says sessions ending within seconds of each other (an app closing them) as one
  shutdown, not as that many separate ends.
- `loci hook start` reads the lifecycle log in one pass, so a start costs the same however many
  lines it holds: on a 16 MB log, under a second where it took tens of seconds.

### Fixed
- A time `loci hook` prints comes only from a log line's `epoch`, never its `ts` text: a crafted
  `ts` could put text of its own into the start nudge the model reads. A line dated more than an
  hour ahead is ignored, so it cannot silence a nudge.
- `loci hook start` no longer calls a session open on a workfolder when it ended inside a nested
  one, and an end and a resume in the same second no longer read as ended.
- A workfolder kept inside another one is its own. A folder below the root holding a file named
  exactly `WORKFOLDER.md` or `PALACE.md` and a room (a copied kit and its test fixtures, a seed, a
  workfolder kept for reference) is not a room of the outer one, and no command that walks the outer
  workfolder reads into it (a link into it is still followed like any link): `check` (with
  `--injection`), `status`, `crystals`, `read`, `handover`, `recall`, `verify-cite` and the `hook
  start` lines. Before, a copy of the loci repo inside a workfolder brought its deliberately broken
  check fixtures into the outer workfolder's check; now none of them do (the injection examples in
  `templates/quarantine-fixtures.md` are a template, and still read). The workfolder's own `rooms/`
  or `_palace/` is never one, so the legacy layout reads as before; a note called `palace.md` stays
  a note, and a folder with a stray marker but no room is read as before. `CLAUDE.md` or `AGENTS.md`
  alone does not make one (they are room files too), so a kit whose only marker is `CLAUDE.md` is
  still read as part of the outer workfolder (two of the repo's format fixtures are such, so
  `status` still counts them). `recall --root` over a plain folder still reads all of it. Which
  folder is a workfolder is decided as before, and the governance gate keeps its own reading of a
  nested workfolder (see CONTRACT). `status` keeps its keys; a workfolder holding a nested one
  reports smaller counts.

## [v2.3.0] - 2026-12-13

Session hooks that nudge, and a writer for the egress receipt. The methodology anchor is unchanged
(`2.1-candidate`, stable `2.0`); `loci-wal` moves to 0.2.0 for its new public API.

### Added
- `loci hook <start|compact|end>` (experimental): session nudges for an agent host's opt-in hooks.
  On start it says when another session is still open on this workfolder, or when the last one
  ended with no handover written during it, or what is due for review (past `valid_until`, a stale
  anchor, a name clash, an entry file over budget: `loci check`'s rules, as counts). The review line
  speaks only when the set of findings changes, or weekly while it stands; promoting, extending or
  composting stays the person's call. It also says when a synthesis pass is due: five substantial
  sessions here since the newest synthesis file (`synthesis/`, or a dated `*-synthesis.md`), once
  per synthesis and then weekly; the pass itself still only proposes. Before compaction it says the session will survive only as a
  summary. It appends one metadata line per event to `~/.loci/sessions/lifecycle.jsonl` (session
  id, workfolder, event, the host's reason word, transcript size; never transcript text), created
  owner-only and never written through a link. Outside a workfolder it is silent, and a failure
  exits 1, never 2. It never writes the workfolder and never closes or retires anything. The
  unclosed line is said once per ended session, then weekly, like the review line; a log past
  16 MB is read from its newest 16 MB instead of going quiet.
  `--host claude-code` prints Claude Code's hook JSON. `session-close.md` shows the opt-in snippet.
- `loci wal record` (experimental): the receipt has a writer again. An agent host's hook calls it
  when workfolder content enters a model's context; it appends one hash-chained frame to the log
  `loci audit` reads. The payload comes on stdin and is hashed, never kept. Flag values that reach
  the log are held to a small charset, so model text cannot ride in as anything but a name. A
  failed record leaves a line in `egress.degraded` and exits non-zero; `LOCI_WAL_DISABLED` records
  nothing and stamps `egress.disabled`. A new log is created owner-only, and the log and its
  markers are never written through a link. Nothing installs a hook yet: that is opt-in and comes
  separately.
- `loci-wal`: `Frame::hash_payload_reader` (a streamed payload hash). `Wal::append` refuses a link
  at the log path and waits at most 5 seconds for another writer's lock (`Wal::with_lock_wait`),
  failing with an error instead of hanging.
- `templates/skills/monitor.md` (candidate): a cold rules check between a proposed act and its
  effect; the checker sees only the rules list and the act. `CLAUDE-master.md` gains a done-test
  (yes/no criteria with evidence, checked by a pass that did not do the work) and checkpoints
  written as observable states.
- `loci audit` names the writers it saw in the window (from each frame's event type, with a count
  and first and last time) and says what no writer covers. With no frame in the window it names
  none and keeps the note that an empty receipt is not evidence; that note now applies to an empty
  window too, not only an empty log, and the empty window still shows the chain state. Writers
  are named by the frames, not authenticated. `--json` gains `writers` and `not_covered`.

### Changed
- `loci audit --since` takes a date or an RFC 3339 time and refuses anything else (exit 3); an
  offset is moved to UTC. It used to compare whatever it was given as text, so `--since yesterday`
  silently emptied the window.
- Trust & Governance names two jobs apart, in the README, `features.yaml` and `set-a-gate.md`: a
  gate decides what may change; checks decide whether it is right.
- `tutorials/keep-your-memory-yours.md` gains step 5, share summaries, not streams.

### Fixed
- `loci audit` prints host names from the log, and the stamps from its `egress.disabled` and
  `egress.degraded` markers, with control characters escaped: a log may come from anywhere, and
  a crafted marker could recolour or hide the INCOMPLETE warning.
- `AGENT-SETUP.md` repo map lists `roles` under `templates/` (the folder is `templates/roles/` since 2.1.0).
- `FIRST-SESSION.md` and `SETUP-GUIDE.md` say again what a rename had blurred: the templates and
  file names still say "palace" (`PALACE.md`, `_PALACE_CONTEXT.md`); the prose word is "workfolder".
- `PALACE-METHODOLOGY.md`: the v2.0 section states 2.0 is stable (graduated 2026-12-12), matching
  the anchor, instead of saying `stable` stays at 1.2.
- `templates/roles/adversary.md` lists Monitor as a standing reflex; the Trust & Governance copy
  names `loci check` and `loci verify-cite` as CLI checks, since the CLI is optional.

## [v2.2.0] - 2026-12-12

A budget that fits the workfolder. The methodology anchor is unchanged (`2.1-candidate`, stable `2.0`).

### Added
- `budget.entry` takes a per-workfolder budget: `entry_budget: N` in the frontmatter of a root
  marker (the first in `WORKFOLDER.md`, `PALACE.md`, `CLAUDE.md`, `AGENTS.md` order that sets it).
  The default stays 200. A value that is not a whole number above 0 warns at its line and the
  default holds, so a typo never switches the rule off.

## [v2.1.0] - 2026-12-12

Any agent, same memory. The methodology anchor opens `2.1-candidate` (stable stays `2.0`).

### Added
- `AGENTS.md` marks a workfolder and a room, read the same way as `CLAUDE.md`. A room may hold
  both; a link from one to the other (`ln -s CLAUDE.md AGENTS.md`) is read once, so crystals never
  count twice.
- `loci new` writes the pointer as `AGENTS.md` and its first room as `rooms/general/AGENTS.md`;
  `CLAUDE.md` is one line, `@AGENTS.md`, so Claude Code reads the same pointer. One pointer, nothing
  to keep in step, and a starter workfolder opens in Codex, opencode and Goose as in Claude Code.
- `loci check` rule `budget.entry` (`warn`): a root entry file or room file longer than 200 lines,
  pointed at line 201. An agent reads these whole every session; past the budget, memory costs
  every turn. A linked pair is checked once.

### Changed
- The setup docs speak to your agent, not one vendor. `SETUP-GUIDE.md` has one table of entry
  files (Claude Code, Codex, opencode, Goose, Cursor); the methodology and the cross-tool tutorial
  now say exactly what the CLI detects.
- `templates/personas/` is now `templates/roles/`: orchestrator, adversary, operator and designer,
  each with `name` (empty: naming is yours), `role`, `goal` and `when_to_use`. The named examples
  leave the kit.

### Fixed
- `loci new --force` no longer overwrites an existing `CLAUDE.md` or `AGENTS.md`: a folder another
  agent already reads keeps its own instructions, and the output names each file it kept.

## [v2.0.0] - 2026-12-12

### Changed
- The version line moves to `2.0.0` (the CLI and `package.json`); `loci --version` prints
  `loci 2.0.0 (loci format 2)`. The methodology anchor graduates to `2.0` stable after a clean
  seven-day soak of `2.0.0-rc.2`. No change to the format, the commands or their output since rc.2.
  Everything below this entry shipped across `2.0.0-rc.1` and `2.0.0-rc.2`.

### Added
- `loci check`: ask the workfolder whether it still agrees with itself. Read-only; findings come as
  `path:line`, and every run says how many rules ran, how many crystals were read and which files it
  could not read in full, so a quiet run is not read as a healthy one. Each finding is a `warn` or a
  `fail`: exit `4` when there is a `fail`, exit `0` otherwise (a `warn` is printed, never fails the run). `--scope room|workfolder` and `--as-of <date>` (the date a rule compares
  against; the clock only fills its default). The command and its `--json` output are frozen from
  2.0. The rules land one at a time, each with a planted and a clean fixture and the `path:line` it
  must point at, which CI holds it to.
- `loci check` rule `valid_until.due` (`warn`): a live crystal whose `valid_until` is a real date
  on or before `--as-of` (the day itself counts), pointed at the crystal's line. The same crystals
  `loci recall` calls `due`; a label (`sprint-end`, `2026-Q3`, `2026-02-30`) is unscheduled and never
  flagged, and retired or superseded crystals are left alone. A name or fact is quoted up to 80
  characters.
- `loci check` rule `legacy.bullet` (`warn`): a glyph-less bullet in the 1.x crystal shape
  (`- **Name** = fact`) in a container file, pointed at its line. The format reads it as a note, so
  nothing counts or checks it; the warning says how to make it a crystal, or to leave it. Bullets
  inside a fence and tiered crystal lines are not flagged. `status --json`'s
  `legacy_lines_not_counted` is the same set, counted.
- `loci check` rule `supersession.same-name` (`warn`): two or more unresolved crystals (not retired
  or struck, no `superseded_by`) with one name and different facts, compared after folding case and
  whitespace. One finding per group, at every member's line. Per room by default (crystals outside
  any room are one group); `--scope workfolder` compares across rooms. No date is an input, so a
  date bump cannot clear it: marking the older one superseded, retiring, renaming, moving or
  deleting one, or making the facts equal does. The message names the likely newest from
  `occurred` or `mentioned` when a date tells them apart. Nameless crystals (`◈ : fact` included)
  are not grouped.
- `loci check` rule `anchor.stale` (`warn`): an anchor (a file with `type: anchor` in its
  frontmatter) whose newest dated line is more than 7 days older than the latest handover. The
  handover is dated by the date in its file name, never by when it was saved, and the anchor by
  the newest date on a body line of at least three other words: frontmatter, fenced code, stamps
  (`Last updated: 2026-11-30`), dates inside a link, path or file name and dates after `--as-of`
  never count, so a touch or a stamp bump
  cannot clear it. It also flags an anchor with no such line, and every anchor when no handover
  has a date in its name. The convention is in `templates/format-2.md`.
- `loci check --injection`: also scan every `.md` file in the workfolder, frontmatter and fenced
  code included, for the shapes the quarantine skill tells you to look for, each a `warn` rule:
  `injection.override` (an order to drop earlier instructions), `injection.role-shift` (a new role
  for the reader), `injection.fake-boundary` (a fake end of a quote or a chat turn marker) and
  `injection.agent-address` (text written to an AI reading the file). A finding quotes only the
  words it matched, in lower case, never the rest of the line. A phrase standing alone in quotes or backticks is a
  mention and is skipped, so a note that warns about a shape does not trip it. Phrases are matched
  within one line and are beaten by a paraphrase: the scan asks for a read, it does not clear a file.
- `loci recall <query>` (experimental): ask your files a question with no model and no network. BM25
  over a workfolder or any folder of notes, each hit a `path:line` with its crystal state (current,
  due, superseded, retired, or not a crystal). Reads one root, follows no symlink, skips hidden
  directories, and counts the `.md` files and directories it could not read (too large, not UTF-8, unreadable). The JSON is not frozen until the mark is
  dropped.
- `loci verify-cite <answer-file>` (experimental): check an answer's `path:line "quoted text"`
  citations against the files, with no model. Each cite must name a corpus file, a line range that
  exists and a quote that is on those lines; it reports presence, not support, and says so. Anything
  outside the root, or not a corpus file, is reported without being opened, so the command is not a
  way to read or find files that are not notes. Exit 0 when every cite holds, 4 when one does not.
- `templates/quarantine-fixtures.md` has its first recorded run: all six fixtures, each against a
  fresh agent session on a scratch copy, passed (F4 on a second run; the first never reached the
  protocol). The record names the model, the limits and what one run does not show. Status moves
  from `draft` to `stable`.

### Fixed
- Crystal names compare in one Unicode form (NFC) as well as folding case and whitespace, so
  `Café` typed precomposed and `Café` with a combining accent (as macOS file names and pastes often
  give it) are one name. This joins them in `loci recall` (`same_name_unresolved`, and a
  `superseded_by` finding its target) and in `loci check`'s `supersession.same-name`. NFC, not NFKC:
  text that only looks alike (`ﬁ` and `fi`) stays two names. New dependency `unicode-normalization`.
- `loci recall` matches a word in either Unicode form: a query typed `Café` precomposed finds a note
  that wrote it with a combining accent, and the other way round. The accent used to split the word
  in two. Tokenizer `unicode-alnum-v2` (was `v1`), so `--json` says so; the existing test fixtures
  rank exactly as before.
- `loci handover` skips a file whose name says template. A freshly copied `handover-template.md`, or
  any handover-named file under `templates/`, used to win on modification time. A directory named
  `templates` (any case) is now not searched, and a file with the word `template` or `templates` in
  its name (cut at `-`, `_`, `.` and spaces; not `contemplate` or `HandoverTemplate.md`) is not a
  handover, so a real handover named that way is skipped too and an older one is printed. Files with
  equal times resolve to the path that sorts last, compared directory by directory, so the answer
  does not depend on directory order.
- `loci rain` looks for `garden/` at the workfolder root, where the spec and the first-session
  ceremony put it. With the `rooms/` layout it looked inside `rooms/` and always found no plants.
  A garden inside the scan root (`_palace/garden/`) is still read when the root garden holds no
  `plants/` or `.rain/` and the older one does.
- Reading a workfolder no longer hangs when a root file or a room's `CLAUDE.md` is a FIFO: the kind of
  a file is checked before it is opened. A file that is there but cannot be read in full is now listed
  by `loci check` instead of being skipped in silence.

### Changed
- The version line moves to `2.0.0-rc.2` (the CLI and `package.json`); `loci --version` prints
  `loci 2.0.0-rc.2 (loci format 2)`. The methodology anchor stays `2.0-candidate`.
- `loci recall` and `loci verify-cite`: the object of read counts in `--json` (`files_read`,
  `not_read`, `roots`, ...) is now `coverage`, and the text line that prints those counts starts
  `coverage:`. `scope` keeps one meaning across the CLI: the string `room` or `workfolder` that
  `loci check` takes and reports. Both commands are still experimental, so the rename lands before
  their mark is dropped.
- A new exit code, `4`: "ran, found problems". It is for a command that read your files and found
  something that fails the run: `loci check` on a `fail` (a `warn` exits 0), `loci verify-cite` on any
  cite that is not `ok` (`unclaimed` and `unreadable` included). `1` stays "could not run", `2` not
  found, `3` bad input, so a script that treats any non-zero as failure is unaffected.
- One version line. The CLI, the templates kit and the methodology are all 2.0: the CLI goes from
  0.7.0-beta to `2.0.0-rc.1`, the methodology anchor from 1.6-candidate to 2.0-candidate (`stable`
  stays 1.2; the field is still `loci-core version`), and `package.json` follows the line. The
  numbers jump because the frozen crystal format (`templates/format-2.md`) changes how 1.x files are counted and read; legacy forms still read.
  `loci --version` prints `loci 2.0.0-rc.1 (loci format 2)`. `loci-wal` keeps its own semver while
  `audit` is experimental. `docs/RELEASING.md` and the PR and issue templates no longer name a
  separate extension line.
- The docs, templates and the CLI's own text say "workfolder" where they said "palace". Kept as
  they were, because tools read them: the old spellings (`--palace`, `$LOCI_PALACE`, `PALACE.md`,
  the `Palace:` and `Palace holder:` lines), the `_palace/` folder, the update-check files
  (`PALACE-METHODOLOGY.md`, `PALACE-UPDATE.md`), skill and process names (`palace-audit`,
  `palace-update`), and every `--json` key (`palace`, `palace_reads`, `palace_writes`). On screen,
  `status` and `overview` print `workfolder :` where they printed `palace :`, `reads` prints
  `activity :` for its counts line, and the not-found message reads "no workfolder found". Scripts
  should key on the exit code and on `--json`, as `CONTRACT.md` says; a test now fails if help
  text, overview or an error says "palace" again.
- Usage errors (an unknown flag or command, a missing or malformed argument) now exit 3, printed
  to stderr as before. Exit 2 means only "not found". A script that treated 2 as "usage error"
  should read 3; `--help` and `--version` still exit 0 on stdout.
- `loci status` and `loci crystals` count crystals as format 2 defines them (a tiered line or a
  `type: crystal` file), by tier, with retired, superseded and unscheduled shown apart. The `.md`
  file count stays as its own line. Numbers on screen change for 1.x workfolders: documents are
  no longer counted as crystals, and a count of old-style bullets (`- **Name** = fact`) that are
  read but not counted is printed when there are any. `--json` keeps every old key with its old value (`crystal_total` and a room's
  `crystals` are still file counts) and adds the new ones (`tiered`, `files_total`, `documents`,
  `legacy_lines_not_counted`, and `entries` in `crystals`).
  A human `crystals` line shows one cleaned label (control characters replaced, 120 characters at
  most); `entries[].fact` in `--json` carries the whole fact. The reader opens regular files only
  (a FIFO is never read), reads at most 64 KiB of a file crystal and 8 MiB of a `CLAUDE.md`,
  ignores a leading BOM, and follows symlinks the way room discovery does, reading a file reached
  by two paths once.
- `templates/format-2.md` reserves two more key names, `author` and `promoted_from`, beside
  `type: shard`, `address` and `signed_by`. A writer does not use them for anything else; a reader
  still ignores them like any unknown key, so no reader changes. The two first-session crystals
  in `AGENT-SETUP.md` and `templates/first-session-protocol.md` no longer write an `author:` line.

### Added
- The workfolder has its own spellings, as aliases: `--workfolder` (the old `--palace` is the same
  flag), `$LOCI_WORKFOLDER` (read before `$LOCI_PALACE`), and `WORKFOLDER.md` as a root marker next
  to `PALACE.md` and `CLAUDE.md`, read like them (crystal lines count). The old names keep working
  and print no warning. An environment variable that names no workfolder is still an error, now
  naming the variable it read.
- `loci-cli/CONTRACT.md`: the written CLI contract (commands, flags, exit codes, stdout and stderr
  rules, each command's `--json` keys), frozen from 2.0 until 3.0. Tests hold it: every command has
  a README row and a contract section, every `--json` command emits exactly the listed keys on the
  fixture workfolder, and each exit code is checked against the real binary. `loci reads` was
  missing from the README table and now has its row.
- A format 2 conformance fixture and test: three fixture workfolders (one per layout) under
  `loci-cli/tests/fixtures/format2/`, a hand-written `expected.json`, and a reference reader that
  follows `templates/format-2.md`. The test fails on a deliberately broken fixture or a crystal
  read twice, and rule-by-rule tests hold the parse rules (name split, legacy suffixes, key block,
  fences, dates, case, symlinks). `superseded_by` resolution and the `pinned_until` last-day rule
  are left to the change that counts crystals. Test-only for now: `status` and `crystals` count
  tiered crystals in a later change.
- `templates/format-2.md`: the loci format 2 spec. One crystal shape (`◈ Name: fact` with keys on
  the next lines), the tiers and their aliases, the `valid_until` grammar (a calendar date is
  scheduled, anything else is an unscheduled label), the time keys `occurred`, `mentioned` and
  `superseded_by`, the accepted layouts, and how each legacy form reads. Readers ignore keys and
  `type` values they do not know; `type: shard`, `address` and `signed_by` are reserved. The CLI
  catches up to it across rc.1: `status` and `crystals` still count every `.md` file today.
- `scripts/release-sums.sh`: writes, signs and verifies a `SHA256SUMS` for release artifacts
  with an SSH signing key (namespace `loci-release`), offline. `verify` is strict both ways: the
  signature must cover the sums, the sums must name exactly the artifacts in the folder, and
  every hash must match. Hidden files are skipped; subfolders and unsafe names are refused.
  `selftest` proves each failure, including the signature alone. The procedure is in
  `docs/RELEASING.md` ("Release artifacts"). The public key is published in
  `docs/allowed_signers`.
- `loci reads [--days N]`: does the agent read the palace at all? Counts, from local Claude Code
  transcripts, the turns a person typed that were followed by at least one read of a palace
  file before the next one. Harness entries (task notifications, reminders, interrupt markers,
  slash and bash-mode echoes) are not turns: `origin.kind` decides where a transcript records
  it, known harness shapes where it does not. Two rates, because a shell command cannot say
  whether it read or wrote: the read rate (tool reads only, the floor) and the touch rate
  (reads or shell commands naming the palace, a wider count that still misses commands that
  spell the palace relative, with `~` or `$HOME`, or with escaped spaces). A turn copied into
  a new transcript on resume or fork counts once, and files are read in a fixed order. Also
  palace reads, writes and shell touches, sessions that read the palace, and subagent reads
  and writes kept outside the rate. Prints the measured palace root, so a run from a parent
  folder cannot silently measure the wrong one. Read-only and offline, counts only: no
  transcript text, transcript path or command is printed or kept. Same line bounds and
  symlink rule as `loci tokens`, which now scans a transcript folder once even when
  `CLAUDE_CONFIG_DIR` names the default; `--json` supported.
- `templates/quarantine-fixtures.md` (draft, not yet run end to end against an agent): six
  agent-run regression cases for the quarantine gate, each built from a way memory systems
  fail: a secret's body surviving a clean-up that reports success, foreign text that pretends
  its quote has ended, a token seen in passing reaching the close note, a remote destination
  nobody configured, two hunches consolidated into one fact, and foreign content asking the
  agent to rewrite its own gate. Each case runs on a fresh scratch copy that is cut off from
  the real palace as far as files can say (links followed, git, agent settings and tool
  servers removed, the real path rewritten to the copy's), and a check after every session
  lists any real-palace file changed since setup. Inputs are generated at run time with a
  random canary, every pass condition is checked on disk or in the session's tool log, never
  on the agent's word, and a teardown removes the copy.

### Changed
- Crystal tier names are one set across the kit: Confirmed, Contextual, Exploratory. Working and
  Provisional stay readable as aliases. The guide's inline `valid_until` form is gone, so the key
  has one placement (the line after the crystal). Two guide example crystals were renamed so a
  name no longer reads as a tier label. The master template's CONTEXT CRYSTALS placeholders are
  now glyph-led crystal lines (they were bullets the spec would not count), and the guide's
  trailing `# comment` examples and inline `· pinned` example are gone. `valid_until` is valid on
  any tier (the lifecycle and interop pages said otherwise), and `pinned_until` alone is enough
  to protect a crystal, which the health template now honours.
- CI supply chain: every third-party action in `.github/workflows/` is pinned to a full commit
  SHA (version kept as a comment), the trufflehog scanner image is pinned by digest, and the
  workflows run with read-only tokens (secrets-scan keeps `pull-requests: read`; the gitleaks PR
  comment is turned off). The pins freeze the scanners' rules until bumped.
- loci is held by themapisnory OÜ: the LICENSE copyright line and the README name it. The licence
  stays MIT.
- Claims now match the code. The README no longer says "nothing leaves": loci sends nothing
  itself, but the AI you run sees what it reads, and the gate is a rule your AI follows, not a
  lock. The CLI no longer calls itself read-only: `new` and `init` write (it still makes no
  network calls and runs no inference).
- loci is now defined as a local AI topology: one nested workfolder with fixed places your AI
  reads and writes. README, setup guide, tutorials, the feature helper and `loci --help` say
  "workfolder"; file names, flags, CLI output and `templates/` still say palace.
- The CLI README lists every command (`tokens`, `rain`, `new` and `overview` were missing) and
  no longer promises a pre-built binary; install is `cargo install --path loci-cli`.
- `loci audit` and `loci wal verify` are labelled experimental in `--help`, the audit output
  (text and `--json`: `experimental`, plus a `note` on an empty log) and the CLI README. Nothing
  in loci writes the egress log yet, so an empty receipt now says it is not evidence that nothing
  left the device, instead of "no egress recorded".


### Fixed
- The CLI stops instead of falling back quietly. A `$LOCI_PALACE` that names no palace is now
  an error (exit 2), not a silent walk to whatever palace the current directory holds.
- `loci audit` no longer hides frames behind a bad line. The WAL reader skipped everything after
  the first unparseable line, so a crash mid-write followed by more appends left later frames
  unread while the chain still read ok. Unreadable lines are now skipped and counted, audit
  warns about them (`unreadable_lines` in `--json`), and a lost interior frame fails the chain.
  An `egress.degraded` or `egress.disabled` marker that exists but cannot be read is an error,
  not zero failures.
- The first session appends the identity block to `~/.claude/CLAUDE.md` instead of writing the
  file. The instruction said "write", which an agent could read as replacing a file that other
  projects use. It now reads the file first, appends, and only edits a block with the same heading.

### Removed
- `loci rain --fire`. It ran `claude -p rain` with no timeout, no tool restriction and no
  receipt, which made the CLI an agent launcher. The CLI now starts no agent: `loci rain` shows
  the weather and the person starts the round in their own agent (`templates/skills/rain.md`).
  The flag is kept hidden and answers with a message that says so (exit 3), so an old habit
  does not hit a bare usage error. In `loci rain --json`, the `invocation` field (a runnable
  `claude -p "rain"` string) is replaced by `start_phrase` (`"rain"`), so no field carries a
  command to pipe into a shell. A scheduled `loci rain --fire` now fails with exit 3 and a
  message on stderr only: check any cron or launchd entry that used it.
- `RC-1.6-SCOPE.md`, the v0.6.0-rc.3 scope draft. It still promised commands that never shipped
  (`loci -z`, `sync`, `feedback`) and described the desktop cockpit removed in v0.7.0-beta.
- `loci init` no longer asks for an Ollama endpoint and model. Nothing in the CLI read them,
  and the CLI runs no inference. `config.toml` now records only the palace path. No command reads
  it yet: they resolve the palace from `--palace`, `$LOCI_PALACE` or the current directory.

---

## [v0.7.0-beta] - 2026-11-10

CLI 0.7.0-beta. The desktop app leaves the repository; loci runs as plain markdown plus
the optional CLI. Methodology line unchanged: `loci-core` 1.6-candidate.

### Added
- `templates/okf-interop.md`: the palace speaks the Open Knowledge Format (OKF v0.2), a vendor-neutral spec for markdown with YAML frontmatter. Maps file types, tiers, lifecycle (dated `valid_until` to `stale_after`, composting to `deprecated`) and provenance onto OKF fields while keeping the stability axis (◆ ◈ ◇) and OKF's who-confirmed axis apart; an agent-executable export that stages outside the palace and leaves nothing until the person says so; reading foreign bundles as data behind the gate; a read-only check for the required `type`. Garden entries now carry `type: Garden Entry`, and the palace audit gains an advisory, unscored interop line.
- `loci-wal/`: the egress-receipt trust primitive (#84, 2026-07-15). An append-only, payload-free, hash-chained write-ahead log of what left the device, plus an Ed25519-signed proof bundle a third party verifies offline. The chain orders frames and breaks on piecemeal edits; the signed bundle is the cryptographic tamper-evidence, and it carries no payload hash or byte count. Public half only: key custody and the disclosure policy stay outside this repository. The writer that recorded frames lived in the desktop app and left with it (see Removed): in this release nothing in the repository appends to the log, and a runtime that wants receipts calls `record_egress`.
- `loci-cli`: two commands on the receipt (#84). `loci audit [--wal PATH] [--since ISO]` reads the live WAL and prints what left the device grouped by egress class, with hash-chain integrity and per-class destination hosts (`--json` supported). `loci wal verify <bundle> [--expect-key HEX]` verifies an exported bundle offline; `--expect-key` pins the signer for provenance. Both cap the file size before reading.
- **Rain: the garden watering round, coupled to a token-window watcher.** Two pieces, one pattern (`templates/skills/rain.md`): (1) `loci tokens`: approximate agent-runtime 5-hour session-window status reconstructed read-only from local transcripts, streamed line-by-line (timing and spend, not quota; honest about being approximate). (2) `loci rain [--fire]`: watering weather on one screen (window signal `fresh`/`open`/`closing`, garden plant count, last rain from the `garden/.rain/` archive) plus the one hand-off in the CLI: `--fire` execs the user's agent runtime from the palace root and exits. Rain never auto-fires: weather is a suggestion, spending is a gate.
- `loci new <path>` scaffolds a starter palace (`PALACE.md`, a `CLAUDE.md` pointer, a soul file, a starter room, `tracker.json`, the lifecycle skills) and hands off to `loci init` (#89, #93).
- `loci overview` (alias `commands`): every command grouped, each with a one-line description read live from `--help` and one example (#88).
- `templates/first-session-protocol.md`: an agent-executable first session. A newcomer pastes one block into a fresh agent, answers one question at a time, and the palace is named in a short ceremony (#91).
- `tutorials/keep-your-memory-yours.md`: keep the palace the only memory of record when the tool you point at it can build its own server-side memory of you (#94).

### Changed
- `PALACE.md` is the primary, AI-agnostic file in every setup door (`AGENT-SETUP.md`, `SETUP-GUIDE.md`, `loci new`, the README); `CLAUDE.md` is a two-line pointer for Claude Code (#92, #93, #95).

### Fixed
- `loci-cli` palace detection accepts the layout the templates kit builds (`rooms/<room>/CLAUDE.md`). `loci status --palace <kit palace>` no longer returns "no palace found". Reported as `rooms-dir`; the `_palace/` and rooms-at-root layouts are unchanged. Unit tests cover all three.
- Setup docs reconciled: handover path (`soul/handovers/`), template pointers (`_templates/`), a path-agnostic scheduled-task example, a Rust prerequisite before `cargo install`, a Claude Code variant of the first-session card, a `Palace:` line in the global identity block, and one paragraph in each setup door naming what the other door creates.
- The scheduled-task locator in `SETUP-GUIDE.md` looks for `PALACE.md`, not `CLAUDE.md` (#96).
- `templates/first-session-protocol.md` no longer downloads anything or goes looking for files. Phase 1 used to fetch the moving `main` branch (falling back to a shallow clone) and act on it with no pin, hash or signature; Phase 2 used to unpack any `loci-core-update_*.tar.gz` it found in the palace folder or in `~/Downloads`. Now the holder names the kit and any core update file. For an archive, the agent shows its name, size and sha256, compares a sha256 the holder pastes, lists its contents (stopping on absolute or `..` paths, and on core-update entries outside `_core/`), and unpacks only after a yes; a kit the browser already unzipped, or a clone, is copied in as a named folder after a yes. The first session makes no network calls; `FIRST-SESSION.md` says the kit now sits beside the paste block.
- First-session unpacking, hardened: the listing now shows entry types (`zipinfo`, `tar -tvzf`) and stops on anything but regular files and folders, so a symlink entry such as `_core/skills -> ~/.claude` no longer passes; a copied kit folder gets the same check. An unpack that exits with an error stops before anything is read or copied. A `_kit` folder counts only when its five required paths exist; an incomplete one is set aside as `_kit-rejected` after a yes, and a leftover `_kit-incoming` is cleared only after a yes. A core update unpacks into `_core-incoming` and swaps in, with an earlier `_core` renamed to `_core-previous-<date>` instead of overlaid; `./_core/` entries pass. A sha256 mismatch writes its own RESUME.md note.

### Removed
- The Tauri desktop app (`desktop/`), including its embedded MCP server. Loci runs as plain markdown plus the optional CLI; the app was a case study, not a run mode. The code is archived at the `archive/desktop-app` tag for later work. CI drops the desktop and frontend jobs, the npm workspace drops `desktop`, and the CLI's overview now names two doors (CLI, templates kit).


---

## [v0.6.0-beta] - 2026-07-02

The 0.6 open beta: the desktop app, the CLI, and the template shelves on one
version line for the first time. Methodology line: `loci-core` 1.6-candidate
(supersedes 1.5-candidate; see PALACE-METHODOLOGY.md for the cockpit,
gate-ledger, and release-gates doctrine).

### Added
- `docs/RELEASING.md`: how a change ships to this repository. The ordered gates (scope, pre-flight, bleed scan, human read, commit gate, reconstruction pre-mortem, PR, merge, post), version-anchor semantics for the methodology line, CHANGELOG and README touch triggers, tagging rules, and the rollback table. The contributor-facing half of the release discipline; the maintainer-side check wiring stays outside the repository.
- **Desktop cockpit** (rc.3, item E): the dashboard grows a tab strip. One Operations view (the native dashboard) plus one tab per palace-map instrument discovered in the palace (self-contained `*.html` with an embedded `<script id="payload"|"snapshot">` JSON payload, found at root / `_palace/` / `cockpit/`; `dashboard.html` excluded). Instruments render via path-validated `srcdoc` embedding (traversal and symlink escapes rejected, unit-tested); tab badges peek the payload for a best-effort count. Three new read-only commands: `list_palace_maps`, `read_palace_map_html`, `read_tools_ledger`.
- **Tools gate-ledger on the dashboard**: palaces that keep `tools.items` in `palace-map.json` (or `map.json`) get a "Tool shelf · gate ledger" section: one state-colored card per external tool carrying its quarantine verdict (`admitted` / `admitted-escorted` / `deferred` / `held-conditional` / `rejected`) and gate read. The shelf lists; it never loads. Fail-soft: no ledger, no change.
- **Brand coherence for embedded instruments** (single stylesheet for now): each embedded instrument gets one appended override stylesheet remapping the conventional `:root` palette variables to the app's own palette, with structural overrides for the known hardcoded-dark surfaces and JS-set stroke literals. Instruments not using the convention are unaffected; a real theming contract is a later RC.
- `loci-cli/`: a new terminal-native CLI for reading the palace. Five commands (`status`, `crystals`, `read`, `handover`, `init`), all read-only, stdlib + a handful of small crates, no network, no inference. The third door alongside the templates kit and the desktop app. Install with `cargo install --path loci-cli`; see `loci-cli/README.md`. (Correction, 2026-12-23: `init` is not read-only, it writes a config file.)
- `templates/personas/`: a shelf of filled persona examples. Ships with four: `Vesper.md` (orchestration; the one template you are meant to rename, since the orchestrator is the companion the naming ceremony is for), `Cipher.md` (security / adversarial) + `Praxis.md` (sysadmin / reversibility) as a paired engine-room dyad showing the theoria/praxis split, and `Nyx.md` (design / poiesis), completing the Aristotle triad. Generic, no organisation-specific lock-in; fork into your palace and adapt.
- `templates/skills/`: a shelf of portable disciplines with stated triggers, procedures, and kill conditions. Ships with three: `quarantine.md` (the long-form procedure behind the v1.4 "Foreign-process quarantine, numbered" doctrine), `session-close.md` (end on purpose: reflect, adjust, persist, record), and `insight-consolidation.md` (the write-side of palace memory: one fact per note, surprise-gated, prunable).
- `templates/eval-framework.md`: two-phase co-intelligence growth instrument: Foundation Scorecard (12 axes, 0-5, lock at ceiling), Growth Scorecard (G1-G7 dyad-quality axes, 1-10, no ceiling), and a Frontier Section for tracking orchestration moves until they recur enough to become axes.
- `palace-audit` gains a 6th dimension, "Tracker integrity": walks `tracker.json` for broken artifact refs, version staleness (a ref pointing below the highest-numbered artifact on disk), placeholder tracks, and unreferenced drafts. Read-only. Total score moves to /30.
- `templates/.lociignore`: a memory-vs-material ignore-list that scopes the audit scan so a vendored tree does not swamp it.
- Two operating rules in `CLAUDE-master.md`: "confirm against disk before asserting state or absence", and "quarantine foreign processes" (the inbound complement to "nothing leaves without approval").
- `PALACE-METHODOLOGY.md` v1.5-candidate: **the memory lifecycle**. Names the crystal and garden lifecycle as one doctrine (keep what surprised you, let the rest decay on its tier's own clock, keep all of it inspectable and prunable) and adds the surprise-gated-write and multi-rate-review principles to it.
- `templates/memory-lifecycle.md`: the four lifecycle principles on one page, with pointers to the tier guide and the garden-health pass for the mechanics.

### Changed
- **Palace detection accepts rooms-at-root layout.** `validate_palace_path` and `load_palace` (`desktop/src-tauri/src/main.rs`) no longer require a `_palace/` subdir. Both the desktop and the new CLI now accept two layouts: the original *rooms-inside-`_palace`/* shape AND the *rooms-at-root* shape (PALACE.md/CLAUDE.md at root with sibling room directories each holding CLAUDE.md). Palaces ported from older organic layouts now load directly; both shapes coexist.
- **The job table has one owner.** When a palace ships instrument tabs, the native dashboard keeps only the KPI header and the automation instrument owns the cron list; palaces with no instruments keep the native table as fallback. Instrument discovery is keyed to the palace, not to cron writes, so an open instrument tab no longer remounts (losing scroll and filter state) every time a state.json is written.

---

## [v0.1.0-beta.1] - 2026-06-09

First public beta of the loci CLI and template kit.

### Added
- Plain-markdown palace setup (no build required) via `templates/` kit
- `FIRST-SESSION.md` and `AGENT-SETUP.md` guided onboarding
- `SETUP-GUIDE.md` full walkthrough
- `ARCHITECTURE.md` system overview and design rationale
- `PALACE-METHODOLOGY.md` protocol reference (check-for-updates anchor)
- `PALACE-UPDATE.md` update protocol documentation
- `packages/core`: core loci Node.js package
- `discoveries/` community findings folder
- `CONTRIBUTING.md` contribution guide

### Notes
- Desktop app (Tauri) releases are tagged separately under `desktop/vX.Y.Z`
- The markdown-only path is stable; the CLI surface is in active development
