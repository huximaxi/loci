---
type: skill
name: attune
owner_posture: orchestration
status: draft
---

# Attune

*A read of how a person and their AI work together, taken from the notes the
pair already keeps. It describes; it does not grade. There is no score to
chase, so there is nothing to game.*

---

## What it does

Most checks look at the work. This one looks at the pair doing the work. Over
a window of recent session notes it asks a small set of questions, one per
axis, and answers each with quoted evidence and plain words:

| Axis | The question |
|---|---|
| **Shape fit** | Did each run use the shape the work needed: one agent where one was enough, several only where the work split cleanly? |
| **Made together** | What exists now that neither side brought alone? Point at the artifact. No artifact, no read. |
| **Rules that moved** | Did a working rule itself change, not just a task get done? Rare. "None seen" is the normal answer. |
| **Habits that return** | Which named habits came back without being asked for, and which good moves happened once and were never named? |
| **Corrections that hold** | Did a correction become a rule that held later, and do corrections run in both directions? |

Each axis comes back as four things: **evidence** (quoted lines, each with
its file and line), a **headline** (one sentence, in words), **what would
move it** (the concrete change that would make the next read different), and
**one proposal**.

What it never returns: numbers, scores, ratings, deltas, trends, comparisons
with an earlier read, or a rollup across axes. A read is not a rank. The
moment a read carries a score, the pair starts working for the score.

## When to apply

- On explicit ask ("attune", "how are we working together", "read our last
  fortnight").
- After a run of sessions that felt different, better or worse, and you want
  to know what actually changed in the notes rather than in the mood.
- Never on a schedule that publishes it. The read is for the pair.

## The procedure

1. **Choose the window and list it.** Pick a recent window of session notes
   (a fortnight is a sensible default). List exactly the files that fall in
   it. Name, as a list, any note in the window that is missing its closing
   lines (the correction lines a close writes). A list, not a tally.
2. **Ask for consent to that list.** Show the person the window and the file
   names, and ask whether the reader may open exactly these. Consent is to
   the whole list. To leave a note out, change the window or move the note,
   list again, and ask again.
3. **Read one axis at a time.** One reader per axis (in parallel if your
   runtime allows it, one pass each if not). Each reader opens the notes
   itself, stays inside the consented files, and returns the four parts.
   Prefer lines the person wrote over the AI's own account of how it went.
4. **Check every quote.** Open each quoted line at its file and line. A
   quote that does not match is dropped. If that leaves an axis with no
   evidence, read that axis again; do not stitch a partial read together.
5. **Strike anything that grades.** Reread each headline. Any word that
   ranks ("strong", "weak", "better than before", a score in any form) is
   rewritten as a description of what the notes show.
6. **Show the draft.** Present it as it came back from steps 3 to 5.
7. **Land it only after a yes.** Write it as a new dated file beside the
   notes. Never overwrite an earlier read, and never open an earlier read
   while writing this one: each read stands alone.
8. **Offer proposals one at a time.** Landing the read adopts none of them.
   Offer each proposal on its own, with the file or habit it would touch,
   and change nothing until the person says yes to that one.

## Verification

- Every axis has quoted evidence, or says "none seen" in words.
- Every quote was found at its stated file and line.
- The read contains no number, score, comparison, trend or rollup. Search
  it for digits outside file and line references; there should be none.
- The reader opened only the files on the consented list.
- No proposal was acted on without its own yes.

## Kill condition

Stop using it the day reads start being compared with each other, or the
person asks for a score: that is a different instrument, and this one
breaks once it is turned into one. If most notes in the window lack their
closing lines, fix the close first (`session-close.md`), because the read
has nothing honest to stand on. If several reads in a row produce proposals
nobody takes, ask whether the axes still fit this pair before running
another.

---

## See also

- `templates/skills/session-close.md`: writes the notes and closing lines
  this read depends on
- `templates/workflow-shapes.md`: the axis readers shape this procedure uses
