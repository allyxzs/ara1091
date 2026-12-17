<p align="center"><img src="assets/demo.gif" alt="ARA 1091 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1091 logo" width="120"></p>

# ARA 1091 — Guía de Saneamiento

**¿Problema de agua, alcantarillado o drenaje? Qué hacer primero, qué no hacer nunca y cuándo llamar a la empresa de agua — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1091/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1091 orienta decisiones prácticas de saneamiento por problema: agua, alcantarillado y drenaje. Para cada caso (gravedad 0–10, personas afectadas, días de duración) calcula una prioridad, la clasifica baja / moderada / alta / crítica, da los primeros pasos prácticos, indica quién suele ser responsable (empresa de agua, municipio o autoridad sanitaria) y dice si toca actuar localmente, presentar una solicitud formal o llamar ahora.

- Héroe guía-por-problema: elige agua, alcantarillado o drenaje y ve los primeros pasos numerados y cuándo llamar a la empresa/organismo
- Reglas de escalada: el alcantarillado cerca de personas y los cortes grandes pasan a "llamar ahora" más rápido
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1091](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1091 demo
./bin/ara1091 guide exemplo/casos.json
./bin/ara1091 grafico assets/grafico.svg
./bin/ara1091 serve   # http://127.0.0.1:10910
make check
```

## Demo determinista

```text
ARA 1091 — Sanitation Guide (demo, 2026-12-17)
- No water - Block A           water    priority  6.56 high     severity 8.6 people 340 days 2 -> call_now (utility)
- Flooded drain - School gate  drainage priority  6.44 high     severity 7.4 people 420 days 4 -> call_now (municipality)
- Sewage overflow - Market St  sewage   priority  5.97 high     severity 9.1 people 180 days 1 -> call_now (health_authority)
5 cases · mean priority 5.12 · 3 call-now · worst No water - Block A
```

## Ejemplo de entrada

Ver [`exemplo/`](exemplo/): datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Cada caso: `case`, `category` (`water`/`sewage`/`drainage`), `severity` 0–10, `people`, `days`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1091","porta":10910}` |
| GET | `/api/demo` | orientación de la demo determinista |
| POST | `/api/guide` | orientar `{"cases":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:10910`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es una guía práctica local a partir de datos que aportas. **No** sustituye a la empresa de agua/alcantarillado, al municipio, a la autoridad sanitaria ni a un profesional cualificado, y no diagnostica si el agua es segura para beber. Ante desbordamiento de alcantarillado, sospecha de contaminación o inundación, contacta al organismo responsable; en una emergencia, sigue las indicaciones oficiales.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
