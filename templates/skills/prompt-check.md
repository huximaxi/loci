---
type: skill
name: prompt-check
owner_posture: orchestration
status: draft
---

# Prompt Check

*Read a prompt before it runs, against the parts a good prompt has. Return
the improved prompt and stop. The check sharpens the ask; the person decides
whether to send it.*

---

## What it does

Holds a prompt up against a short list of parts, names what is missing or
unclear, ranks the gaps by what each would cost the run, and hands back exact
fixes plus the whole improved prompt in one block. Then it records which
*kinds* of gap it found, so a gap that keeps recurring can become a check of
its own.

It has two halves. A **sensor** (a fixed list of patterns, or a small script)
gives the same mechanical read for the same prompt every time. A **judge**
(the model) drops what the sensor got wrong and adds what no pattern can see.
Either half alone is weaker: the sensor misses meaning, the judge drifts.

The parts of a good prompt:

| Part | It answers |
|---|---|
| **Purpose** | What is this run for? |
| **Current state** | What is true right now, and why does the ask exist? |
| **Reader** | Who will read or use the result? |
| **Boundaries** | What is in scope, and what stays out? |
| **Return form** | What shape does the answer come back in? |
| **Done when** | How will anyone tell the work is finished? |
| **Limits** | Tone, length, tools, budget, things to avoid. |
| **One question** | Room for at most one question back, if any is needed. |

## When to apply

- On explicit ask ("check this prompt", "sharpen this").
- Before a long or expensive run: a fan-out, an unattended job, anything
  whose failure costs more than the minute this takes.
- Before reusing a prompt as a template for others.

## The procedure

1. **Capture.** The prompt is the text that came with the ask, or else the
   person's previous message, or else a file they name. Copy it somewhere
   temporary and outside any repository. Note any attachments that came with
   it. Remove the copy when done.
2. **Run the sensor.** Apply the mechanical checks: missing parts, words
   already known to carry two readings, and any check the pair has promoted
   (step 7).
3. **Judge.** Keep at most five gaps, ranked by cost to the run. Drop any
   sensor hit that is a false alarm and say why in a few words. Then add the
   kinds of gap no pattern catches:
   - a **missing part** from the table above;
   - a **word with two readings** that the sensor does not know yet;
   - a **claim stated as fact** that the work ought to test instead;
   - a **conflict**: a date, number or name that disagrees with something
     the person said earlier;
   - a **silent choice**: the prompt picks a file, branch, reader or default
     without saying so;
   - **two writers, no merger**: two pieces of work will write the same
     place and nobody is named to reconcile them.
4. **Return, in this order, and short:**
   1. **Present:** one line naming the parts the prompt already has.
   2. **Gaps:** ranked; each one is the gap, the words it is about (quoted),
      and what it costs if left.
   3. **Fixes:** three to five numbered edits, each given as the exact
      replacement text. Keep the person's voice and structure. Do not
      inflate the prompt; touch a typo only if it changes the meaning.
   4. **Improved prompt:** the whole thing, in one block, ready to send.
   5. **One question,** only if a gap cannot be closed without the person.
5. **Log the kinds, not the words.** Record the type of each gap kept (a
   short name such as `unstated_reader` or `silent_choice`), never the
   prompt's text. When the person says which fixes they took, record that
   too.
6. **Learn.** Look across the log. A gap type seen in two or more separate
   runs is named as a **candidate check**, and offered to the person in one
   line.
7. **Promote only after a yes.** A person promotes a candidate: write its
   pattern (or, for an ambiguous word, its two readings) and a one-line fix
   into the pair's own checks, kept apart from the starter list. Re-run the
   sensor's self-test after any promotion. A gap that keeps recurring
   because the person keeps leaving it is a habit, not a rule: offer it as a
   standing line for their own prompt template instead.

## Verification

- The improved prompt was returned, and not run.
- Every fix is exact replacement text, not advice about text.
- The log holds gap types only; no prompt text is in it.
- The active checks changed only where a person said yes to a promotion,
  and the starter list is untouched.

## Kill condition

Drop the learn loop if no candidate has been promoted after many runs: the
log is collecting noise, and a fixed checklist will do. Drop the whole skill
for a pair whose prompts are short, routine and cheap to rerun; the check
costs more than the gaps it would find. Never keep a promoted check that
fires on most prompts and is overruled most times; retire it.

---

## See also

- `templates/workflow-shapes.md`: the sensor-then-judge shape this follows
- `templates/skills/README.md`: how a skill on this shelf earns its place
