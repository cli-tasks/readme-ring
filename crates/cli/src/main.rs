use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use readme_ring_compose::{render_ring, Style};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "readme-ring",
    version,
    about = "Anillo SVG procedural para tu repo — métricas reales de git, determinista y offline."
)]
struct Cli {
    /// Ruta al repo (default: .)
    #[arg(default_value = ".")]
    repo: PathBuf,
    /// Archivo SVG de salida
    #[arg(short, long, default_value = "ring.svg")]
    out: PathBuf,
    /// Estilo visual
    #[arg(long, value_enum, default_value_t = StyleArg::Default)]
    style: StyleArg,
    /// También generar PNG
    #[arg(long)]
    png: bool,
    /// Solo imprimir métricas como JSON (sin escribir SVG)
    #[arg(long)]
    print_metrics: bool,
    /// Modo CI: exit 1 si el SVG cambiaría respecto al existente
    #[arg(long)]
    check: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum StyleArg {
    Minimal,
    Default,
    Full,
}

impl From<StyleArg> for Style {
    fn from(s: StyleArg) -> Self {
        match s {
            StyleArg::Minimal => Style::Minimal,
            StyleArg::Default => Style::Default,
            StyleArg::Full => Style::Full,
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let metrics = readme_ring_scan::scan(&cli.repo)
        .with_context(|| format!("escaneando {}", cli.repo.display()))?;

    if cli.print_metrics {
        println!("{}", serde_json::to_string_pretty(&metrics)?);
        return Ok(());
    }

    let style: Style = cli.style.into();
    let svg = render_ring(&metrics, style);

    if cli.check {
        match std::fs::read_to_string(&cli.out) {
            Ok(existing) if existing == svg => {
                println!("✔ {} está actualizado", cli.out.display());
                return Ok(());
            }
            _ => {
                eprintln!(
                    "✘ {} desactualizado (ejecuta sin --check para regenerar)",
                    cli.out.display()
                );
                std::process::exit(1);
            }
        }
    }

    std::fs::write(&cli.out, &svg).with_context(|| format!("escribiendo {}", cli.out.display()))?;
    eprintln!(
        "✔ {} ({} bytes) · {} commits · {} autores · {} lenguajes · estilo {}",
        cli.out.display(),
        svg.len(),
        metrics.commits,
        metrics.authors,
        metrics.langs.len(),
        style.as_str(),
    );

    if cli.png {
        let png_path = cli.out.with_extension("png");
        readme_ring_compose::svg_to_png(&svg, &png_path)
            .map_err(|e| anyhow::anyhow!("PNG: {e}"))?;
        eprintln!("✔ {}", png_path.display());
    }

    // Sugerencia para README
    eprintln!("\n  Incrusta en tu README con:");
    eprintln!("  ![ring](./{})", cli.out.display());

    Ok(())
}
