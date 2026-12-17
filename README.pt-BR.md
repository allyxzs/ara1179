<p align="center"><img src="assets/demo.gif" alt="ARA 1179 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1179 logo" width="120"></p>

# ARA 1179 — Plano de Neurodiversidade

**Apoios, energia e cobertura — um plano que cabe na pessoa, não o contrário.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1179/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1179 mapeia os apoios que ajudam uma pessoa neurodivergente — sensorial, rotina, comunicação, foco, descanso e pessoas — e equilibra o custo semanal de energia com o que eles recuperam. Mostra lacunas de cobertura nos seis domínios, ordena apoios por utilidade e oferece uma nota gentil. O plano é moldado pela pessoa a quem serve; nada é pontuado contra uma linha de 'normalidade'.

- Mapa isométrico de apoios em roxo-neon, cartões de vidro
- Custo semanal de energia vs recuperação, equilíbrio e cobertura de domínios
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código

## Interface

![ARA 1179](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1179 demo
./bin/ara1179 plan exemplo/plano.json
./bin/ara1179 grafico assets/grafico.svg
./bin/ara1179 serve   # http://127.0.0.1:11790
make check
```

## Demo determinística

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

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

```json
{"supports":[{"name":"Noise-cancelling headphones","domain":"sensory","cost":1,"restore":4,"times_per_week":5,"helpfulness":5}]}
```

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1179","porta":11790}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/plan` | analisa seu JSON |

## Testes

Os testes cobrem a lógica principal, os três idiomas da interface (mesmas chaves i18n em EN/PT/ES, seletor, preferência salva, inglês padrão) e os três READMEs. `make check` roda os testes, regenera o gráfico e compara, e executa a demo e o exemplo.

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:11790`, sem rede externa, sem CDN, sem telemetria, sem conta. Seus dados ficam nos arquivos que você fornece.

## Limites honestos

Limites honestos: um apoio local e privado de planejamento, moldado pela pessoa a quem serve. Não substitui apoio profissional, médico ou psicológico, diagnóstico nem processos de adaptação no trabalho/escola.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
