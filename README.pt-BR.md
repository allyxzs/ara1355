<p align="center"><img src="assets/demo.gif" alt="ARA 1355 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1355 logo" width="120"></p>

# ARA 1355 — Curador de Artesanato

**Uma vitrine de feira para o seu acervo de artesanato — selecionada com contexto, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1355/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1355 seleciona e contextualiza acervos de artesanato: cada peça recebe pontuação de conservação, raridade, história e idade, e uma seleção gulosa soma bônus de diversidade por técnica, região e material novos, para a vitrine contar muitas histórias em vez de repetir uma só.

- Interface terracota de vitrine de feira, com cartões-prateleira
- Trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demonstração determinística offline
- Gráfico de pontuações gerado pelo próprio código

## Interface

![ARA 1355](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. (Rust, standard library only, no external crates)

```bash
./bin/ara1355 demo
./bin/ara1355 curate exemplo/pecas.json
./bin/ara1355 grafico assets/grafico.svg
./bin/ara1355 serve   # http://127.0.0.1:13550
make check
```

## Demonstração determinística

```text
ARA 1355 — Curador de Artesanato (demonstração, 2026-12-17)
- Rede de Renda de Bilro       lace           Northeast  1975  score 79.9
- Manto de Penas Cerimonial    featherwork    North      1948  score 79.1
- Viola de Cocho               luthiery       Midwest    1962  score 78.6
- Panela de Barro Preto        ceramics       Southeast  1988  score 77.4
- Escultura em Pedra-Sabao     stone carving  Southeast  1979  score 76.9
- Cesto de Palha Trancada      basketry       North      2001  score 66.6
6 of 8 pieces selected · avg score 76.4 · 6 techniques represented
```

## Entrada de exemplo

Dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Veja [`exemplo/`](exemplo/)

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1355","porta":13550}` |
| GET | `/api/demo` | curadoria de demonstração determinística |
| POST | `/api/curate` | curar `{"limit":6,"pieces":[...]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Os dados do acervo nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

As pontuações são uma heurística transparente sobre os números que você fornece — não avaliam valor, autenticidade nem significado cultural, e não substituem curador, conservador, avaliador ou museu.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
