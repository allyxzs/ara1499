# ARA 1499 · Central Space Hub

[English](README.md) · **Português** · [Español](README.es.md)

![ARA 1499 Central Space Hub demonstração](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1499 logo" width="96" align="left">

**O anel orbital da família 14xx: os 99 agentes do espaço, pesquisáveis num hub local.**

O ARA 1499 é o hub da família ARA 14xx (Espaço, Céu & Fronteiras). Ele cataloga os 99 agentes ara1400–ara1498 — número, nome, função, linguagem e porta local de cada um — com busca ao vivo, filtros por linguagem (Go 25, TypeScript 25, Python 25, Rust 24) e link para cada repositório em github.com/allyxzs. O herói é um anel orbital: 99 pontos, um por agente, coloridos por linguagem e clicáveis. O próprio hub não faz parte dos 99 que cataloga. Rust, só biblioteca padrão, zero crates, totalmente local.

<br clear="left">

![Interface web](assets/print.png)

## O que faz

- **Catálogo completo** — exatamente 99 agentes, ara1400–ara1498 sem buracos, cada um com nome, função, linguagem, porta (número × 10) e link do repositório.
- **Busca + filtro** — por número, nome ou texto da função, combinado com filtro de linguagem, na página, no CLI e na API JSON.
- **UI de anel orbital** — 99 pontos clicáveis coloridos por linguagem, contadores grandes, grade de cartões; estilo escuro premium com vidro.
- **Contas que fecham** — totais por linguagem verificados por testes (25/25/25/24 = 99).
- **Interface trilíngue** — página completa EN/PT/ES, inglês padrão, preferência salva; READMEs nos três idiomas. Nomes/funções dos agentes ficam como registrados no plano da família.

## Exemplo (demo determinística)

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

## Gráfico

![Gráfico gerado](assets/grafico.svg)

## Como rodar

```sh
./bin/ara1499 demo
./bin/ara1499 catalog exemplo/busca.json
./bin/ara1499 catalog moon --lang Go
./bin/ara1499 grafico assets/grafico.svg
./bin/ara1499 serve   # http://127.0.0.1:14990
```

Requer toolchain Rust (cargo). `./bin/ara1499` compila na primeira execução se preciso. Sem crates externas.

## API JSON local

| Route | Descrição |
|---|---|
| `GET /` | Página trilíngue do hub com anel orbital |
| `GET /api/health` | Verificação de saúde |
| `GET /api/demo` | Resumo do catálogo (total, faixa, por linguagem) |
| `GET /api/catalog` | Os 99 agentes em JSON |
| `GET /api/search?q=moon&lang=Go` | Busca filtrada em JSON |

## Testes

```sh
make check   # cargo test + deterministic chart diff + demo + example
```

Cobre a faixa exata de 99 agentes sem buracos, contagens por linguagem, busca/filtro, gráfico determinístico, os três dicionários i18n (chaves idênticas), links entre READMEs e os endpoints HTTP.

## Privacidade

Tudo roda na sua máquina. O servidor escuta só em `127.0.0.1`, sem conta, sem telemetria, sem CDN e sem chamadas de rede externa. Seus dados nunca saem do computador.

## Limites honestos

O catálogo é um retrato do registro da família (nome/função/linguagem/porta como registrados para ara1400–ara1498); ele não verifica o estado ao vivo dos repositórios e não faz chamadas de rede. Se um agente for renomeado depois, o hub precisa ser regenerado a partir do registro.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
