<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1475" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1475" width="120"></p>

# ARA 1475 — Explorador de Aglomerados Globulares

**Uma bola densa de estrelas antigas na sua mesa: aglomerados globulares reais, sua densidade e velocidade de escape — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1475/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1475 explora um catálogo embutido de 12 aglomerados globulares reais (Omega Centauri, 47 Tucanae, M13, M22, M5, M3, M92, M15, M2, M4, NGC 6397 e M30) com constelação, distância, magnitude, diâmetro angular, classe de concentração Shapley–Sawyer, raio de meia-luz, massa e idade. A partir disso calcula o diâmetro linear em parsecs, a densidade média dentro do raio de meia-luz, uma estimativa de velocidade de escape `sqrt(2 G M / r_h)`, marca núcleos muito concentrados (classes I–III) e ordena/filtra por distância, massa, densidade ou velocidade de escape.

- Canvas de bola densa de estrelas que se redesenha com a classe de concentração do aglomerado selecionado
- Cartões de números grandes: distância, massa, densidade, velocidade de escape, diâmetro, raio de meia-luz
- Pílulas de ordenação (distância / massa / densidade / escape) e filtro de distância máxima
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1475](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1475 demo
./bin/ara1475 explore exemplo/clusters.json
./bin/ara1475 grafico assets/grafico.svg
./bin/ara1475 serve   # http://127.0.0.1:14750
make check
```

## Demo determinística

```text
ARA 1475 — Globular Cluster Explorer (demo, 2026-12-18)
- M4               Scorpius          7.2 kly  mag  5.6  class IX   diam   16.9 pc  density     218 Msun/pc3  escape  15.0 km/s
- 47 Tucanae       Tucana           13.0 kly  mag  4.1  class III  diam   35.8 pc  density    2550 Msun/pc3  escape  43.4 km/s  [high concentration]
- Omega Centauri   Centaurus        15.8 kly  mag  3.7  class VIII diam   51.2 pc  density    1392 Msun/pc3  escape  70.1 km/s
12 clusters · nearest M4 · most massive Omega Centauri · densest M15 · mean age 12.0 Gyr
```

## Exemplo de entrada

Veja [`exemplo/clusters.json`](exemplo/clusters.json): uma lista `clusters` com `name`, `constellation`, `distance_kly`, `magnitude`, `diameter_arcmin`, `concentration` (romano I–XII ou número), `half_light_pc`, `mass_msun` e `age_gyr`, mais `sort`, `max_distance_kly` e `min_mass_msun` opcionais. Data de referência fixa 2026-12-18, totalmente offline.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1475","porta":14750}` |
| GET | `/api/demo` | exploração determinística do catálogo |
| POST | `/api/explore` | explora `{"clusters":[...]}` com ordenação/filtros opcionais |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

Os testes cobrem as grandezas derivadas, classes de concentração, ordenação/filtros, parsing JSON, health/gráfico, paridade de chaves trilíngue (EN/PT/ES) e os três READMEs.

## Privacidade

Roda só em `127.0.0.1:14750`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Os valores de catálogo são números publicados aproximados (distância, massa, raio de meia-luz e idade variam entre fontes), e a densidade média e a velocidade de escape são estimativas simplificadas a partir da massa e do raio de meia-luz — não são modelos dinâmicos, e ignoram colapso de núcleo, segregação de massa e debates sobre matéria escura. Para pesquisa, use catálogos e literatura atuais.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
