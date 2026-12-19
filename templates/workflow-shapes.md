# Workflow shapes

*The geometry of a run, decided before anyone is summoned: which work goes
parallel, where everything has to wait for everything else, and whose hand
writes the result. Choose the shape first and the agents second.*

---

## Why shapes

Most failed multi-agent runs fail on geometry, not on intelligence. Two agents
write the same file. A merge starts before the last reader is back. A critic
reads another critic's notes and agrees with it. None of these is fixed by a
smarter agent; each is fixed by drawing the run before starting it.

The rule above every shape: **the smallest shape that does the job wins.** A
single careful agent is a shape, and it is the default. Go parallel only when
the work splits cleanly into parts that do not need each other.

The diagrams below use `->` for "then" and `||` for "in parallel".

---

## The shapes

### 0. Solo

**Reach for it:** almost always first.

```
one agent -> reads the source -> does the work -> shows the result
```

If you cannot say what a second agent would see that the first cannot, you
do not need a second agent.

### 1. Parallel proposals, single lander

**Reach for it:** you want several angles on one question and one answer.

```
frame the question
  -> || one proposer per angle (each returns content, writes nothing)
  -> wait for all proposals
  -> one lander merges them into a single draft
```

When two proposers arrive at the same idea on their own, the overlap is
information; record it. The lander keeps disagreements visible instead of
smoothing them out. A garden watering round (each voice tends the plant it
has something to add to, and one person lands the result) is this shape.

### 2. Paired critique

**Reach for it:** you have candidates (drafts, names, plans) and need an
honest choice between them.

```
the lead states the criteria and what rules a candidate out
  -> || two critics, each reading each candidate alone
  -> wait for every critique
  -> the lead decides; any dissent it overrules is quoted, not paraphrased
```

Give the two critics different lenses. If they agree on everything, read the
candidates again yourself. The critique advises; the person chooses.

### 3. Axis readers

**Reach for it:** a question splits into independent axes, or a long record
has to be read along several lines at once.

```
list the source once
  -> || one reader per axis, each opening the source itself
  -> wait for every axis (a missing axis is reported as missing)
  -> one synthesis
  -> || one skeptic per claim in the synthesis; the claim falls
     unless the source confirms it
```

One axis failing never blanks the others, and is never averaged away.
`templates/skills/attune.md` uses this geometry with reads in place of claims.

### 4. Gate chain

**Reach for it:** something is about to leave the machine (a push, a pull
request, a publish, a message).

```
re-check what is true now
  -> pre-mortem: assume it went wrong; how?
  -> verify: does it do what it claims?
  -> adversary: what does it reveal, and how is it undone?
  -> fix list, then the exact commands, handed to a person to run
```

Serial on purpose: each gate reads the output of the one before it. The run
prepares the change; a person ships it. `docs/RELEASING.md` walks this shape
for a release of this repository.

### 5. Scan, judge, shadow

**Reach for it:** a recurring scan produces a to-do list, and the list
itself could be wrong.

```
|| mechanical readers (fetch, diff, count; no model needed)
  -> one judge joins their output against the source of truth
  -> a ranked list of proposals
  -> || shadow readers ask: should each item be on the list at all?
  -> pre-mortem on the top few
  -> one scribe saves the dated report
```

The shadow and the pre-mortem ask different questions. The shadow asks
whether; the pre-mortem asks how it fails. Put the cheap mechanical stages on
the smallest model you have, or on no model.

### 6. Reconcile sources

**Reach for it:** several sources each report a number, and a decision will
rest on those numbers.

```
|| one reader per source (the value, its date range, its coverage, doubts)
  -> wait for every reader
  -> one reconciler checks each headline number against a second source
  -> a number with no second source is marked unconfirmed and is not quoted
  -> one scribe writes the brief
```

Align the date ranges before comparing. Two honest sources over different
windows will disagree, and the disagreement teaches nothing. This is the
shape to reach for after any instrument you rely on has misbehaved.

### 7. Parallel-session notes

**Reach for it:** two sessions run side by side on overlapping work, on
purpose or by accident.

```
|| each session writes its own note, named by timestamp (no collisions)
  -> each note lists the surfaces it touched and what it already sent out
  -> the continuing session lists every surface named twice
  -> a person names the owner of each shared surface; merge by hand
```

See `templates/skills/handoff.md`.

### 8. Sensor, then judge

**Reach for it:** something should be checked the same way every time, and
also understood.

```
a deterministic check runs (same input, same output, no model, no network)
  -> a model judges the output: drops false alarms, adds what no rule sees
  -> proposals only; nothing changes until a person says yes
```

The sensor can run unattended on a schedule; the judge runs when a person is
present. `templates/skills/prompt-check.md` is this shape.

### 9. Close

**Reach for it:** a session is ending.

```
reflect: what shifted, what was decided, what changed in how we work
  -> draft the record, both correction directions included
  -> run the cheap checks
  -> write after a yes; say what was written and what was left alone
```

See `templates/skills/session-close.md`.

---

## Rules that hold in every shape

**A person says yes.** Findings are proposals. Nothing ships, posts, sends or
merges on an agent's own decision.

**Save where you find it.** A finding worth having is written down when and
where it was found, whether or not anyone acts on it. The saved report is the
record; the chat is not.

**One writer per surface.** Many agents may read and propose. Each shared
file, branch or document has exactly one agent that writes it.

**Critics stay apart.** A critic never sees another critic's read before
returning its own; otherwise the agreement is an echo. Overruled dissent is
kept in its own words.

**Wait only where it matters.** Make everyone wait only at the step that
needs everyone: a merge, a ranking, a reconcile. Everywhere else, let
finished items move on.

**Unchecked is not clear.** A check that crashed, timed out or had nothing to
read is reported as unchecked. It never counts as a pass. Silence is not
agreement.

**Read the original.** Every judge and every builder opens the source, not a
summary of it, and not a summary of a summary.

**Look for orphans first.** An agent that wrote files and then stopped has
not necessarily lost its work. Before running it again, look at what it left
on disk.

**Seen or reported.** Label each claim: *seen* means opened at the source
(say where); *reported* means relayed, inferred or not opened.

**Age next to data.** State how old the data is in the same place as the
data. Stale data is called out, not footnoted.

**A number carries its context.** Every figure travels with its window, its
source and how sure you are. A bare number invites the wrong decision.

**Two gates before anything leaves.** First a pre-mortem (could this
backfire?), then a person's yes to act.

### The fan-out window guard

Before any run that puts several agents to work at once:

1. **Check the room.** Is there enough budget left in this session (time,
   context, tokens) for the whole round to finish?
2. **Send a canary.** One small agent goes first and must come back before
   the rest start. If it cannot finish, neither will the crowd.
3. **Save as you go.** Each agent writes its finding the moment it has one,
   not at the end of the round.
4. **Split big rounds.** Two rounds of half the size lose at most half the
   work if something gives out; one big round can lose all of it.

**A bad example** (invented, but common). Ten readers are launched together
near the end of a long session, and each holds its finding for a final merge
step. The session's budget runs out while the seventh reader is still
working. Nothing comes back: six finished reads existed only in memory, and
went with it. A canary would have shown in seconds that the budget was thin.
Saving as they went would have kept all six. Two rounds of five would have
finished the first five whole.

---

## See also

- `templates/skills/README.md`: the shelf of disciplines these shapes run
- `docs/RELEASING.md`: the gate chain, written out for a release
- `PALACE-METHODOLOGY.md`: the methodology line these shapes belong to
