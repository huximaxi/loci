---
type: skill
name: session-close
owner_posture: orchestration
status: stable
---

# Session Close

*End on purpose, not on exhaustion. A session's learning has a half-life, and
it is freshest at the close; deferring consolidation to "later" is where the
learning leaks.*

---

## What it does

Turns the end of a working session into a small, fixed discipline: reflect on
what shifted, adjust the working docs while the shifts are still visible,
bank the durable learning, and write a short honest record. The close is not
an optional extra after the real work; it is the step that makes the next
session start warm instead of cold.

The failure it prevents is quiet: a session that ends without this pass loses
exactly the things that were hardest to earn (the decision's *why*, the
pattern that finally got named, the loose end that everyone still remembered
at the time).

## When to apply

Any time a working session ends with intent to stop: an explicit "let's
wrap", a natural completion, or a handover to a future session. This is
closure's standard form. A hard interrupt (crash, timeout, emergency) is the
only exempt ending, and the next session's open should then run this pass
retroactively, first thing.

## The procedure

1. **Reflect.** What shifted this session? New learnings, decisions made and
   their reasons, patterns observed, things that grew or died. List them
   before touching any file; the list is the input to everything below.
2. **Adjust the docs.** Update the current-focus note, prune done items from
   the quest log or task list, fix anything in persona or skill files that
   drifted from how the work actually went. Leave untouched what doesn't
   need it; a close that rewrites everything is as suspect as one that
   rewrites nothing.
3. **Persist.** Write down anything durable from step 1: one fact per note,
   linked and indexed. Look for a note that already says it first, and update
   that one instead of adding a second.
4. **Write the close note.** Three short sentences: what you came with, what
   happened or pivoted, what crystallised or carries forward. Grounded and
   dry, not a victory lap. The open intent was a guess; this is the record.
5. **Confirm.** State plainly what was updated and what was left alone, and
   why. Queue anything that belongs to the next session rather than forcing
   it now.

## Verification

- The next session can open cold, read the close note plus the adjusted
  docs, and know where to stand within a minute or two.
- Every durable learning from step 1 exists as a note (step 3) or was
  deliberately judged ephemeral. None are only in the transcript.
- The quest log contains no item that was actually finished this session.

## Kill condition

This one stays; it is load-bearing for the whole memory loop. If the closes
start feeling like ceremony (nothing shifted, nothing to adjust, notes that
never get recalled), the problem is upstream: sessions too small to learn
anything, or an index too noisy to recall from. Fix those; don't drop the
close.

## Optional: let your agent host nudge you

The close is yours to run. If you want a reminder when it matters, `loci hook`
(experimental) can sit in your agent host's session hooks. It records one line
of metadata per event in `~/.loci/sessions/lifecycle.jsonl` (never transcript
text) and only ever nudges:

- **At start:** another session is still open on this workfolder (two writers
  on one folder; decide who owns which files), or the last session here ended
  with no handover written during it (the hard-interrupt case above: close
  it first), or the latest handover records no decisions (its decisions
  section is missing or still the placeholder; write `None.` when there
  were none), or what `loci check` finds due for review: crystals past
  `valid_until`, stale anchors, name clashes, entry files over budget,
  staged proposals waiting. That
  line speaks when the list changes, or weekly while it stands. What gets
  promoted, extended or composted is still your call. And, after five
  sessions since the last synthesis file, that a proposals-only synthesis
  pass is due: read the recent sessions together, propose links, apply
  nothing without a yes. Save the proposals as
  `synthesis/YYYY-MM-DD-synthesis.md`: that file resets the count.
- **Before compaction:** what the session learned is about to survive only as
  a summary. In Claude Code the hook steers that summary instead: it asks it to
  end with a "For the workfolder" list of format-2 lines worth keeping. On the
  start right after, the agent is asked to append that list to
  `.staged/<date>.md` as proposals. Accept each into a room file or delete it;
  `loci check` names a staged file until you do (`staged.waiting`), and `loci
  recall` never reads `.staged/`.
- **Before a file tool writes (`gate`):** if the write would change your entry
  file, the local map, an anchor or a ◆ crystal, raise a crystal's tier, or
  set, change or remove a crystal's `author:`, the host asks you first. It only ever asks; it never lets anything through that
  your host would not, and it covers the file tools, not the shell. A
  workfolder made by `loci new` also lists the soul and each room's entry
  file, so an update there asks you too. The list is in your entry file's
  frontmatter; add files of your own, paths from the workfolder root (`*` within a folder, `**` across folders):

  ```yaml
  ---
  gated:
    - people/*.md
    - contracts/**
  ---
  ```

  The list only adds: it cannot quiet one of the kinds above. `loci check`
  warns about a pattern the gate cannot read (`gated.pattern`).

It never writes the workfolder, never runs a close and never retires anything.
Outside a workfolder it stays silent. For Claude Code, add this under `"hooks"`
in `~/.claude/settings.json` yourself; nothing installs it for you:

```json
"SessionStart": [{"hooks": [{"type": "command", "command": "loci hook start --host claude-code"}]}],
"PreCompact":   [{"hooks": [{"type": "command", "command": "loci hook compact --host claude-code"}]}],
"SessionEnd":   [{"hooks": [{"type": "command", "command": "loci hook end"}]}],
"PreToolUse":   [{"matcher": "Write|Edit|MultiEdit", "hooks": [{"type": "command", "command": "loci hook gate --host claude-code"}]}]
```

Run `echo '{}' | loci hook start` once from inside your workfolder to check it
works. Leave out any line you do not want. To stop it, delete the entries.

---

## See also

- `PALACE-METHODOLOGY.md`: the memory lifecycle this discipline feeds
