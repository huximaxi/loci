# LOCAL_MAP: Workfolder Architecture Diagram
> Drawn by your agent · update when the structure changes

```
╔══════════════════════════════════════════════════════════════════════════════════════╗
║               [YOUR_AI_NAME] × [YOUR_NAME] · WORKFOLDER ARCHITECTURE               ║
║                    "[your first fruit · the line that landed]"                       ║
╚══════════════════════════════════════════════════════════════════════════════════════╝

┌─────────────────────────────────────────────────────────────────────────────────────┐
│  LAYER 0 · GLOBAL BEHAVIORAL LAYER  (stable · session-invariant)                    │
│                                                                                     │
│  ~/.claude/CLAUDE.md  (or wherever your global layer lives)                         │
│  ├── Identity + triggers                                                            │
│  ├── Persona roster + orchestration loop                                            │
│  ├── Default prompt wrapper                                                         │
│  ├── Thinking & effort principles                                                   │
│  ├── Voice & output standards                                                       │
│  ├── MCP / tool connections                                                         │
│  └── Workspace pointer → [project]/CLAUDE.md                                       │
│                                                                                     │
│  ⚠ Not version-controlled. Manually maintained. Behavioral constants only.         │
└─────────────────────────────────────────────────┬───────────────────────────────────┘
                                                  │ reads on session open
┌─────────────────────────────────────────────────▼───────────────────────────────────┐
│  LAYER 1 · PROJECT STATE LAYER  (living · updated by Process Adjustment Trigger)    │
│                                                                                     │
│  [project-root]/PALACE.md          ← primary state source of truth                 │
│  ├── Current focus + active themes                                                  │
│  ├── Context crystals                                                               │
│  ├── Room index                                                                     │
│  ├── People                                                                         │
│  ├── Active projects / tracks                                                       │
│  ├── Key files index                                                                │
│  ├── Pending blockers                                                               │
│  ├── Session protocol                                                               │
│  └── Garden (plant list)                                                            │
└─────────────────────────────────────────────────┬───────────────────────────────────┘
                                                  │ rooms branch from here
┌─────────────────────────────────────────────────▼───────────────────────────────────┐
│  LAYER 2 · WORKFOLDER ROOMS                                                         │
│                                                                                     │
│  [room-emoji] [Room Name]   rooms/[name]/CLAUDE.md   [what lives here]             │
│  [room-emoji] [Room Name]   rooms/[name]/CLAUDE.md   [what lives here]             │
│  [room-emoji] [Room Name]   rooms/[name]/CLAUDE.md   [what lives here]             │
│  ...                                                                                │
└─────────────────────────────────────────────────┬───────────────────────────────────┘
                                                  │
┌─────────────────────────────────────────────────▼───────────────────────────────────┐
│  LAYER 3 · KNOWLEDGE CORE  ([workfolder-name]/)                                     │
│                                                                                     │
│  [workfolder-name]/                                                                 │
│  ├── PALACE.md              Master workfolder prompt                                │
│  ├── LOCAL_MAP.md           ← THIS FILE                                             │
│  │                                                                                  │
│  ├── souls/                 Persona soul files                                      │
│  │   ├── [persona-1].md                                                             │
│  │   └── [persona-2].md                                                             │
│  │                                                                                  │
│  ├── [ai-name]/               AI working memory                                     │
│  │   ├── SOUL.md            Soul file                                               │
│  │   ├── handovers/         Session delta files                                    │
│  │   ├── skill-evals/       Bi-weekly co-intelligence evals                        │
│  │   └── garden/            Plant memory files                                      │
│  │                                                                                  │
│  └── skills/                Workfolder-native skill commands                        │
│      ├── SKILLS_INDEX.md    Registry                                                │
│      └── [skill-name]/      SKILL.md per skill                                     │
└─────────────────────────────────────────────────┬───────────────────────────────────┘
                                                  │
┌─────────────────────────────────────────────────▼───────────────────────────────────┐
│  LAYER 4 · CONNECTIONS  (external services / MCPs)                                  │
│                                                                                     │
│  [service]   [mcp-id / connection type]   [what it accesses]                       │
│  [service]   [mcp-id / connection type]   [what it accesses]                       │
└─────────────────────────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────────────────────────┐
│  PERSONA ROSTER  (optional · only if you have named sub-agent personas)             │
│                                                                                     │
│  [emoji] [Name]   [Domain]    soul: souls/[name].md    invoke when: [condition]    │
│  [emoji] [Name]   [Domain]    soul: souls/[name].md    invoke when: [condition]    │
│  *(leave blank if working solo)*                                                    │
└─────────────────────────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────────────────────────┐
│  HANDOVER CHAIN · reading order for session start                                   │
│                                                                                     │
│  1. Global CLAUDE.md (behavioral layer)                                             │
│  2. [project]/PALACE.md (project state)                                             │
│  3. [workfolder]/handovers/ → latest *.md                                          │
│  4. Room CLAUDE.md (if entering a specific room)                                    │
│  5. Soul file (if invoking a persona)                                               │
└─────────────────────────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────────────────────────┐
│  WORKFOLDER HEALTH  (updated by hand or agent)                                      │
│                                                                                     │
│  Last audit:      YYYY-MM-DD                                                        │
│  Active rooms:    N                                                                 │
│  Open blockers:   N (see [project]/PALACE.md → Pending)                            │
│  Next eval:       YYYY-MM-DD (~2 weeks)                                             │
└─────────────────────────────────────────────────────────────────────────────────────┘
```

---

## How to read this map

The workfolder is a **two-tier memory system**:

- **Local workfolder** (`rooms/` etc.) = dev-staging working memory. Where your AI thinks.
- **Knowledge core** (`[workfolder-name]/`) = soul files, skills, handovers, garden.
- **Global layer** (`~/.claude/CLAUDE.md`) = behavioral constants. Never holds state.

The architectural rule: **if it changes session to session, it belongs in Layer 1. If it describes how to behave, it belongs in Layer 0.** Mixing the two causes drift.

The handover chain is the critical reading path for session continuity. If context is lost, re-read layers 0→2 in order.

---

## Filling this in

Replace all `[PLACEHOLDERS]` with your actual:
- AI name + your name
- First fruit (the line or idea from your workfolder that landed and stuck)
- Room names, emojis, file paths
- Persona names and soul file paths
- External service connections
- Health metrics (fill in after the first check)

This file is generated once, then updated when the structure changes.

---

*Template by Loci · [loci.garden](https://loci.garden)*
