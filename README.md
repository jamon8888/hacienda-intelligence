# Hacienda Intelligence

Hacienda Intelligence is the context and communication layer for coding agents. One
local server maps a repository's code, documents and git history, and gives agents a
shared channel to coordinate — so they answer from structure and search instead of
re-reading files.

## Current release: v0.40.1

[Download v0.40.1](https://github.com/jamon8888/hacienda-intelligence/releases/tag/v0.40.1) ·
[Repository](https://github.com/jamon8888/hacienda-intelligence) ·
[Documentation](https://github.com/jamon8888/hacienda-intelligence/tree/main/docs)

Published from `main`. This is the latest non-prerelease release; all release
candidates and drafts were removed. The tag points at the verified build.

### Assets shipped

- CLI binaries: macOS (arm64, x86_64, Universal), Linux (x86_64, aarch64), Windows (x86_64).
- Three profiles: `full` (code, git, documents, memory, web, comms, shells),
  `hacienda` (documents, memory, code-search, NER, comms) and `hacienda-legal`
  (documents, memory, vault, NER, GraphRAG).
- Installers: Windows `setup.exe`, macOS `.dmg` (both profiles).
- `basemind_0.40.1_checksums.txt` — verify any asset with SHA-256 before use.

## Platform overview

Hacienda Intelligence turns any repository into a navigable, searchable, graphable,
and collaboratively queryable knowledge base for coding agents. Capabilities are
exposed through both a CLI (`basemind`) and an MCP server (`basemind serve`), with
build-time feature profiles selecting which capability families are compiled in:

| Build profile | What it includes | What it withholds |
| --- | --- | --- |
| `full` | Code navigation, git intelligence, documents/memory, semantic code search, web crawl, agent coordination (comms/workspace/shells), comms broker, and Candle NER. | Nothing from the base surface; GraphRAG only in `hacienda-legal`. |
| `hacienda` | Documents, memory, code-search, Candle NER and agent-comms broker for gateway integration. | Git remains available; code/web profiles present but trimmed. |
| `hacienda-legal` | Confidential professional profile: documents with redaction + vault rehydration, memory, Candle NER and GraphRAG. | **No code tools** (MCP `code` and CLI `code`), no comms broker/transport, no crawl/web, no shells, no code-intel. Serves directly over stdio without the daemon. |

The complete positive and negative capability sets for each profile are asserted by
`tests/hacienda_legal_smoke.rs`, `tests/profile_contract.rs` and `tests/cli_parity/`,
which check the MCP/CLI bijection for whichever profile is built.

## Legal Profile Scaffolding

To initialize a legal profile (for confidential professional deployments):

```bash
basemind init --profile legal --yes
```

This will:

- Create a `basemind.toml` scaffold with NER enabled by default
- Set `embed = true` for semantic document search
- Configure `extraction_timeout_secs = 900` for 80-page scanned documents
- Set `phase_budget_secs = 1800` for bounded document scan processing
- Enable `max_concurrent_documents = 1` for resource frugality
- Set `keep_models_warm = false` and `onnx_provider = "cpu"` for Intel macOS resource management
- Configure legal-specific NER categories and custom labels (optional — must be added manually in `basemind.toml`; see `examples/basemind-hacienda-legal.toml` for examples)
- Include legal-specific document patterns like `scans/**` and `contrats/**`

This profile enforces TOML defaults for document processing: NER always-on, embeddings always-on, a 900-second extraction timeout for 80-page scanned documents, a 1800-second phase budget, single-document concurrency, and CPU ONNX provider.

The stated capability boundary — document redaction, vault rehydration, NER, GraphRAG, withholding of code navigation and web crawling — is determined by the build profile (`hacienda-legal` or `legal` alias), not by `init --profile legal` alone. `basemind init --profile legal` only selects these TOML defaults; compiling in or removing code/web tooling requires the corresponding build-time feature profile.

## What Hacienda Intelligence provides

### Documents & memory

The document tier is the platform's default destination for prose and data files
(Markdown, JSON, YAML, TOML, XML, config, diff, gitignore/gitattributes, fluent,
PDF/Office/HTML/email, images) — these route away from the code map and into the
document tier automatically.

- **Ingestion** — extraction, OCR, layout processing, chunking, headings, optional
  keywords/entities/summary and code links. When a document's dictionary filter
  reports no valid-word signal, the whole document retries through plain-text OCR
  within the remaining per-document budget.
- **Retrieval** — exact match, keyword/FTS, facet and optional vector lanes, fused
  and re-ranked; lexical retrieval needs no vectors.
- **Agent memory** — durable shared/private put/get/list/search/delete with audit and
  stale-entry handling; governance mining produces accept/reject proposals rather
  than silently accepting notes.
- **Web ingestion** — `scrape`, `crawl`, `map` pull URL content into document
  retrieval, with private-host policy enforced at the boundary.

### Privacy, redaction & vault

- `redact_text` (MCP) / `redact` (CLI) — pattern/custom-term redaction, pseudonyms,
  PII labels and optional NER; versioned profiles (`full@1`, `legal-fr@1`,
  `legal-fr@2`) and `require_ner` enforcement.
- `vault` — encrypt/decrypt/find/forget/inspect map rehydration in memory; caller owns
  blob persistence and passphrases.
- Protected workspaces (`safe/`) — tool, shared-memory and ordinary-resource
  restrictions with safe-mirror resource serving.

### Agent coordination & shells

- **Agents** (`agents` domain) — identity registration, scoped thread lifecycle,
  posts with idempotency keys, front-matter inbox/history, acknowledgements, waits,
  retention and health.
- **Workspace** (`workspace` domain) — worktree, branch and claim coordination via the
  daemon-side registry.
- **Shells** (`shell` domain) — detached shell sessions: spawn/send/capture/kill/list/
  broadcast with retained output and optional visual attach.

### Admin, context economy & evaluation

- **Admin** — status, repo, rescan, cache stats/gc/clear, telemetry, compress, delta,
  checkpoint, waste.
- **Context economy** — text compression, delta edits, checkpoints, token counting and
  savings telemetry (real token counting needs the `tokenizer` feature).
- **Evaluation** — `admin eval` scores retrieval quality and token savings against
  JSONL task files.

## Code navigation (optional)

Code navigation is compiled in by default but is not required: the `hacienda-legal`
profile deliberately ships **without** any code tooling (no MCP `code`, no CLI `code`
group).

`code` modes: `outline`, `symbols`, `grep`, `files`, `find`, `definition`,
`references`, `callers`, `implementations`, `dependents`, `expand`, `semantic`,
and `chunk`.

- **Outline, symbols, grep, files, find** — structural navigation over the code map:
  per-file outlines, symbol search, content and symbol queries, file discovery.
- **References, callers, implementations, dependents, expand** — name-based call and
  dependency sweeps; the optional precise-resolution tier (`code-intel-js` via oxc for
  JS/TS, `code-intel-stack` for Python/Java) annotates hits with `resolved: true|false`
  and reports `resolved_total`. (`resolved`/`resolved_total` are `callers` response
  fields; `references` itself is name-only.)
- **Definition** — resolves a `path:line:column` position to its definition, following
  import hops across files.
- **Semantic search (`semantic`, `chunk`)** — vector, BM25 and exact lanes, fused
  and re-ranked; `chunk` fetches source of a semantic match.

`graph` modes: `calls`, `neighbors`, `path`, `subgraph`, `communities`, `map`,
`export`, `display`, `open`; plus `entities` and `rag` in `hacienda-legal`. Export
via JSON/DOT/Mermaid/GraphML/Cypher/HTML/SVG renderers.

### Git intelligence

`git` modes: `status`, `recent`, `touching`, `by_path`, `churn`, `diff`,
`diff_outline`, `blame`, `blame_symbol`, `symbol_history`, `search`, `show`.

- **MCP modes** (underscore syntax): `by_path`, `diff_outline`, `blame_symbol`,
  `symbol_history` — used via the `git` MCP tool.
- **CLI subcommands** (hyphen syntax): `by-path`, `diff-outline`,
  `blame-symbol`, `symbol-history` — used via `basemind git`.
- **Shared modes**: `status`, `recent`, `touching`, `churn`, `diff`, `search`, `show`
  are available in both MCP and CLI.
- Status, history walks, path-focused queries, churn, textual/structural diff, line
  and symbol blame, commit search (live index or precomputed `git-history` index).

## Install and start

Download an archive from the
[release page](https://github.com/jamon8888/hacienda-intelligence/releases/tag/v0.40.1)
for your OS and CPU, unpack it and put `basemind` on your `PATH`. The plugin
installers for Claude Code, Codex and the other harnesses are described in the
[installation docs](https://github.com/jamon8888/hacienda-intelligence/tree/main/docs).

From a repository root:

```sh
basemind init          # write basemind.toml and select capabilities
basemind scan          # build the index
basemind code symbols parseQuery
basemind code references processFile
basemind git blame src/main.rs
basemind docs search "docket 2024-123"   # search indexed documents (PDF/Office/email/…)
```

For MCP clients, register the stdio server:

```json
{
  "mcpServers": {
    "basemind": { "command": "basemind", "args": ["serve"] }
  }
}
```

Set `BASEMIND_BIN=/path/to/basemind` to make the plugin launcher use a local build.

## Configuration and references

- Repository config: `basemind.toml` at the repo root; generated scaffold via `basemind init`.
- Full schema: `schema/basemind-config-v1.schema.json`.
- Architecture: `docs/ARCHITECTURE.md`.
- Development and feature gates: `docs/agents/README.md`, `docs/agents/features.md`.
- Release runbook: `docs/agents/release.md`.

## License

MIT — see [LICENSE](LICENSE).
