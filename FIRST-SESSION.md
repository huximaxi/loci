# Your First Session: A Quickstart Card

---

> **Never set up a workfolder before?** Run the first session one of two ways, both the same naming
> ceremony: paste the block in `templates/first-session-protocol.md` into a workfolder that holds
> the loci kit (handed to you, or downloaded yourself; the agent downloads nothing), or point
> an agent that can read this repo at `AGENT-SETUP.md`. This card is the everyday opener for the
> sessions after that. A few file names keep the old word (`PALACE.md` is the
> marker); the prose word is "workfolder".

---

## Before you start

**If you ran agent setup** (i.e. you told your agent to read this repo and run the setup): your files are already written. Skip straight to "How to start a session" below.

**If you're setting up manually**: make sure you've filled in at minimum:
- ✅ `templates/CLAUDE-master.md` → filled in and saved as `PALACE.md` (the primary file), with a two-line pointer beside it in [your agent's entry file](SETUP-GUIDE.md#your-agents-entry-file) (`CLAUDE.md` or `AGENTS.md`)
- ✅ `templates/SOUL.md` → saved as `soul/SOUL.md`
- ✅ At least one room file → `rooms/[room-name]/AGENTS.md` (`loci new` starts you in `rooms/main-hall/`)

You start with one companion. When a recurring kind of work wants a different posture, add a role: a second soul file with its own job, one at a time (the roster section of `templates/CLAUDE-master.md` says how).

See `SETUP-GUIDE.md` for the full walkthrough, or `AGENT-SETUP.md` to have your agent do it for you.

---

## How to start a session

**In an app that does not read an entry file**, open a new conversation and paste this, replacing the bracketed parts:

---

> Read `PALACE.md` to understand who you are and how we work.
> Then read `soul/SOUL.md` for your character and any prior history.
> Then read the room file in `rooms/[ROOM NAME]/` for this session's context.
>
> When you're ready: wake up as [YOUR_AI_NAME], state the room we're in, and ask me for the 2-line state summary.

---

That's it. Your agent will read the files, introduce itself in character, and ask you where things were left off.

**In an agent that reads an entry file** ([which file](SETUP-GUIDE.md#your-agents-entry-file)), open it in your workfolder (in Claude Code, run `claude` there). Your pointer is read automatically and sends your agent to `PALACE.md`, so there is nothing to paste. Say the wake-up line: *"Wake up [YOUR_AI_NAME]. We're in [ROOM NAME] today."*

If it's session 1 and there's no history, just say: *"First session, no prior state."* Then tell it what you want to work on.

---

## How to end a session

When you're done working, say:

> "Write the session delta."

Your agent will write a structured handover to `soul/handovers/YYYY-MM-DD.md`: what was done, decisions made, what's next.

Next session, that file will be the bridge.

---

## Useful things to say during a session

| Say this | What happens |
|---|---|
| `"Write the delta"` | Your agent writes the session handover |
| `"Add this as a crystal"` | Your agent writes the fact down: at the tier you give it, or ◇ (a guess) when it is the agent's own conclusion |
| `"We're switching rooms"` | Your agent loads the new room context |
| `"Plan mode"` | Your agent stops and writes a plan before acting |
| `"KISS it"` | Your agent backs up and finds a simpler solution |
| `"Update the tracker"` | Your agent updates tracker.json with current status |
| `"What's open?"` | Your agent surfaces open blockers and next actions |

---

## If something feels off

- **Your agent is being too wordy:** Say "shorter, match my pace"
- **Your agent made an error:** Say "that's wrong, [here's what's right]. Remember this."
- **Your agent is over-explaining:** Say "skip the preamble, just do it"
- **You want to adjust the setup:** Edit `PALACE.md` directly. It's just a text file

---

## Growing the workfolder over time

After 3–5 sessions, you'll start to notice:
- The deltas building up in `soul/handovers/`: a real history
- The crystals getting richer: your agent knows more about your world
- The AI feeling more like a collaborator and less like a fresh tool

That's when it starts to feel real. Give it those sessions.

---

*Good luck. You're going to build something good together.*

*Loci · [loci.garden](https://loci.garden)*
