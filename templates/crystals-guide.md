---
created: [DATE]
version: 0.1
type: guide
---

# Crystal Tiers - Guide

*How facts live in the workfolder. What changes. What doesn't. How to tell the difference.*

*This guide teaches the tiers. The exact on-disk shape, and how every reader parses it, is in `format-2.md`.*

Crystals are the workfolder's memory system - established truths about you, your work, your world. But not all truths are equally stable. The three-tier system captures that difference explicitly, so the workfolder knows what to trust, what to revisit, and what to treat as a working hypothesis.

---

## The Three Tiers

### ◆ Confirmed (solid diamond)

**What it is:** Foundational facts. Core to who you are, what you do, how you work. Rarely changes. If it does change, it's significant - and worth noting explicitly.

**Examples:**
- Your name, your role, your organisation
- The tech stack you build on
- Your privacy model or core values
- Who your AI collaborator is

**Rule:** Treat ◆ crystals as ground truth. No need to re-verify every session. If you discover a ◆ crystal is wrong, update it and note why it changed.

**Format:**
```
◆ [Crystal name]: [value]
```

**Example entries:**
```
◆ Owner: [YOUR_NAME] - [your role and where you work]
◆ Stack: [your primary tools, e.g. Next.js 14 / Postgres / Vercel]
◆ Core value: Simplicity first. No over-engineering.
◆ Style preference: Bullet points over prose. KISS, always.
```

---

### ◈ Contextual (diamond with dot)

**What it is:** True now, but may shift. Contextual facts tied to the current phase, sprint, contract, or situation. Should be reviewed periodically. Use `valid_until` when the expiry is predictable.

**Examples:**
- Current sprint goal
- Active vendor contract
- This quarter's roadmap priority
- A team member's current role (if in flux)
- A working approach you're trying for a while

**Rule:** When a ◈ crystal reaches its `valid_until` date, flag it for review. Don't auto-delete - review and either confirm, update, or retire.

**Review cadence:** a ◈ with no `valid_until` is looked at when its phase ends, and at least once a quarter. The quarter is loci's own default, not a number taken from a standard. Change the interval to suit; keep one.

**Format:**
```
◈ [Crystal name]: [value]
valid_until: [YYYY-MM-DD or event]
```

**Example entries:**
```
◈ Current sprint: [your current sprint goal, e.g. "Onboarding redesign (new welcome flow + settings cleanup)"]
valid_until: 2026-05-30

◈ Vendor: [your vendor] for [service] - active contract
valid_until: 2026-12-31

◈ Check-in rhythm: Daily 9am check-in while this feature is in flight
valid_until: sprint-end
```

---

### ◇ Exploratory (hollow diamond)

**What it is:** Hypotheses, early findings, working assumptions. Not yet confirmed. Should be promoted to ◈ or ◆ once validated, or retired with a note if they don't hold.

**Examples:**
- A working theory about user behaviour
- An architectural decision you're testing
- A framing you're trying out
- Something you believe but haven't proven

**Rule:** Exploratory crystals are not disposable - they're the workfolder's research in progress. Name them clearly. When you learn more, promote or retire them explicitly.

**Format:**
```
◇ [Crystal name]: [hypothesis]
valid_until: [optional - when you expect to know more]
```

**Example entries:**
```
◇ User behaviour: Privacy-conscious normies don't toggle advanced settings - they trust defaults
valid_until: 2026-Q2-research

◇ Architecture: Moving to edge functions for the auth flow will reduce latency enough to matter
valid_until: after-spike

◇ Framing: [a wording hypothesis you're testing, e.g. "Plain-language labels land better than technical ones for casual users"]
```

---

## Adding Crystals

During a session, add crystals as you learn them. You don't have to wait for a formal review.

**Quick format** (inline in CLAUDE.md or room files):
```
◆ [name]: [value]
◈ [name]: [value]
valid_until: [YYYY-MM-DD or event]
◇ [name]: [value]
```

**Agent rule: start at ◇.** When a crystal comes up in conversation, write it down right away; don't leave it in chat. What the agent concluded itself starts at ◇, however sure it sounds. What the person stated or confirmed may start at ◈ or ◆. After that only a person lifts a crystal, or an agent the person told to: an agent does not promote its own guess.

**Where it goes.** A ◇ gets a file of its own in the room (`rooms/<room>/<slug>.md`, with `type: crystal` and `tier: "◇"`; the shape is in `format-2.md`). A lifted crystal can move into the room's entry file, or into `PALACE.md` when it holds for the whole workfolder. `loci new` lists the soul and the room entry files under `gated:`, so with the gate hook on, an agent's edit there asks you first and a new ◇ file does not.

---

## Promoting Between Tiers

Promotion is explicit. Don't silently upgrade a crystal - note what changed.

```
◆ Framing: [your wording hypothesis, e.g. "Plain-language labels beat technical ones"]
→ Promoted to ◈ 2026-04-15: confirmed by 3 user interviews. Still A/B testing.
→ Promoted to ◆ 2026-05-01: A/B concluded - plain-language wins across all segments.
```

Promotion rewrites the glyph (here ◇ became ◈, then ◆) and keeps the arrow lines below as history. Put any keys such as `valid_until:` directly under the crystal line, before the arrows: a reader stops at the first arrow line.

**Promotion criteria:**
- ◇ → ◈: hypothesis confirmed once, or corroborated by evidence
- ◈ → ◆: stable across multiple sessions/contexts, no longer contextually bound

Demotion also happens. If a ◆ crystal turns out to be false or phase-dependent, move it down and add a note. The history matters.

---

## When One Note Replaces Another

A crystal is replaced by one line on the **old** crystal: `superseded_by: <name>` (or `retired: <date> <reason>`). Dates flag; they never decide. Each rule below says who keeps it.

| Rule | Teaching | Kept by |
|---|---|---|
| **Pointer on the old crystal only.** The new crystal carries no `supersedes`. The old file's history shows its end. | Write the pointer on the old crystal. | requested |
| **The room owner settles a tie.** Two live crystals, one name, same tier, differing facts: nothing wins until the owner writes one line. When the owner wrote one side, the owner still decides, alone. Blame shows it and a counter-proposal stays open. | Show both; name the owner; do not pick the newest. | requested; `loci check` flags the pair (`supersession.same-name`, warn) |
| **An agent writes `superseded_by` only on its own unlifted ◇, in its operator's room.** Anything else it proposes (a staged file or a pull request). | Propose; the person writes. | requested in core; a team can check it in CI |
| **Tier floor.** A crystal is replaced only by one of the same tier or higher. A wrong ◆ is retired with a reason, and the new ◇ stands on its own until a person lifts it. | Retire, do not point down. | checked (warn, from 2.7): `supersession.tier-down` |

*Checked* means `loci check` or a hook sees it. *Requested* means the agent is asked to, and nothing in core can tell. For the agent rule, a team can add a CI step over the pull request: fail any commit whose co-author trailer names an agent and that adds `superseded_by` to a crystal the same agent did not write as ◇. The step reads git, since `loci check` reads state, not history.

---

## `valid_until` Usage

`valid_until` is an optional key on the line after a crystal. It works on any tier and is most useful on ◈ and ◇. Use it when:
- The fact is tied to a specific date (contract end, sprint close, deadline)
- The fact is tied to an event (after the feature ships, after the research round)
- You know roughly when you'll learn more

**Two kinds of value:**
```
valid_until: 2026-06-30
valid_until: sprint-end
valid_until: 2026-Q3
valid_until: after-user-research
```

The first is a date: scheduled, so a machine can check it. The other three are events or labels: kept as written, reported unscheduled (a quarter reads as an event too). Write nothing after the value on the same line.

Only a real `YYYY-MM-DD` date is scheduled. Anything else is a label you read yourself. Prefer a date when you know one.

**Morning check-in surfacing:** The `morning-check-in` process scans for crystals whose `valid_until` is a date within 7 days and flags them for review. This is the workfolder's built-in insight decay mechanism - facts don't go stale silently.

---

## Crystal Placement

| Where | What goes there |
|-------|----------------|
| `CLAUDE.md` (root) | Workfolder-wide facts - identity, stack, values, global working style |
| `rooms/[room]/CLAUDE.md` | Room-specific facts - project state, room context, relevant crystals for that mode |
| `soul/SOUL.md` | Identity-level facts - who you are, what you care about, the soul's core |

Crystals can be duplicated across files if they're relevant in multiple contexts. The workfolder is spatial - the same truth can live in multiple rooms.

---

## Example - Full Crystal Block

```markdown
## Crystals

◆ Owner: [Name] - [Role], [Organisation]
◆ Stack: [Tech stack]
◆ Privacy stance: [One line on how they think about privacy]

◈ Current focus: [Sprint or project goal]
valid_until: [DATE or EVENT]

◈ Check-in rhythm: [The cadence they work to right now - could change]
valid_until: [DATE or EVENT]

◇ Hypothesis: [Something believed but not yet confirmed]
◇ Experiment: [Something being tested]
```

---

*Three tiers. One principle: know what you know, know what you don't, and never let the two blur.*

---

## Pinning a Crystal

Pinned crystals are protected from a review for stale crystals and from any agent-driven cleanup. A pinned crystal will never be flagged as stale, dormant, or a candidate for retirement - regardless of how long since it was referenced.

**Use pinning for:**
- Foundational truths that shouldn't be questioned in routine sessions (values, identity, core principles)
- Deliberately slow-moving facts where recency is not the signal (e.g., a philosophical commitment)
- First fruits - crystallised insights that should persist indefinitely as reference points
- Anything you'd be annoyed to find flagged during a routine health check

**Syntax:**
```
◆ Privacy that works leaves no trace of working.
pinned: true
```

**Rules:**
- Any tier can be pinned (◆ ◈ ◇)
- Pinning does not prevent the human from updating or retiring the crystal manually
- Pinning only protects against *agent-initiated* review and cleanup
- The agent will note pinned crystals during a health check but will not propose action on them
- To unpin, remove the `pinned: true` field (or the older `· pinned` marker, which is still read)

**In the health report:**
```
📌 PINNED - [crystal name]: protected, skipped
```

**Time-windowed pins (optional):**
For crystals that should be protected during a specific period but eventually reviewed:
```
◈ [crystal name]: [value]
valid_until: 2026-12-31
pinned_until: 2026-09-01
```
The crystal is protected up to and including `pinned_until`, then becomes subject to normal health checks from the next day. `pinned_until` alone is enough: it needs no `pinned: true`.

---

## Crystal Lifecycle Overview

```
SEEDED (◇)
  ↓ confirmed once
CONTEXTUAL (◈), often with a valid_until
  ↓ confirmed across contexts, no longer phase-bound
CONFIRMED (◆)
  ↓ [optional] flagged as special
PINNED (◆ with pinned: true) - protected indefinitely
```

Composting (retirement) can happen at any tier. Always add a note when a crystal is retired:
```
~~◈ Check-in rhythm: Daily 9am check-in~~
retired: 2026-06-01 - sprint ended, back to async
```

The history matters. Retired crystals tell the story of how understanding evolved.
