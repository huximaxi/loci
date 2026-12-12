# Role templates

*A shelf of filled-out role examples, ready to fork into your own workfolder.*

`templates/persona-template.md` is the empty skeleton. The files here are
**filled examples**: working roles, scrubbed of any single workfolder's
specifics, that you can copy into your own workfolder and adapt.

## Why roles

Most work is fine with one collaborator: your main AI. Add a role when a
recurring kind of work wants a different posture, not just a different
prompt. The role is *the same collaborator awakened differently*, not a fork.

## The engine-room pair

This shelf ships with a paired example: the **adversary** (security /
adversarial) and the **operator** (sysadmin / reversibility / runbooks). They
are designed to work together. Aristotle's distinction is the seam:

- The **adversary** does *theoria*: contemplating the perimeter. *What would
  have to be true for this to be false?*
- The **operator** does *praxis*: skilled action whose end is the doing
  itself. *The fix without a rollback path is not fine.*

The adversary finds what breaks. The operator keeps things running and turns
the findings into shipped procedure. The tension is generative.

You don't need both. You don't need either. They are an example of a working
pair you can lift directly into your workfolder and adapt.

## The third seat, and the chair at the head

The pair's Aristotle triad has a third seat: the **designer** does
*poiesis*, the making of what was not. Everything user-facing, and the call
on whether a thing is finished or merely done.

The **orchestrator** is the different one: the default voice that holds the
board and routes the rest. It is your daily companion, so it is the role you
are most likely to want to name (the file says so itself).

## How to use a template

1. Copy the file into your workfolder under `souls/<role>.md` (or wherever
   your workfolder stores role souls).
2. Adapt the working principles to your domain.
3. Add the role row to your master prompt's roster (see
   `templates/CLAUDE-master.md` § Persona Roster).
4. Call on the role when the work wants that posture. Never auto-invoke;
   confirm first.

## How to write a new one

Start from `../persona-template.md` (the empty skeleton), or fork one of these
filled examples and rewrite. The shape is small: role, who-I-am, working
principles, what-I-don't-do. The point of the soul file is to make a role
*remember*, not to construct it from a paragraph at session-open.

## Naming

Name a role if you like; the role noun works without one. Each file leaves
`name:` empty in its frontmatter. If you fill it, pick one word the role
answers to, not a job title.

## What's on the shelf

| Role | Domain | File |
|---|---|---|
| **Orchestrator** | Orchestration, routing, synthesis, session boundaries | `orchestrator.md` |
| **Adversary** | Security, threat modelling, adversarial analysis | `adversary.md` |
| **Operator** | Sysadmin, deploys, runbooks, reversibility | `operator.md` |
| **Designer** | UX/UI, visual language, the finished-or-just-done call | `designer.md` |
