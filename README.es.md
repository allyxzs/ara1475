<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1475" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1475" width="120"></p>

# ARA 1475 — Explorador de Cúmulos Globulares

**Una bola densa de estrellas antiguas en tu escritorio: cúmulos globulares reales, su densidad y velocidad de escape — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1475/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1475 explora un catálogo integrado de 12 cúmulos globulares reales (Omega Centauri, 47 Tucanae, M13, M22, M5, M3, M92, M15, M2, M4, NGC 6397 y M30) con constelación, distancia, magnitud, diámetro angular, clase de concentración Shapley–Sawyer, radio de semiluz, masa y edad. A partir de eso calcula el diámetro lineal en pársecs, la densidad media dentro del radio de semiluz, una estimación de velocidad de escape `sqrt(2 G M / r_h)`, marca núcleos muy concentrados (clases I–III) y ordena/filtra por distancia, masa, densidad o velocidad de escape.

- Lienzo de bola densa de estrellas que se redibuja con la clase de concentración del cúmulo seleccionado
- Tarjetas de números grandes: distancia, masa, densidad, velocidad de escape, diámetro, radio de semiluz
- Píldoras de ordenación (distancia / masa / densidad / escape) y filtro de distancia máxima
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1475](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1475 demo
./bin/ara1475 explore exemplo/clusters.json
./bin/ara1475 grafico assets/grafico.svg
./bin/ara1475 serve   # http://127.0.0.1:14750
make check
```

## Demo determinista

```text
ARA 1475 — Globular Cluster Explorer (demo, 2026-12-18)
- M4               Scorpius          7.2 kly  mag  5.6  class IX   diam   16.9 pc  density     218 Msun/pc3  escape  15.0 km/s
- 47 Tucanae       Tucana           13.0 kly  mag  4.1  class III  diam   35.8 pc  density    2550 Msun/pc3  escape  43.4 km/s  [high concentration]
- Omega Centauri   Centaurus        15.8 kly  mag  3.7  class VIII diam   51.2 pc  density    1392 Msun/pc3  escape  70.1 km/s
12 clusters · nearest M4 · most massive Omega Centauri · densest M15 · mean age 12.0 Gyr
```

## Ejemplo de entrada

Mira [`exemplo/clusters.json`](exemplo/clusters.json): una lista `clusters` con `name`, `constellation`, `distance_kly`, `magnitude`, `diameter_arcmin`, `concentration` (romano I–XII o número), `half_light_pc`, `mass_msun` y `age_gyr`, más `sort`, `max_distance_kly` y `min_mass_msun` opcionales. Fecha de referencia fija 2026-12-18, totalmente sin conexión.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1475","porta":14750}` |
| GET | `/api/demo` | exploración determinista del catálogo |
| POST | `/api/explore` | explora `{"clusters":[...]}` con ordenación/filtros opcionales |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

Las pruebas cubren las magnitudes derivadas, clases de concentración, ordenación/filtros, análisis JSON, health/gráfico, paridad de claves trilingüe (EN/PT/ES) y los tres READMEs.

## Privacidad

Se ejecuta solo en `127.0.0.1:14750`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Los valores de catálogo son cifras publicadas aproximadas (distancia, masa, radio de semiluz y edad varían entre fuentes), y la densidad media y la velocidad de escape son estimaciones simplificadas a partir de la masa y el radio de semiluz — no son modelos dinámicos, e ignoran el colapso del núcleo, la segregación de masa y los debates sobre materia oscura. Para investigar, usa catálogos y literatura actuales.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
