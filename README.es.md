# ARA 1499 · Central Space Hub

[English](README.md) · [Português](README.pt-BR.md) · **Español**

![ARA 1499 Central Space Hub demostración](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1499 logo" width="96" align="left">

**El anillo orbital de la familia 14xx: los 99 agentes del espacio, buscables en un hub local.**

ARA 1499 es el hub de la familia ARA 14xx (Espacio, Cielo y Fronteras). Cataloga los 99 agentes ara1400–ara1498 — número, nombre, función, lenguaje y puerto local de cada uno — con búsqueda en vivo, filtros por lenguaje (Go 25, TypeScript 25, Python 25, Rust 24) y enlace a cada repositorio en github.com/allyxzs. El héroe es un anillo orbital: 99 puntos, uno por agente, coloreados por lenguaje y clicables. El propio hub no forma parte de los 99 que cataloga. Rust, solo biblioteca estándar, cero crates, totalmente local.

<br clear="left">

![Interfaz web](assets/print.png)

## Qué hace

- **Catálogo completo** — exactamente 99 agentes, ara1400–ara1498 sin huecos, cada uno con nombre, función, lenguaje, puerto (número × 10) y enlace al repositorio.
- **Búsqueda + filtro** — por número, nombre o texto de la función, combinado con filtro de lenguaje, en la página, la CLI y la API JSON.
- **UI de anillo orbital** — 99 puntos clicables coloreados por lenguaje, contadores grandes, cuadrícula de tarjetas; estilo oscuro premium con cristal.
- **Cuentas que cuadran** — totales por lenguaje verificados por pruebas (25/25/25/24 = 99).
- **Interfaz trilingüe** — página completa EN/PT/ES, inglés por defecto, preferencia guardada; README en los tres idiomas. Los nombres/funciones quedan como están registrados en el plan de la familia.

## Ejemplo (demo determinista)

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

![Gráfico generado](assets/grafico.svg)

## Cómo ejecutar

```sh
./bin/ara1499 demo
./bin/ara1499 catalog exemplo/busca.json
./bin/ara1499 catalog moon --lang Go
./bin/ara1499 grafico assets/grafico.svg
./bin/ara1499 serve   # http://127.0.0.1:14990
```

Requiere toolchain de Rust (cargo). `./bin/ara1499` compila en la primera ejecución si hace falta. Sin crates externas.

## API JSON local

| Route | Descripción |
|---|---|
| `GET /` | Página trilingüe del hub con anillo orbital |
| `GET /api/health` | Comprobación de salud |
| `GET /api/demo` | Resumen del catálogo (total, rango, por lenguaje) |
| `GET /api/catalog` | Los 99 agentes en JSON |
| `GET /api/search?q=moon&lang=Go` | Búsqueda filtrada en JSON |

## Pruebas

```sh
make check   # cargo test + deterministic chart diff + demo + example
```

Cubre el rango exacto de 99 agentes sin huecos, conteos por lenguaje, búsqueda/filtro, gráfico determinista, los tres diccionarios i18n (claves idénticas), enlaces entre README y los endpoints HTTP.

## Privacidad

Todo se ejecuta en tu máquina. El servidor escucha solo en `127.0.0.1`, sin cuenta, sin telemetría, sin CDN y sin llamadas de red externa. Tus datos nunca salen del ordenador.

## Límites honestos

El catálogo es una foto del registro de la familia (nombre/función/lenguaje/puerto como están registrados para ara1400–ara1498); no comprueba el estado en vivo de los repositorios ni hace llamadas de red. Si un agente se renombra después, el hub debe regenerarse desde el registro.

## Licencia

MIT © 2026 allyxzs. Consulta [LICENSE](LICENSE).
