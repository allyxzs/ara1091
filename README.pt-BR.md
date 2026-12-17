<p align="center"><img src="assets/demo.gif" alt="ARA 1091 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1091 logo" width="120"></p>

# ARA 1091 — Guia de Saneamento

**Problema de água, esgoto ou drenagem? O que fazer primeiro, o que nunca fazer e quando chamar a concessionária — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1091/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1091 orienta decisões práticas de saneamento por problema — água, esgoto e drenagem. Para cada caso (gravidade 0–10, pessoas afetadas, dias de duração) ele calcula uma prioridade, classifica baixa / moderada / alta / crítica, dá os primeiros passos práticos, indica quem normalmente é responsável (concessionária, prefeitura ou vigilância sanitária) e diz se é agir localmente, abrir solicitação formal ou chamar agora.

- Herói guia-por-problema: escolha água, esgoto ou drenagem e veja os primeiros passos numerados e quando chamar a concessionária/órgão
- Regras de escalada: esgoto perto de pessoas e cortes grandes viram "chamar agora" mais rápido
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1091](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1091 demo
./bin/ara1091 guide exemplo/casos.json
./bin/ara1091 grafico assets/grafico.svg
./bin/ara1091 serve   # http://127.0.0.1:10910
make check
```

## Demo determinística

```text
ARA 1091 — Sanitation Guide (demo, 2026-12-17)
- No water - Block A           water    priority  6.56 high     severity 8.6 people 340 days 2 -> call_now (utility)
- Flooded drain - School gate  drainage priority  6.44 high     severity 7.4 people 420 days 4 -> call_now (municipality)
- Sewage overflow - Market St  sewage   priority  5.97 high     severity 9.1 people 180 days 1 -> call_now (health_authority)
5 cases · mean priority 5.12 · 3 call-now · worst No water - Block A
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Cada caso: `case`, `category` (`water`/`sewage`/`drainage`), `severity` 0–10, `people`, `days`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1091","porta":10910}` |
| GET | `/api/demo` | orientação da demo determinística |
| POST | `/api/guide` | orientar `{"cases":[...]}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:10910`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um guia prático local a partir de dados que você fornece. **Não** substitui a concessionária de água/esgoto, a prefeitura, a vigilância sanitária nem um profissional qualificado, e não diagnostica se a água é segura para beber. Em transbordamento de esgoto, suspeita de contaminação ou alagamento, contate o órgão responsável; em emergência, siga as orientações oficiais.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
