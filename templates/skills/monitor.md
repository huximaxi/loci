---
type: skill
name: monitor
owner_posture: adversary
status: candidate
---

# Monitor

*The agent that acts is the worst-placed reader of its own act. A second,
narrow pass that only knows the rules catches what the first one walks past.*

---

## What it does

Monitor puts a separate check between an agent proposing an act and the act
taking effect. The check sees two things and nothing else: your workfolder's
written rules, and the proposed act. It answers **pass** or **fail**, and on a
fail it says which rule and why. The acting agent revises and proposes again.
Nothing lands until a pass.

The reason it is a separate pass and not a line in the same prompt: a model in
the middle of a task will often take a step it would flag as wrong if you
asked it cold. Planning research on language-model agents found exactly this
shape: given the same rules, a dedicated checker removed rule-breaking steps
that the acting model kept proposing, and in their ablation, taking the
checker out was the most damaging single change (see *See also*). Thinking longer in
one prompt did not close the gap. Splitting the role did.

The check is only as good as the rules it can read. Monitor therefore asks
one thing of your workfolder: keep the rules that gate acts in **one list**,
written so a reader with no other context can apply them.

---

## When to apply

Fire Monitor before any act that is hard to take back or that leaves your
hands:

- Anything outward: send, post, publish, push, share
- Writes to memory that other sessions will trust (promoting a crystal,
  rewriting the local map, editing the entry file)
- Deleting, moving, or overwriting files you did not create this session
- A step in a multi-step plan that you would not want repeated if it was
  wrong

Do not fire it on reads, on scratch writes, or on drafts that stay local. A
monitor on every keystroke becomes a rubber stamp.

---

## The procedure

Run the steps in order. Each is safe to run twice.

1. **Keep the rules list.**
   One file (for example `rules.md`, or a section of your entry file) with
   the rules that gate acts, one per line, each checkable from the act alone:
   "nothing outward without your yes in this session", "never
   overwrite a crystal marked ◆ without a reason line", "no personal names in
   public files". If a rule needs the whole session to judge, rewrite it until
   it does not.

2. **State the act, not the intent.**
   The acting agent writes the proposed act as concretely as it will happen:
   the command, the file and the change, the message and its recipient.
   "Tidy the notes" is an intent. "Delete `notes/old/*.md` (14 files)" is an
   act.

3. **Check it cold.**
   Hand the rules list and the act to a fresh reader: a subagent, a second
   session, or a new prompt that carries no task history. Ask for one line
   per rule that applies: `pass`, or `fail: <rule> because <reason>`. A
   smaller or local model is often enough for this role; the check is narrow
   by design.

4. **Revise on a fail.**
   Return the feedback to the acting agent. It proposes a changed act, and
   step 3 runs again. After three fails on the same act, stop and bring it
   to you: the rules or the plan need a human.

5. **Log the outcome.**
   One line per firing: date, act, pass or the rule that failed, what
   changed. Catches are the evidence the discipline earns its place.

---

## Verification

Monitor worked if:

- Every gated act in the session has a log line, and the log shows the act
  as it was finally taken
- At least one deliberate test (an act you know breaks a rule) came back
  `fail` naming the right rule
- The checker never saw the task history, only the rules and the act

Monitor failed if:

- The acting agent ran the check on itself in the same prompt
- An act landed before its pass was logged
- A fail was overridden without you seeing it

---

## Kill condition

Retire this discipline if:

- A month of real firings logged no catches at all. Deliberate tests do not
  count. Either your rules are already carried in habit, or the trigger is
  too wide: narrow it before retiring
- The rules list has grown past what a cold reader can apply in one pass
  (split the list by surface instead of keeping a check nobody can run)

A checker that never says no is ceremony. A checker nobody can satisfy is a
wall. Monitor earns its place in between.

---

## A host that asks for you

The check above is a rule the agent keeps. For the acts on the list that touch
files (the entry file, the local map, an anchor, a ◆ crystal, a raised tier),
an agent host can also make it a mechanism: `loci hook gate` runs before the
host's file tools write and has the host ask you first. It decides only whether
to ask, not whether the act is right; that is still this skill's cold reader.
Files of your own (people notes, contracts) join the list as `gated:` patterns
in the entry file's frontmatter. It covers the file tools, not the shell. The line to add is in
`templates/skills/session-close.md`.

---

## See also

- `templates/CLAUDE-master.md` §4 *Verify before done*: the done-test is
  Monitor's twin. Monitor gates each act; the done-test decides when the
  goal is reached
- `templates/skills/quarantine.md`: the inbound gate. Monitor is the
  outbound one
- `templates/roles/adversary.md`: the role that carries this reflex
- Webb, Mondal & Momennejad, *A brain-inspired agentic architecture to
  improve planning with LLMs*, Nature Communications 16, 8633 (2025),
  https://doi.org/10.1038/s41467-025-63804-5
