<p align="center"><img src="assets/demo.gif" alt="ARA 1355 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1355 logo" width="120"></p>

# ARA 1355 — Curador de Artesanía

**Una vitrina de feria para tu colección de artesanía — seleccionada con contexto, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1355/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1355 selecciona y contextualiza colecciones de artesanía: cada pieza se puntúa por conservación, rareza, historia y edad, y una selección voraz suma un bono de diversidad por cada técnica, región y material nuevos, para que la vitrina cuente muchas historias en vez de repetir una.

- Interfaz terracota de vitrina de feria, con tarjetas-estante
- Trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demostración determinista sin conexión
- Gráfico de puntuaciones generado por el propio código

## Interfaz

![ARA 1355](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. (Rust, standard library only, no external crates)

```bash
./bin/ara1355 demo
./bin/ara1355 curate exemplo/pecas.json
./bin/ara1355 grafico assets/grafico.svg
./bin/ara1355 serve   # http://127.0.0.1:13550
make check
```

## Demostración determinista

```text
ARA 1355 — Curador de Artesanía (demostración, 2026-12-17)
- Rede de Renda de Bilro       lace           Northeast  1975  score 79.9
- Manto de Penas Cerimonial    featherwork    North      1948  score 79.1
- Viola de Cocho               luthiery       Midwest    1962  score 78.6
- Panela de Barro Preto        ceramics       Southeast  1988  score 77.4
- Escultura em Pedra-Sabao     stone carving  Southeast  1979  score 76.9
- Cesto de Palha Trancada      basketry       North      2001  score 66.6
6 of 8 pieces selected · avg score 76.4 · 6 techniques represented
```

## Entrada de ejemplo

Datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Ver [`exemplo/`](exemplo/)

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1355","porta":13550}` |
| GET | `/api/demo` | curaduría de demostración determinista |
| POST | `/api/curate` | curar `{"limit":6,"pieces":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Corre solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Los datos de tu colección nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Las puntuaciones son una heurística transparente sobre los números que proporcionas — no evalúan valor, autenticidad ni significado cultural, y no sustituyen a un curador, conservador, tasador o museo.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
