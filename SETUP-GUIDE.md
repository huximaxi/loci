# Your AI Collaborator: Setup Guide
**A blueprint for building a lasting working relationship with your AI**

*Loci · a local AI topology · [loci.garden](https://loci.garden)*

---

## What is this?

This folder contains everything you need to turn your agent from a generic assistant into a real collaborator: one that knows who you are, remembers what you've worked on, and develops a consistent character over time.

It takes about 30 to 60 minutes to set up. After that, every session is sharper, faster and more useful, because your agent already understands your world.

---

## The big idea: the workfolder

Think of your working relationship with your AI like a building.

- **The workfolder** is your whole setup: your files, your context, your history. It starts at one file, `PALACE.md`, and everything else nests below it.
- **Rooms** are different areas of work (e.g. "Writing Room", "Work Room", "Ideas Room").
- **Your AI** is a named collaborator who lives inside the workfolder: not a generic assistant, but someone with a character, opinions, and memory of your work.

The workfolder lives on your computer. Your agent reads it at the start of each session and picks up right where you left off. `PALACE.md` keeps its name from the method of loci, the memory palace this project is named after.

---

## The core files

| File | What it is | How often you touch it |
|---|---|---|
| `PALACE.md` | The marker and the primary file: who your AI is, who you are, how you work. AI-agnostic, so it carries across tools | Set up once, update occasionally |
| Entry file (`AGENTS.md`) | A two-line pointer to `PALACE.md`, in the file your agent reads first ([which one](#your-agents-entry-file)) | Set up once |
| `soul/SOUL.md` | Your AI's character file, grows over sessions | Your agent updates it; you read it |
| `soul/handovers/YYYY-MM-DD.md` | Session memory: what happened, decisions made, what's next | Your agent writes these at the end of sessions |
| `rooms/[room]/AGENTS.md` | The room file: what your agent should know for this area of work | Set up once per room |
| `tracker.json` | Simple project tracker: what tracks are active, what's blocked | Your agent updates; you review |

### Your agent's entry file

Each agent reads one file at the root of the folder it opens. Your two-line pointer lives in
`AGENTS.md`; an agent that reads a different file gets a one-line hand-off to it.

| Agent | Entry file |
|---|---|
| Codex, opencode, Goose | `AGENTS.md` (the pointer) |
| Claude Code | `CLAUDE.md`, one line: `@AGENTS.md` |
| Cursor | `.cursor/rules` (documented only; the loci CLI does not read it) |

What the loci CLI recognises:

- **A workfolder** is a folder with `PALACE.md` at its root and at least one room.
- **A room** is a folder holding an `AGENTS.md` (the room file; a `CLAUDE.md` still counts). A room may hold both: the CLI reads both, and a link from one to the other (`ln -s CLAUDE.md AGENTS.md`) is read once.
- **`loci new`** writes `PALACE.md`, the `AGENTS.md` pointer, a one-line `CLAUDE.md` (`@AGENTS.md`), a first room (`rooms/main-hall/AGENTS.md`), a quiet `garden/` holding only its README, `soul/`, `skills/`, `tracker.json` a `.staged/` folder holding only its README, and `.loci/kit.json`, a stamp of what it wrote (version and a hash per file) so a later update can tell your changes from the kit's. It never overwrites an existing `CLAUDE.md` or `AGENTS.md`.
- **An older workfolder** marked only by `WORKFOLDER.md`, `CLAUDE.md` or `AGENTS.md` still works through 2.x, and `loci check` says so (`marker.legacy`). Rename `WORKFOLDER.md` to `PALACE.md`; for `CLAUDE.md` or `AGENTS.md`, move the contents into a new `PALACE.md` and leave `CLAUDE.md` as the one line `@PALACE.md` (or `AGENTS.md` as a short pointer). From 3.0, only `PALACE.md` marks a workfolder.

---

## Step 1: Copy the templates

**CLI or by hand.** If you have the loci CLI, run `loci new <folder>` on an empty folder: it writes
the starter files, the Step 5 pointer included, so skip to Step 2 and fill in its `PALACE.md` and
`soul/SOUL.md` instead of copying the templates. Without the CLI, set up by hand from here.

In the `templates/` folder you'll find ready-to-fill versions of all these files:

```
templates/
  CLAUDE-master.md       ← fill this in first, then save it as PALACE.md
  SOUL.md                ← fill in the basics; your agent grows this over time
  room-template.md       ← copy once per room you want
  tracker.json           ← copy and edit for your projects
  handover-template.md   ← your agent uses this automatically
```

Start with `CLAUDE-master.md`. It's the most important file and takes 10 to 15 minutes. You fill it
in and save it as your `PALACE.md`; the short entry-file pointer comes in Step 5.

**What to ignore on day one.** The `templates/` folder holds more than these five, including guides for crystals, the garden, retrieval, and scheduled tasks, plus two optional shelves, `roles/` (filled role templates) and `skills/` (portable disciplines), and more besides. None of it is required. Start with the five above; the rest is there when you want it.

---

## Step 2: Fill in the master, save it as PALACE.md

This becomes `PALACE.md`, read at the start of every session by any file-aware AI. It answers:

- Who is this AI? (you'll name it)
- Who are you? (a few key facts about you and your work)
- What are the rooms? (your work areas)
- How should your AI behave?
- What are your core values and preferences?

Look for every `[PLACEHOLDER]` in the file and replace it with something real. The more honest and specific you are, the better your agent will work with you.

**Tip:** You don't have to fill everything in perfectly on day one. Start simple and build up.

---

## Step 3: Name your AI

Pick a name. It doesn't have to be elaborate; it just helps a lot. A name gives your collaborator an identity that persists across sessions.

The name can be:
- Something evocative (Sage, Atlas, Echo, Sable...)
- Something practical (Remy, Scout, Wren...)
- Something personal to you

Once you name it, put the name in `PALACE.md` and `SOUL.md`. Your agent will use that name and build on it.

---

## Step 4: Set up your rooms

A "room" is just a focus area with its own context file. You might have:

- 🖥️ **Work Room:** your day job, projects at work
- ✍️ **Writing Room:** writing, research, essays
- 🥚 **Ideas Room:** half-baked thoughts, R&D, seeds to water
- 🎨 **Creative Room:** art, design, music, film
- 📚 **Learning Room:** courses, books, things you're studying

You don't need more than 2 or 3 to start. Copy `room-template.md` into `rooms/[room-name]/` as the room file (`AGENTS.md`) for each one and fill in the basics.

---

## Step 5: Start your first session

First, create the pointer: `AGENTS.md` beside your `PALACE.md`, two lines, so your agent loads it
automatically and is sent to the primary file (Claude Code: also add a `CLAUDE.md` holding the one
line `@AGENTS.md`; see [the table](#your-agents-entry-file)):

```
Read PALACE.md first. Then soul/SOUL.md if it exists. Then the newest file in soul/handovers/.
Then the room we are in.
```

When you open your agent in the workfolder, the pointer sends it to `PALACE.md`. If your agent does not read an entry file, point it at `PALACE.md` (or paste its contents). Then say:

> "Wake up [your AI's name]. We're in [Room Name] today."

Your agent will:
1. State which room it's in
2. Ask for a 2-line summary of where things were left off
3. Start working

At the end of a session, ask your agent to write a handover:

> "Write the session delta."

Your agent will save a `soul/handovers/YYYY-MM-DD.md` with what was done, decisions made, and the exact first move for next time.

**One more switch, outside the folder.** Turn off your AI provider's own memory ("memory", "saved memories", "reference chat history" or similar in its settings). Otherwise the tool keeps a second, hidden memory of you that you cannot read or prune. [Keep your memory yours](tutorials/keep-your-memory-yours.md) walks through it.

---

## What makes this work

**Crystals:** Established facts your agent should never re-derive. Once you've told your agent something important and true, it gets stored as a crystal, one line with a tier mark (◆ confirmed, ◈ contextual, ◇ exploratory). Next session, it's just there. A line marked `subtype: view` is someone's opinion, kept apart from fact. [Your first crystal](tutorials/your-first-crystal.md) shows the shape.

**The soul file:** Your AI's character file. It captures how your AI thinks, what it's learned about working with you, and what it cares about. This is what makes sessions feel continuous even though your agent technically starts fresh each time.

**Session handovers:** The bridge between sessions. Your agent writes a structured summary at the end of each session. Next time, it reads that and picks up from exactly the right place.

**Rooms:** Different contexts, different modes. Working in "Ideas Room" feels different from "Work Room" because the context is different. Your agent adapts.

**The gate:** Your agent asks before anything ships, sends, publishes or deletes outside the folder. That is a rule it follows, written in `PALACE.md`; the optional `loci hook gate` below adds a check for some file writes. Name it in `PALACE.md` (`loci new` leaves a `Gate:` line for it). [Set a gate](tutorials/set-a-gate.md) covers it.

---

## What to do on day one (realistic)

1. Read this guide fully (you're doing it now, good)
2. Fill in the master and save it as `PALACE.md`, then add the two-line entry-file pointer (takes 15 minutes)
3. Fill in `SOUL.md` basics (takes 5 minutes)
4. Set up 1 or 2 rooms (takes 10 minutes each)
5. Turn off your provider's memory
6. Have one session and ask your agent to write the first delta at the end

That's it. You're running.

---

## Optional: let the CLI keep watch

None of this is needed to start. Each piece is opt-in, runs locally, and never calls the network.

- **`loci check`** reads the workfolder and lists what needs your eye: crystals past their `valid_until` date, a stale anchor, two crystals with one name and different facts, an entry file grown past its budget, a legacy marker. It reads; it never edits.
- **`loci recall <words>`** finds where something was said, as quotes with a file and line. **`loci verify-cite`** checks that an answer's citations point at real lines.
- **Session hooks** (`loci hook start`, `compact`, `end`) nudge at the moments memory is lost: a session that ended without a handover, what `loci check` finds due, a compaction about to shrink the session to a summary. After a compaction, your agent is asked to write the summary's proposed lines into `.staged/`; you move each one you keep into a room file and delete the rest. The hooks never write your workfolder themselves. The snippet to add (and to delete) is in [`templates/skills/session-close.md`](templates/skills/session-close.md).
- **The governance gate** (`loci hook gate`, experimental) asks before your agent's file tools change the trusted core: `PALACE.md`, the local map, an anchor, a ◆ crystal, a crystal's tier or its `author`. `loci new` also lists the soul and each room's entry file; add or cut files under `gated:` in `PALACE.md`'s frontmatter. It covers the file tools, not the shell.
- **The receipt** (`loci hook read`, experimental) records when a workfolder file is read into a model's context: the model's class and host, the file's hash and size, never the path or the content. `loci audit` reads it back. The hook is in [`templates/hooks/claude-code/receipt.json`](templates/hooks/claude-code/receipt.json).

---

## Tips for working well with your AI

**Be specific.** "I'm working on a presentation for my team" is better than "I have a work thing." The more context, the better.

**Push back.** If your agent does something wrong or gives you a bad answer, say so directly. A good AI collaborator updates its model, not just its output.

**Use the rooms.** Don't do everything in one context. The rooms keep things clean.

**Let it write the deltas.** At the end of sessions, let your agent write the handover. Don't do it yourself. It knows what was important.

**Name your preferences early.** Do you prefer bullet points or prose? Terse or expansive? Tell your agent. It will adjust and remember.

**Talk to it like a colleague.** Not a search engine. Not a robot. A smart colleague who happens to have read everything and can execute very fast.

---

## A note on scheduled tasks

If you set up automated runs (morning check-ins, autodreams, etc.), two things matter:

**Dynamic paths.** Session IDs change on every run, so hardcoded paths break immediately. Your scheduled task prompts should locate workfolder files relative to the workfolder root rather than embedding a specific session or machine path: for example `find "$WORKFOLDER_ROOT" -maxdepth 3 -name "PALACE.md"`, where the root is the one place you name once (in your identity block, or the `LOCI_WORKFOLDER` environment variable if you use the CLI).

**SOUL.md first.** Your AI's SOUL.md must be included in every scheduled task prompt: it is what makes the output feel like your collaborator rather than a generic assistant. Read it before any state files.

---

## Folder structure (what you'll end up with)

```
my-workfolder/
  PALACE.md                    ← the marker and primary file, AI-agnostic (start here)
  AGENTS.md                    ← two-line pointer to PALACE.md
  CLAUDE.md                    ← one line, @AGENTS.md (for Claude Code)
  tracker.json                 ← project tracking
  soul/
    SOUL.md                    ← your AI's character
    handovers/
      2026-03-20.md            ← session memories build up here
  rooms/
    main-hall/
      AGENTS.md                ← where you start (the room file); add a room when a kind of work asks for one
  garden/                      ← ideas worth growing, one plant per file (quiet until you keep one)
  skills/                      ← session open and close, maintenance (loci new writes these)
  .staged/                     ← proposals waiting for your yes (only its README until a hook asks for one)
  _templates/                  ← the templates folder (keep for reference)
```

**If your agent set you up** (via `AGENT-SETUP.md`), the garden already holds what the interview found: a first crystal in `garden/` and a first plant in `garden/plants/`. You start with one companion; roles from `templates/roles/` join one at a time, when you ask. Same workfolder; nothing above changes.

---

## One last thing

The workfolder grows with you. It starts simple and gets richer over time. Don't try to build the perfect system before you start. Start working and let the system emerge from what you actually need.

The best version of your AI is the one that's been through a few dozen sessions with you and knows how you think.

Start there.

---

*Loci · a local AI topology · [loci.garden](https://loci.garden)*
*"A collaborator, not a tool."*
