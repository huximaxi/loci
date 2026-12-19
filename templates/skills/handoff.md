---
type: skill
name: handoff
owner_posture: orchestration
status: draft
---

# Handoff

*Two sessions working side by side can overwrite each other without either
noticing. A handoff note makes the overlap visible, and a person decides who
owns what. Nothing merges by itself.*

---

## What it does

When two sessions (two windows, two agents, two people) work on overlapping
things, each one writes a short note: what it touched, what it already sent
out, and what is still open. The notes rely on two cheap properties:

- **A name that cannot collide.** Each note is named by a UTC timestamp plus
  a short slug, and writing a note never overwrites an existing one.
- **A list that makes collisions visible.** Each note lists its touched
  surfaces, one per line. A scan across open notes shows any surface named by
  two or more of them.

A shared surface is never resolved by an agent. A person names its owner.

## When to apply

- Before closing a session that another session will continue.
- When you deliberately split work across parallel sessions and mean to
  merge it later.
- The moment you notice two sessions working on the same file, branch,
  ticket or document by accident. Stop both, write the notes, then decide.

## The procedure

**In the session that hands off:**

1. **Write the note** in the shared notes folder, named
   `<UTC timestamp>-<short slug>.md`, for example
   `20260301T141502Z-docs-pass.md`. If that name already exists, do not
   overwrite it; wait a second and write again.
2. **Fill every section.** Write "none" in a section rather than deleting it:
   - **Merge intent:** converge with the other session, or stay separate,
     and why.
   - **Already sent out:** everything pushed, posted, sent, approved or
     published, so the other session never does it twice.
   - **Touched surfaces:** one per line, each starting with `- `: files,
     branches, tickets, shared documents.
   - **Narrative:** what happened, in a few lines.
   - **Work objects:** each thing made, with its path.
   - **Decisions:** each with its reason.
   - **Open loops:** what is unfinished, and what it waits on.
3. **Pass the note's path** to the other session. Keep the note on the
   machine; sharing it anywhere else is its own decision.

**In the session that continues:**

4. **List the open notes** with their age. Ask the person about any note
   older than two days: absorb it, or keep it open?
5. **Scan for shared surfaces.** Collect the touched surfaces from every open
   note and list each surface named by two or more.
6. **A person names the owner** of each shared surface. Until they do, no
   session writes to it. Never merge conflicting work on your own judgment.
7. **Reconcile by hand.** Read both narratives, drop duplicated work
   objects, join the open loops, and check "already sent out" before taking
   any outward step.
8. **Absorb when asked.** Once a note is reconciled, and only when the person
   asks, move it into an `absorbed/` folder beside the open notes. One note
   at a time. Absorbing moves a file; it never deletes one.

## Verification

- No two notes share a name, and no note was ever overwritten.
- Every note has every section, with "none" where nothing applies.
- Every surface named twice has an owner chosen by a person, recorded
  before either session wrote to it again.
- Every absorbed note still exists under `absorbed/`.
- Nothing listed under "already sent out" was sent a second time.

## Kill condition

Retire it for a workfolder that never runs sessions in parallel; one session at
a time needs only its close note (`session-close.md`). If open notes pile up
unabsorbed for weeks, the habit has stopped working: either the sessions are
not really parallel, or the reconcile step is too heavy. Fix the cause
before writing more notes.

---

## See also

- `templates/skills/session-close.md`: the close that a handoff note
  complements when work continues elsewhere
- `templates/workflow-shapes.md`: the parallel-session notes shape
