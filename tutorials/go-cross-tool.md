# Go cross-tool

Your workfolder is plain text, so it already travels. loci reads memory across tools without
anyone federating up to a server. Portability, not centralisation, is the point.

Uses: `templates/output-primitive.md`, `templates/friends/friend-template.md`,
`templates/obsidian-mindmap-starter.md`, `templates/eval-framework.md`,
`templates/entanglement-template.md`

## Steps

1. Move freely. The loci CLI finds a workfolder by `PALACE.md` at its root, and a room by a
   `CLAUDE.md` or `AGENTS.md` inside it, so a folder another agent already uses becomes a
   workfolder with one added file. (Through 2.x a root `CLAUDE.md` or `AGENTS.md` alone still
   counts, with a `loci check` note.) It does not read `.cursor/rules`
   or `.windsurfrules`. Memory you bring in from elsewhere is read as data first, never
   trusted by construction (see `set-a-gate.md`).
2. Switch clients without moving anything: any file-aware AI reads the same workfolder.
   If the new agent reads a different entry file, give it a one-line hand-off to `AGENTS.md`
   (Claude Code: `@AGENTS.md` in `CLAUDE.md`; [which file](../SETUP-GUIDE.md#your-agents-entry-file)).
   The workfolder stays on your machine. Each AI sends what it reads to its own provider,
   unless it runs locally.
3. Export a session as a typed artifact (`output-primitive.md`): for example a
   git-log-incident, a session arc rendered as an annotated commit log you can archive.
4. Add a friend (`friends/friend-template.md`): a colleague door for another workfolder or
   person, opened on your terms.
5. Optional, the evolution half: run the `eval-framework` to measure how you and your AI
   work together over time, and log resonance peaks and recurring patterns with the
   entanglement template.

## You are done when

You can move between tools without losing your workfolder, and any memory arriving from outside
enters only after it clears quarantine.

## Next

`set-a-gate.md` (the quarantine rule that makes this safe) · `close-and-reopen.md` (carry
context across the move).

---

*loci · [loci.garden](https://loci.garden)*
