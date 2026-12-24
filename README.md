# loci

```
◇  ◈  ◆  ◈  ◇  ◈  ◆  ◈  ◇  ◈  ◆  ◈  ◇
┃  ╔═══════╦═══════╦═══════╦═══════╗  ┃
┃  ║  │    ║  ┌─┐  ║  ┌──  ║  ───  ║  ┃
┃  ║  │    ║  │ │  ║  │    ║   │   ║  ┃
┃  ║  │    ║  │ │  ║  │    ║   │   ║  ┃
┃  ║  └──  ║  └─┘  ║  └──  ║  ───  ║  ┃
┃  ╚═══════╩═══════╩═══════╩═══════╝  ┃
◇  ◈  ◆  ◈  ◇  ◈  ◆  ◈  ◇  ◈  ◆  ◈  ◇
```

**A flexible, private & local AI topology schema, in one folder on your machine.**

loci is a kit of plain-text templates any file-aware AI can run. Your AI reads them at the
start of every session, so what you settle once stays settled, in files you can read, move
or delete. No cloud, no accounts, no lock-in.

## Start

1. Make a workfolder: copy [`templates/`](templates/) into a folder of your own, or run
   `loci new ~/my-workfolder` if you have the [CLI](loci-cli/).
2. Point your AI at the workfolder's `PALACE.md`.
3. Follow [FIRST-SESSION.md](FIRST-SESSION.md).

You start with one companion, a main hall and a quiet garden. Rooms and roles come later,
when the work asks for them. Full walkthrough: [SETUP-GUIDE.md](SETUP-GUIDE.md). Letting an
agent set you up: [AGENT-SETUP.md](AGENT-SETUP.md).

## What is in the folder

- **Crystals:** what you know, in tiers (◇ ◈ ◆) you promote, expire and prune.
- **Rooms:** one area of work each, loaded when you enter it.
- **Soul and handovers:** who your companion is, and where the last session left off.
- **Garden:** ideas worth growing, one per file.
- **A gate:** a rule in `PALACE.md`: your agent asks before anything ships, sends or deletes
  outside the folder. The optional `loci hook gate` adds a check for some file writes.

loci itself sends nothing anywhere. Your AI sees what it reads, so pick a local model when
nothing may leave.

Optional extras (more skills, roles, audits, scheduled passes, links to other tools) live apart, in `loci-suite`.
Nothing here needs them.

The full map is [`features/features.yaml`](features/features.yaml); the walkthroughs are in
[`tutorials/`](tutorials/).

## The CLI (optional)

[`loci-cli/`](loci-cli/) is a small Rust binary that reads your workfolder: `loci status`,
`loci check`, `loci recall` and more. It mostly reads (`new` and `init` write, and the opt-in
hooks and `wal record` log under `~/.loci/`), never starts an agent, and makes no network calls.
[Releases](https://github.com/huximaxi/loci/releases) carry a macOS arm64 binary; elsewhere you
build it. See [loci-cli/README.md](loci-cli/README.md).

The CLI, the kit and the methodology share one version line (2.7.0, format 2). Changes:
[CHANGELOG.md](CHANGELOG.md) · method: [PALACE-METHODOLOGY.md](PALACE-METHODOLOGY.md).

## Contribute

To change loci itself, see [CONTRIBUTING.md](CONTRIBUTING.md).

MIT · © 2026 themapisnory OÜ · [loci.garden](https://loci.garden)
