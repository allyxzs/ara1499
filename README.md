# ARA 1499 · Central Space Hub

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1499 Central Space Hub demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1499 logo" width="96" align="left">

**The orbital ring for family 14xx: all 99 space agents, searchable in one local hub.**

ARA 1499 is the hub of the ARA 14xx family (Space, Sky & Frontiers). It catalogs the 99 agents ara1400–ara1498 — number, name, function, language and local port for each — with live search, language filters (Go 25, TypeScript 25, Python 25, Rust 24) and a link to every repository at github.com/allyxzs. The hero is an orbital ring: 99 dots, one per agent, coloured by language and clickable. The hub itself is not part of the 99 it catalogs. Rust, standard library only, zero crates, fully local.

<br clear="left">

![Web interface](assets/print.png)

## What it does

- **Complete catalog** — exactly 99 agents, ara1400–ara1498 with no gaps, each with name, function, language, port (number × 10) and repository link.
- **Search + filter** — by number, name or function text, combined with a language filter, in the page, the CLI and the JSON API.
- **Orbital ring UI** — 99 clickable dots coloured by language, big counters, card grid; dark premium glass style.
- **Counts that add up** — per-language totals verified by tests (25/25/25/24 = 99).
- **Trilingual interface** — complete EN/PT/ES page, English by default, preference saved; READMEs in the three languages. Agent names/functions stay as registered in the family plan.

## Example (deterministic demo)

```text
ARA 1499 Central Space Hub - demo (family 14xx catalog)
catalog: 99 agents, ara1400-ara1498 (hub ara1499 not included)
  Go          25
  TypeScript  25
  Python      25
  Rust        24
first: ara1400 Observatório · Órbitas - registra e explica órbitas e passagens de satélites (Go, port 14000)
last:  ara1498 Search for Life Lab - biosignatures and search-for-life evidence lab (Python, port 14980)
search "moon": 4 agents
```

## Chart

![Generated chart](assets/grafico.svg)

## How to run

```sh
./bin/ara1499 demo
./bin/ara1499 catalog exemplo/busca.json
./bin/ara1499 catalog moon --lang Go
./bin/ara1499 grafico assets/grafico.svg
./bin/ara1499 serve   # http://127.0.0.1:14990
```

Requires a Rust toolchain (cargo). `./bin/ara1499` builds on first run if needed. No external crates.

## Local JSON API

| Route | Description |
|---|---|
| `GET /` | Trilingual hub page with orbital ring |
| `GET /api/health` | Health check |
| `GET /api/demo` | Catalog summary (count, range, by language) |
| `GET /api/catalog` | All 99 agents as JSON |
| `GET /api/search?q=moon&lang=Go` | Filtered search as JSON |

## Tests

```sh
make check   # cargo test + deterministic chart diff + demo + example
```

Covers the exact 99-agent range with no gaps, per-language counts, search/filter, deterministic chart, the three i18n dictionaries (identical keys), README cross-links and the HTTP endpoints.

## Privacy

Everything runs on your machine. The server binds only to `127.0.0.1`, there is no account, no telemetry, no CDN and no external network call. Your inputs never leave the computer.

## Honest limits

The catalog is a snapshot of the family registry (name/function/language/port as registered for ara1400–ara1498); it does not check live repository state and makes no network calls. If an agent is renamed later, the hub must be regenerated from the registry.

## License

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
