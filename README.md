# ReadmeRing 💍

> Tu repo como joya. Genera un **anillo SVG procedural** con métricas reales de git — commits, autores, lenguajes, actividad mensual, CI, licencia y releases. Determinista, offline, < 20 KB.

[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)

## ¿Qué hace?

Escanea tu repo local con `git2` y compone un anillo concéntrico:

```
┌─────────────────────────┐
│  ◜ anillo exterior ◝    │  ← lenguajes (arcos ∝ bytes, paleta linguist)
│  ◝ anillo medio ◞       │  ← actividad: 12 segmentos, uno por mes
│  ◜ anillo interior ◝    │  ← salud: CI ✓/✗, licencia, releases
│     ┌───────┐           │
│     │  MR   │           │  ← centro: monograma + gradiente del hash del remote
│     │ 142 c │           │     + nº commits y autores
│     └───────┘           │
└─────────────────────────┘
```

## Quickstart

```bash
cargo install --path crates/cli

# Generar ring.svg en el repo actual
readme-ring .

# Estilo completo + PNG
readme-ring . --style full --png

# Modo CI: falla si el SVG está desactualizado
readme-ring . --check

# Ver métricas como JSON
readme-ring . --print-metrics
```

Incrusta en tu README:

```markdown
![ring](./ring.svg)
```

## Estilos

| Estilo | Anillos | Ideal para |
|---|---|---|
| `minimal` | 2 (lenguajes + actividad) | READMEs minimalistas |
| `default` | 3 (+ salud) | Uso general |
| `full` | 3 + ticks de releases | Proyectos con muchas releases |

## CLI

```
readme-ring [repo] [--out ring.svg] [--style minimal|default|full]
            [--png] [--check] [--print-metrics]
```

## CI (GitHub Actions)

```yaml
- uses: actions/checkout@v4
- run: |
    curl -L .../readme-ring-x86_64-unknown-linux-gnu.tar.gz | tar xz
    ./readme-ring . --out .github/ring.svg --check
```

Si falla, regenera y commitea:

```yaml
- run: ./readme-ring . --out .github/ring.svg
- uses: stefanzweifel/git-auto-commit-action@v5
  with:
    file_pattern: .github/ring.svg
```

## Principios

1. **Determinista** — mismo estado de git ⇒ mismo SVG (hash estable).
2. **Offline** — nunca llama a GitHub API; todo sale del `.git` local.
3. **Ligero** — SVG < 20 KB, sin fuentes externas ni scripts.

## Desarrollo

```bash
cargo test          # 13 tests
cargo run -p readme-ring-cli -- /ruta/al/repo --out /tmp/ring.svg --style full --png
```

3 crates: `scan` (git2 + ignore → métricas), `compose` (SVG procedural), `cli`.

Ver [PLAN.md](PLAN.md) para el roadmap.

## Licencia

Dual MIT OR Apache-2.0.

---

*Hermano de [gitgroove](../gitgroove) (historia sonora) y [codeglitch](../codeglitch) (retrato de archivo) en el ecosistema muis.*
