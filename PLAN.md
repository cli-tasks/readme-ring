# ReadmeRing — PLAN.md

- **Estado:** v0.1.0 — Fase 0-2 completadas ✅ (2026-12-19)
- **Carpeta:** `/home/victor/muis/readme-ring/`
- **Nota:** CLI-only en v1 (sin path-dep a codetune; usa git2 directamente)

## 1. Resumen

ReadmeRing genera un **anillo/insignia SVG procedural** para tu repo: una imagen circular única derivada de métricas reales (commits, contribuidores, edad, lenguajes, CI, releases), determinista y offline. Sustituto estético de los badges estáticos de shields.io: en vez de "build: passing", una joya concéntrica que resume la salud del proyecto. Se incrusta en el README con `![ring](./.github/ring.svg)`.

## 2. Estado actual (2026-12-19, verificado)

| Componente | Estado |
|---|---|
| PLAN.md | ✅ Mejorado |
| Workspace Cargo (3 crates) | ✅ Completo |
| `readme-ring-scan` (git2 + ignore: métricas, lenguajes, CI, licencia, tags) | ✅ Completo |
| `readme-ring-compose` (3 estilos SVG: minimal/default/full) | ✅ Completo |
| CLI `readme-ring` con `--out/--style/--png/--check/--print-metrics` | ✅ Completo |
| PNG vía resvg | ✅ Completo |
| Tests (18 pasando) | ✅ Completo |
| README.md | ✅ Completo |
| GitHub Action ejemplo | ⏳ Fase 2 |
| Web demo estática | ⏳ Fase 3 (opcional) |

## 3. Problema / oportunidad

Los badges actuales son rectángulos de texto repetidos millones de veces. No comunican *carácter* del proyecto ni se actualizan solos sin servicios externos. Un "identicon con métricas" — determinista, local, regenerable en CI — es un artefacto nuevo para README, docs y sitios de proyecto.

## 4. Objetivos

- Leer repo local con `git2`: nº commits, autores, primer/último commit, frecuencia, ratio fix:feat, presencia de CI, licencia, nº releases (tags).
- Composición SVG por capas concéntricas:
  - Anillo exterior: lenguajes (arcos proporcionales por bytes, paleta linguist)
  - Anillo medio: actividad temporal (12 meses)
  - Anillo interior: salud (CI, licencia, contributing)
  - Centro: monograma del proyecto sobre gradiente derivado del hash del remote
- CLI + modo CI (regenera SVG y falla si cambió con `--check`).

### No objetivos
- No subir datos a servicios externos.
- No análisis de calidad profundo: solo métricas baratas y universales.
- No es un dashboard; es una insignia vectorial estática.

## 5. Principios

1. Determinista: mismo estado de git ⇒ mismo SVG (hash estable).
2. Offline: nunca llama a GitHub API.
3. Ligero: SVG < 20 KB, sin fuentes externas ni scripts.

## 6. Arquitectura

```
repo ──▶ readme-ring-scan (git2 + ignore: métricas + lenguajes por extensión)
             │  RingMetrics { commits, authors, monthly[12], fix_ratio, ci, license, tags, langs }
             ▼
      readme-ring-compose (capas SVG: arcos, monograma, textos)
             │
             ▼
     ring.svg (+ ring.png vía resvg) ──▶ README / release
```

Crates: `scan`, `compose`, `cli`. Sin servidor en v1 (CLI-only).

## 7. Roadmap detallado

### ✅ Fase 0 — Scan de métricas (completada)
- [x] **T001** Workspace + deps (`git2` vendored, `ignore` 0.4, `blake3`)
- [x] **T002** `readme-ring-scan`: commits, autores, monthly[12] vía git2 revwalk
- [x] **T003** Lenguajes por extensión (tabla embebida tipo linguist, top 5 + otros)
- [x] **T004** Detección CI, licencia, tags `v*`
- [x] **T005** `--print-metrics` → JSON
- [x] **T006** Tests con repo fixture

### ✅ Fase 1 — Composición SVG + CLI (completada)
- [x] **T007** 3 estilos (`minimal`, `default`, `full`)
- [x] **T008** Arcos exteriores por lenguaje con paleta embebida
- [x] **T009** Anillo medio: 12 segmentos mensuales
- [x] **T010** Centro: monograma (camelCase-aware) + gradiente HSL del hash
- [x] **T011** CLI completa con todos los flags
- [x] **T012** `--check` para CI

### ✅ Fase 2 — Polish + CI
- [x] **T013** Estilo `full`: segmento CI verde/rojo, icono licencia, ticks de releases
- [x] **T014** PNG opcional vía `resvg`
- [x] **T015** GitHub Action de ejemplo (ejemplo en README.md: regenera + commit en push a main)
- [x] **T016** README con ejemplos visuales

### 📋 Fase 3 — Web demo (opcional)
- [ ] **T017** Página estática: subir `git bundle` o métricas JSON → preview + descarga

## 8. Stack

| Pieza | Elección |
|---|---|
| Git | `git2` (vendored-libgit2) |
| Walk árbol | `ignore` 0.4 (respeta .gitignore) |
| Lenguajes | tabla extensión→lenguaje embebida (derivada de linguist, MIT) |
| SVG | construcción propia con String (arcos `A` path, `<text>` genérico) |
| PNG | `resvg` (opcional `--png`) |
| Hash | `blake3` del remote.origin.url o ruta |
| CLI | `clap` 4 |

## 9. Estructura de archivos objetivo

```
readme-ring/
├── Cargo.toml
├── crates/
│   ├── scan/       # git2 + ignore → RingMetrics
│   ├── compose/    # SVG por capas
│   └── cli/        # binario
├── src/langs.rs    # tabla extensión→lenguaje+color embebida
├── examples/
├── .github/workflows/  # action ejemplo
└── PLAN.md
```

## 10. Dependencias con otros proyectos muis

| Proyecto | Relación |
|---|---|
| `gitgroove` | Ambos usan `git2`; gitgroove para historia sonora, readme-ring para métricas visuales del estado actual |
| `codeglitch` | Hermano visual: retrato de un archivo (codeglitch) vs retrato del repo completo (readme-ring) |
| `reporadio` | Futuro: readme-ring como "contraportada" del álbum |

## 11. Definition of Done (v0.1.0)

- [ ] SVG < 20 KB, válido, render idéntico en GitHub (camo) y local
- [ ] `--check` estable en CI (sin diffs espurios)
- [ ] Métricas correctas en 3 repos de prueba (chico/mediano/grande)
- [x] `cargo test` ≥ 5 tests
- [x] CLI funcional: default, `--style`, `--check`, `--print-metrics`

## 12. Riesgos

- Repos sin remote o shallow clones → fallback hash de ruta.
- Extensión engañosa (.h C vs C++) → heurística básica + tooltip "aprox".
- SVG complejo en GitHub → sin scripts/foreignObject; solo shapes + texto.

## 13. Referencias

- git2: https://docs.rs/git2
- resvg: https://github.com/linebender/resvg
- Linguist colores: https://github.com/github-linguist/linguist
