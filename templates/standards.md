---
created: 2026-12-21
version: 0.1
type: guide
---

# Standards crosswalk

*Which outside standards core claims to meet, and the line that carries each claim.*

Claims sit beside their evidence. A row names the provision by its number and a short paraphrase (the standard's own wording is at its URL; the number is the reference), the core file that meets it, the exact line, and the fit. The provision is a fact about the standard. The fit is our reading (READ), never a certificate: loci is a memory kit, not an AI system, and these standards mostly bind the people who run one. A claim with no row is not made.

ETSI below is TS 104 223 V1.1.1 (2025-04): https://www.etsi.org/deliver/etsi_ts/104200_104299/104223/01.01.01_60/ts_104223v010101p.pdf

| Provision | Core file | Cited line | Fit (READ) |
|---|---|---|---|
| GDPR Art. 20, data in a structured, machine-readable format. https://gdpr-info.eu/art-20-gdpr/ | `README.md` | `in files you can read, move` | Spirit only: Art. 20 binds controllers, and loci holds no data elsewhere. |
| MyData Declaration 1.0, the individual as the point of integration. https://raw.githubusercontent.com/mydataglobal/declaration/master/1.0/EN/index.markdown | `README.md` | `in one folder on your machine` | Met by shape: one folder the person owns, many AIs read it. |
| W3C PROV-O, `wasRevisionOf`. https://www.w3.org/TR/prov-o/ | `templates/format-2.md` | `The crystal stays in place. History matters.` | `superseded_by` plays the revision link. No RDF is emitted. |
| W3C PROV-O, `wasInvalidatedBy`. https://www.w3.org/TR/prov-o/ | `templates/format-2.md` | `Marks a composted crystal.` | `retired` plays the invalidation. No RDF is emitted. |
| ETSI 5.1.4-1, human oversight | `loci-cli/CONTRACT.md` | `It only ever answers "ask", never "allow" or "deny".` | A mechanism for some writes (`loci hook gate`), a rule for the rest. |
| ETSI 5.4.2-1, log system and user actions | `loci-cli/CONTRACT.md` | `An empty receipt is not evidence that nothing left the device.` | Partial: an opt-in egress log and the gate's own lines, not every action. |
| ETSI 5.2.4-1.2, release hashes | `docs/RELEASING.md` | `` `SHA256SUMS`, signed with the maintainer key in `docs/allowed_signers`. `` | Met for release files. |
| ETSI 5.2.1-3.1, restore a known good state | `templates/memory-lifecycle.md` | `It is reversible, and it never happens without you asking for it.` | Met by plain files and reversible composting. |
| ETSI 5.5.1-2 (Principle 13) and GDPR Art. 17, secure deletion at end of life. https://gdpr-info.eu/art-17-gdpr/ | `templates/memory-lifecycle.md` | `## Making it truly gone` | A taught procedure the person runs. Nothing checks it. |
| ETSI 5.2.4-2.1, record the source and date of outside data | `templates/format-2.md` | `Where outside content came from.` | Partial: an optional key, with `occurred` and `mentioned` for the dates. |
| ETSI 5.2.4-1.1, retention time and review frequency | `templates/crystals-guide.md` | `**Review cadence:**` | Met in substance by `valid_until` plus one named default (loci's own interval; no number here comes from the standard). |

## Not claimed

No row, because the evidence is a secondary source or no core line carries it: OWASP ASI06 (item list read from a secondary summary), Google SAIF agent controls, AGENTS.md as a standard, the EU ALTAI list, and the AI Act scope sentence for personal use. Two decisions are open, not claims: gating new ◈ crystals by default (OWASP ASI06), and listing the soul and room entry files under `gated:` in the template marker (ETSI 5.2.4-3).

Watching, not adopting: the W3C AI Agent Memory Interoperability community group, https://www.w3.org/community/ai-agent-memory-interop/ (no report yet).

*Check a row: `grep -nF '<cited line>' <core file>`.*
