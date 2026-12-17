<p align="center"><img src="assets/demo.gif" alt="ARA 1179 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1179 logo" width="120"></p>

# ARA 1179 — Plan de Neurodivergencia

**Apoyos, energía y cobertura: un plan que se adapta a la persona, no al revés.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1179/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1179 mapea los apoyos que ayudan a una persona neurodivergente —sensorial, rutina, comunicación, enfoque, descanso y personas— y equilibra su costo semanal de energía con lo que restauran. Muestra vacíos de cobertura en los seis dominios, ordena apoyos por utilidad y ofrece una nota amable. El plan lo moldea la persona a la que sirve; nada se puntúa contra una línea de «normalidad».

- Mapa isométrico de apoyos en morado neón, tarjetas de cristal
- Costo semanal de energía vs recuperación, equilibrio y cobertura de dominios
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1179](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutarlo

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1179 demo
./bin/ara1179 plan exemplo/plano.json
./bin/ara1179 grafico assets/grafico.svg
./bin/ara1179 serve   # http://127.0.0.1:11790
make check
```

## Demo determinista

```text
ARA 1179 — Neurodiversity Plan (demo, 2026-12-17)
- Noise-cancelling headphones            5/5  sensory · net +15/wk
- Sunday rest block                      5/5  rest · net +6/wk
- Written instructions at work           5/5  communication · net +10/wk
- Check-in with a trusted person         4/5  people · net +4/wk
- Quiet room breaks                      4/5  sensory · net +15/wk
- Visual morning routine                 4/5  routine · net +7/wk
- Body-doubling sessions                 3/5  focus · net -2/wk
weekly cost 34 · restore 89 · net +55 · coverage 6/6 · balance 72
```

## Ejemplo de entrada

Ver [`exemplo/`](exemplo/): datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

```json
{"supports":[{"name":"Noise-cancelling headphones","domain":"sensory","cost":1,"restore":4,"times_per_week":5,"helpfulness":5}]}
```

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1179","porta":11790}` |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/plan` | analiza tu JSON |

## Pruebas

Las pruebas cubren la lógica principal, los tres idiomas de la interfaz (mismas claves i18n en EN/PT/ES, selector, preferencia guardada, inglés predeterminado) y los tres README. `make check` ejecuta las pruebas, regenera el gráfico y lo compara, y corre la demo y el ejemplo.

## Privacidad

Local y privado: el servidor escucha solo en `127.0.0.1:11790`, sin red externa, sin CDN, sin telemetría, sin cuenta. Tus datos quedan en los archivos que aportas.

## Límites honestos

Límites honestos: una ayuda local y privada de planificación, moldeada por la persona a la que sirve. No sustituye el apoyo profesional, médico o psicológico, el diagnóstico ni los procesos de adaptación laboral/escolar.

## Licencia

MIT — ver [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
