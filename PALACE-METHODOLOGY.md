<!--
  loci-core methodology version tracker.
  Version anchor is the parseable blockquote below (loci-core version / stable / status).
-->

# loci-core · workfolder methodology

Workfolder methodology version tracker. The structural and intellectual core of loci, one version line with the CLI and the templates kit from 2.0.

`loci-core` is the **cognitive substrate** of the workfolder: the templates, processes, and concepts that define how a workfolder works. The methodology is plain text and engine-agnostic. Any LLM with file access can run it. When you check for updates, this is the version you are comparing.

> This document tracks the *methodology* line of loci-core: the plain-text templates, on one version line with the CLI from 2.0.

> loci-core version: 2.7.0
> stable: 2.0
> status: candidate
> updated: 2026-12-22

---

*Older entries below name files as they were at the time. Templates that have since left the kit are
listed in the 3.0 entry of `CHANGELOG.md`.*

---

## 2.1 candidate line · 2026-12-12 (now carried by the release number)

**Any agent, same memory.** `AGENTS.md` is the pointer and the room file; `CLAUDE.md` is a one-line
`@AGENTS.md` hand-off for Claude Code, and the CLI reads both. The kit ships roles (orchestrator,
adversary, operator, designer) instead of named personas, and the setup docs speak to your agent,
not one vendor. `loci check` gains `budget.entry`: an entry file an agent reads every session stays
under 200 lines. Candidate until it has run on real workfolders.

**The agent that acts does not grade itself.** A new candidate skill, `templates/skills/monitor.md`,
puts a cold rules check between a proposed act and its effect. *Verify before done* becomes a
done-test: yes/no criteria with evidence, checked by a pass that did not do the work, at named
checkpoints written as observable states. The orchestration rule gains its condition: extra agents
help when their jobs differ, not when they multiply. Grounded in Webb, Mondal & Momennejad,
Nature Communications 16, 8633 (2025), https://doi.org/10.1038/s41467-025-63804-5.

---

## v2.0 · stable 2026-12-12 (candidate from 2026-11-25)

Graduated after a clean seven-day soak of `2.0.0-rc.2` and a `loci check` run on a real workfolder; nothing walked back.

**One version line.** The methodology, the templates kit and the CLI now share one
number. The methodology spent 1.0 to 1.6 on its own; the frozen crystal format
(`templates/format-2.md`) changes how 1.x files are counted and read (legacy forms still read), so 2.0 says so. No methodology rule
changed in this section: the number moved, the text did not. 2.0 is `stable`: it graduated
on 2026-12-12, after use against a real workfolder with nothing walked back.
The anchor field is still named `loci-core version`: it names this methodology
line, and the update checker parses it. From 2.7 its value is the release version
(the same number as `loci --version` and the kit stamp); `stable` and `status` carry
the ratification state.

---

## v1.6-candidate · 2026-07-02

**The cockpit and the release gates.** Two operational shapes earn doctrine lines
this version:

- **A workfolder surfaces itself through instruments, and the cockpit discovers
  them.** An instrument is a self-contained page a workfolder generates for itself
  (a map, a watcher, a ledger), carrying its own live data. The cockpit (a
  dashboard, an app, a generated page) finds instruments by convention rather
  than configuration, embeds them without rewriting them, and shows one
  Operations view beside them. **One list, one owner:** when an instrument
  owns a dataset, no other surface renders that dataset too; duplicated lists
  drift, and the reader learns to trust neither.
- **The tool shelf is a gate ledger.** A verdict on foreign tooling (admit,
  escort, defer, hold, reject) is recorded as durable, visible data where the
  workfolder's maps live, not as prose in a session log. A verdict once made
  should never need re-deriving; re-litigating the same tool each time
  someone reaches for it is how quarantine discipline erodes.
- **Releases pass through ordered gates.** The contributor-facing half is now
  a shipped procedure (`docs/RELEASING.md`): scope, pre-flight, bleed scan,
  human read, commit gate, adversarial reconstruction, PR, merge, post. The
  doctrine line it operationalizes is old (nothing leaves without approval,
  release is re-expression); what is new in 1.6 is that the gates are written
  down in order, with a rollback path per stage.

Implementation shipped alongside this line: the desktop cockpit (instrument
tabs + tools gate-ledger) and the release-gates document. This section names
the shapes so a workfolder without the app can still apply them.

## v1.5-candidate · 2026-06-15

**The memory lifecycle.** A workfolder is not a filing cabinet that only fills; it is a
living store that also decays, and that you can always read. This version names the
lifecycle the tier system and the garden-health pass already imply, and adds two
principles to it:

- **Keep what surprised you.** Not everything said in a session is worth a crystal.
  What earns a slot is what your prior context would not already have predicted: the
  note that adds signal, not the one that restates what the workfolder already holds.
  "Write it all down" is the cheap rule; "write down what's new" is the one that
  keeps memory legible.
- **Let the rest decay, on its own clock.** Forgetting is maintenance, not loss.
  Demotion, expiry (`valid_until`), and composting are first-class healthy steps, not
  failures. And the three tiers re-validate at different rhythms: ◇ exploratory facts
  churn fast, ◈ contextual ones turn over more slowly, ◆ confirmed ones almost never.
  A stale ◇ is normal; a stale ◆ is a signal. Match the review cadence to the tier,
  not one clock for all.
- **Keep all of it inspectable, and prunable by you.** Memory you can read and prune
  is memory you can trust. Every crystal can show its provenance: why it exists, when
  it landed, which tier it holds. Deletion is gated and reversible (the workfolder
  composts, a move with a note, rather than hard-deleting), and it never removes
  anything without asking. This is the privacy axis: a store you cannot read or prune
  is not a store you control.

None of this is automatic. The agent surfaces candidates (stale, redundant, overdue
for review) and you decide. A machine can flag structure; it must not adjudicate
meaning. See `templates/crystals-guide.md` (tiers, promotion, composting),
`templates/garden-health-template.md` (the surfacing pass), and
`templates/memory-lifecycle.md` (the four principles on one page).

**Operational pieces shipped with this line.** Three new templates and one
detection fix operationalise the 1.5 doctrine without changing it:

- `loci-cli/`: a terminal-native CLI for reading your workfolder. Five commands
  (`status`, `crystals`, `read`, `handover`, `init`), all read-only, no
  network, no inference. The third door alongside the templates kit and the
  desktop app. (Correction, 2026-12-23: `init` writes a config file.)
- `templates/roles/`: a shelf of filled role examples (`adversary.md`,
  `operator.md`) showing the paired-role pattern (theoria + praxis). The
  empty skeleton at `templates/persona-template.md` stays the starting point;
  the shelf shows working examples you can lift directly.
- `templates/skills/`: portable disciplines with stated triggers, procedures,
  and kill conditions. This release ships `quarantine.md`, the long-form
  procedure behind the v1.4 "Foreign-process quarantine, numbered" doctrine.
- **Workfolder detection accepts rooms-at-root.** The desktop's
  `validate_palace_path` and `load_palace` no longer require a `_palace/`
  subdir. Workfolders ported from older organic layouts (rooms grown at the root
  directly, never moved into `_palace/`) now load directly. The CLI uses the
  same dual-layout acceptance.

---

## v1.4-candidate · 2026-06-11

**Co-intelligence eval framework.** A two-phase growth instrument for measuring
how well a workfolder and its AI companion operate together over time. Phase 1
(Foundation Scorecard, 12 axes, 0-5) establishes the working basis. Phase 2
(Growth Scorecard, G1-G7, 1-10) measures dyad quality and learning velocity with
no ceiling. A Frontier Section tracks specific orchestration moves to try in the
next eval window; demonstrated moves graduate to Growth axes. Template:
`templates/eval-framework.md`.

**Tracker integrity (palace-audit Dimension 6) + `.lociignore`.** The structural audit gains a sixth dimension that walks `tracker.json`: broken artifact refs, version staleness (the tracker pointing below the highest-numbered artifact on disk), placeholder tracks, and drafts on disk that no track references. The tracker is the one file a human edits while files move underneath it, so it drifts where the other five dimensions never look. Filename comparison normalises to Unicode NFC, since an NFD em-dash or accent on disk otherwise reads as a false "missing". A new `.lociignore` (memory vs material) scopes the scan so a vendored tree does not swamp it. All checks are read-only: drift is reported, never auto-reconciled. The audit total moves to /30.

**"Confirm against disk" operating principle.** A new default rule in the master prompt: the filesystem is ground truth, and pointers, memory, and prior context are hints. The live document is the highest-numbered one on disk. State is checked against disk before it is reported (no more confidently reporting v0.14 as current when v0.18 is live), and absence is confirmed with a second scoped probe before it is asserted (a truncated listing is not a missing file). Three real failure modes, one principle.

**Foreign-process quarantine, numbered.** The cross-provider quarantine instinct becomes a standing rule. Anything that did not originate inside the workfolder (a script, a check-in, an importer, an update protocol) is foreign and treated as untrusted code: read it as data before executing, sandbox where possible, structure-only access by default, contents only by explicit per-item approval. Cross-provider movement inherits the rule. The inbound complement to "nothing leaves without approval".

---

## v1.3-candidate · 2026-06-08

**Portability seam (cross-provider detection).** Workfolder detection works by structure only. A folder is a workfolder when its root holds `WORKFOLDER.md`, `PALACE.md`, `CLAUDE.md` or `AGENTS.md`; a room is a folder holding a `CLAUDE.md` or an `AGENTS.md` (both are read when both exist; a link from one to the other is read once). `CLAUDE.md` and `AGENTS.md` are the entry files most agents read, so a folder another agent already uses is found as it stands. The CLI does not read `.cursor/rules` or `.windsurfrules`. Foreign content is never trusted by construction; reading it is a separate, quarantined step. The principle: loci reads *across* providers without anyone federating up to a central server. Portability, not centralisation, is the moat.

**`palace-update`, revived.** The update path returns as the methodology behind the app's check-for-updates: read this version anchor, compare against the latest published loci-core, and report what changed. Read-only and explicit by default. The check runs when you ask it to, never as a background poll, and it shows the delta rather than applying it. You decide what enters your workfolder.

---

## v1.2 · 2026-05-11

**Workfolder Dashboard overlay.** Local workfolder-state tracker rendered as a dashboard: rooms grid with state dots, active tracks (persona-tagged), a gate-aware phase roadmap, blockers, and a crystal counter. All state read locally, nothing leaves the machine. Wireframe lives in the app at `desktop/src/palace-dashboard.html`.

---

## v1.1 · 2026-05-11

**Node-entry ritual.** Four protocol levels (0 = none, 1 = phrase, 2 = breath + visual, 3 = full focus engine). Always skippable. Sovereignty principle: content is always one tap away. The ritual is a threshold, never a gate.

---

## v1.0 · 2026-05-08

**Garden Health process.** A structured health pass over crystals, plants, handovers, and rooms. Surfaces stale or dormant nodes for human review. Never auto-archives. Produces a health report per run.

**Crystal pin.** A `pinned: true` field (or `· pinned` inline marker) protects any crystal from garden-health flagging. `pinned_until: DATE` supports time-windowed protection. Full crystal lifecycle: Seeded → Contextual → Confirmed → Pinned → Composted.

**Session Strategy as a room attribute.** A `session_strategy` block in every room declares its context-loading scope: `always-load`, `on-demand`, or `per-session`. `auto_detect: true` lets the agent read the first message for room signals before asking.

**Observation Scope.** A section in the soul file declaring what the AI tracks about the user, about itself, and what it deliberately ignores. Turns memory from accidental into intentional.

**Synthesis Automation.** A full template for the workfolder synthesis pass. Five synthesis questions, four verbosity modes (verbose / quick / pattern-only / connections). `auto_apply: false` is non-negotiable: synthesis proposes, the human confirms.

**Peer Cards.** A human-authored user representation, written with intention rather than auto-extracted. Covers identity, working style, domain expertise, values, constraints, and working history. The companion to Observation Scope.

---

## v0.9 · 2026-05-08

**Output primitives.** Typed, named formats for exporting workfolder work as archivable artifacts. First primitive: `git-log-incident`, a session arc rendered as an annotated commit log.

**`palace-update`.** The update entry point for existing workfolder holders: a delta analysis of your workfolder against the current loci-core version, with a verbose gap report. *(This is the methodology behind the app's "check for updates": it reads this version anchor and reports what changed.)*

**`loci-feature-release` process.** End-to-end release pipeline for workfolder features: template → feature card → changelog → branch → gate → PR → deploy.

---

## v0.8 · May 2026

**Persona Roster + Self-Starter Orchestration Loop.** The quartet pattern (an orchestrator plus specialist personas) with an explicit decision loop. *Józan paraszti ész* gate before escalating to multi-agent: ask what the simplest shape is that still works, and escalate only when it demonstrably fails. Never auto-invoke; offer to the human first.

**`<success_criteria>` in the prompt wrapper.** Evaluation-first prompting: define what done looks like before writing the task instruction.

**`palace-audit` process.** A structural self-scan: reads the CLAUDE.md files, soul files, and handover chain for staleness, duplication, broken references, and coverage gaps. Scores out of 25.

**Local map.** An ASCII workfolder architecture diagram. Five layers: global behavioral → project state → rooms → knowledge core → connections.

---

## v0.7 · May 2026

**Crystal tiers formalised (◆ ◈ ◇).** Confirmed / contextual / exploratory, with `valid_until` expiry and promotion criteria between tiers.

**Entanglement tracking.** An experimental log of resonance peaks, named unknowns, fruits, and patterns.

**The Gate (`[username]GATE`).** A named human-review checkpoint before anything ships, sends, or becomes irreversible. The right balance of human-AI attention is never fixed; the gate is where it is continuously refined.

**Garden-memory generator.** A pass that assesses each plant's arc (seed / sapling / plant / crystal-ready / fork / stale) and proposes promote / retire / fork / new-question.

**Individual garden files.** One file per plant, with full archaeology and no merge conflicts.

---

## v0.6 · April 2026

**`session-delta` process.** A structured handover written at session close: artifact list, TL;DR, state snapshot, decisions, open blockers, and the exact next-session opener.

---

## v0.5 · April 2026

**`palace-update` process.** Delta analysis of a user's workfolder against current loci features, with verbose gap reports (why it matters, the exact fix, an effort estimate). Verbosity modes: full / quick / area-specific / summary.

**Cherry-pick onboarding flow.** Opt-in questions: morning check-in, autodream, skill-eval cadence, insight-decay rules. One question at a time; `skip` and `skip all` always valid.

---

## v0.4 · April 2026

**ASCII logo.** Four rooms, one per letter, drawn in the same box characters as the workfolder walls. One visual language throughout.

**Engine-agnostic "works with".** The workfolder is plain text; any LLM with file access can run it. The naming convention is not a lock-in.

---

## v0.3 · April 2026

**Naming ceremony.** The agent's name is shaped by what it has learned about the user, not offered cold at the start.

**Daily routine check-in.** A personalised morning brief, seeded by how the user actually starts their day.

**Autodream.** Weekly scheduled workfolder housekeeping. Runs without you.

---

## v0.2 · March-April 2026

**Garden first-class.** The garden moves from optional appendix to core feature.

**L0-L3 retrieval hierarchy.** Context loads in priority layers: soul identity → active state → room context → deep history.

**Persona templates.** Named thinking modes with their own soul files and gardens.

**Crystal expiry.** A `valid_until: YYYY-MM-DD` field keeps stale facts from calcifying as ground truth.

---

## v0.1 · March 2026

Initial release. Room structure, context crystals, the soul file, session deltas, and the CLAUDE master template. Four-room default layout. Basic handover format. Crystal tiers (◆ ◈ ◇).

---

*loci-core tracks the workfolder, not the apps. Local-first, plain text, yours.*
