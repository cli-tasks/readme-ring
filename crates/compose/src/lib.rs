//! `readme-ring-compose`: genera el SVG del anillo procedural.
//!
//! Tres estilos: `minimal` (2 anillos), `default` (3 anillos), `full` (4 anillos + badges).
//! Todo SVG autocontenido, sin fuentes externas ni scripts.

use readme_ring_scan::RingMetrics;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Minimal,
    Default,
    Full,
}

impl Style {
    pub fn as_str(&self) -> &'static str {
        match self {
            Style::Minimal => "minimal",
            Style::Default => "default",
            Style::Full => "full",
        }
    }
}

const SIZE: f64 = 400.0;
const CX: f64 = SIZE / 2.0;
const CY: f64 = SIZE / 2.0;

/// Genera el SVG del anillo.
pub fn render_ring(m: &RingMetrics, style: Style) -> String {
    let seed_color = seed_to_color(&m.seed_hex);
    let mut svg = String::new();
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {size} {size}" role="img" aria-label="{name} ring">"##,
        size = SIZE,
        name = esc(&m.repo_name),
    ));
    svg.push_str(&format!(
        r#"<title>{} — {} commits, {} autores</title>"#,
        esc(&m.repo_name),
        m.commits,
        m.authors
    ));

    // fondo
    svg.push_str(&format!(
        r##"<rect width="{size}" height="{size}" rx="{r}" fill="#0e1420"/>"##,
        size = SIZE,
        r = SIZE * 0.12
    ));

    // anillo exterior: lenguajes (siempre)
    svg.push_str(&render_lang_ring(m));

    // anillo medio: actividad mensual
    svg.push_str(&render_monthly_ring(m, style));

    if style != Style::Minimal {
        // anillo interior: salud (CI, licencia, releases)
        svg.push_str(&render_health_ring(m, style));
    }

    // centro: monograma
    svg.push_str(&render_center(m, &seed_color));

    svg.push_str("</svg>");
    svg
}

/// Anillo exterior: arcos proporcionales por bytes de lenguaje.
fn render_lang_ring(m: &RingMetrics) -> String {
    let r_outer = 190.0f64;
    let r_inner = 160.0f64;
    let total: u64 = m.langs.iter().map(|(_, _, b)| *b).sum::<u64>().max(1);
    let mut s = String::new();
    let mut angle = -90.0f64; // empezar arriba
    for (name, color, bytes) in &m.langs {
        let frac = *bytes as f64 / total as f64;
        let sweep = frac * 360.0;
        if sweep < 0.5 {
            continue;
        }
        let large = if sweep > 180.0 { 1 } else { 0 };
        let x1 = CX + r_outer * (angle.to_radians()).cos();
        let y1 = CY + r_outer * (angle.to_radians()).sin();
        let x2 = CX + r_outer * (angle + sweep).to_radians().cos();
        let y2 = CY + r_outer * (angle + sweep).to_radians().sin();
        let xi2 = CX + r_inner * (angle + sweep).to_radians().cos();
        let yi2 = CY + r_inner * (angle + sweep).to_radians().sin();
        let xi1 = CX + r_inner * angle.to_radians().cos();
        let yi1 = CY + r_inner * angle.to_radians().sin();
        s.push_str(&format!(
            r##"<path d="M {x1:.1} {y1:.1} A {r_outer} {r_outer} 0 {large} 1 {x2:.1} {y2:.1} L {xi2:.1} {yi2:.1} A {r_inner} {r_inner} 0 {large} 0 {xi1:.1} {yi1:.1} Z" fill="{color}" opacity="0.85"><title>{name}: {bytes} bytes</title></path>"##,
            x1 = x1, y1 = y1, r_outer = r_outer, large = large, x2 = x2, y2 = y2,
            xi2 = xi2, yi2 = yi2, r_inner = r_inner, xi1 = xi1, yi1 = yi1,
            color = color, name = esc(name), bytes = bytes,
        ));
        angle += sweep;
    }
    s
}

/// Anillo medio: 12 segmentos, uno por mes, opacidad ∝ actividad.
fn render_monthly_ring(m: &RingMetrics, _style: Style) -> String {
    let r_outer = 150.0f64;
    let r_inner = 128.0f64;
    let max = m.monthly.iter().max().copied().unwrap_or(1).max(1) as f64;
    let mut s = String::new();
    for (i, &count) in m.monthly.iter().enumerate() {
        let angle = -90.0 + i as f64 * 30.0;
        let sweep = 28.0; // 2º de gap
        let opacity = 0.15 + 0.85 * (count as f64 / max);
        let large = 0;
        let x1 = CX + r_outer * angle.to_radians().cos();
        let y1 = CY + r_outer * angle.to_radians().sin();
        let x2 = CX + r_outer * (angle + sweep).to_radians().cos();
        let y2 = CY + r_outer * (angle + sweep).to_radians().sin();
        let xi2 = CX + r_inner * (angle + sweep).to_radians().cos();
        let yi2 = CY + r_inner * (angle + sweep).to_radians().sin();
        let xi1 = CX + r_inner * angle.to_radians().cos();
        let yi1 = CY + r_inner * angle.to_radians().sin();
        // tono cálido↔frío según fix_ratio
        let color = match m.fix_ratio {
            Some(fr) if fr > 0.5 => "#ffb454", // más fixes → cálido
            _ => "#7cc7ff",                    // más feats → frío
        };
        s.push_str(&format!(
            r##"<path d="M {x1:.1} {y1:.1} A {ro} {ro} 0 {l} 1 {x2:.1} {y2:.1} L {xi2:.1} {yi2:.1} A {ri} {ri} 0 {l} 0 {xi1:.1} {yi1:.1} Z" fill="{color}" opacity="{op:.2}"><title>mes {i}: {count} commits</title></path>"##,
            x1=x1, y1=y1, ro=r_outer, l=large, x2=x2, y2=y2,
            xi2=xi2, yi2=yi2, ri=r_inner, xi1=xi1, yi1=yi1,
            color=color, op=opacity, i=i+1, count=count,
        ));
    }
    s
}

/// Anillo interior: segmentos de salud (CI, licencia, releases).
fn render_health_ring(m: &RingMetrics, style: Style) -> String {
    let r_outer = 118.0f64;
    let r_inner = 100.0f64;
    let mut s = String::new();
    let mut angle = -90.0f64;
    let seg = 360.0 / 3.0;

    // segmento 1: CI
    let ci_color = if m.has_ci { "#7ee0a3" } else { "#ff7a7a" };
    s.push_str(&arc_seg(
        r_outer,
        r_inner,
        angle,
        seg - 4.0,
        ci_color,
        0.9,
        &format!("CI: {}", if m.has_ci { "sí" } else { "no" }),
    ));
    angle += seg;

    // segmento 2: licencia
    let lic_color = "#c9a7ff";
    let lic_label = m.license.clone().unwrap_or_else(|| "sin licencia".into());
    s.push_str(&arc_seg(
        r_outer,
        r_inner,
        angle,
        seg - 4.0,
        lic_color,
        0.9,
        &format!("licencia: {lic_label}"),
    ));
    angle += seg;

    // segmento 3: releases (ticks por tag)
    let rel_color = "#ffd166";
    s.push_str(&arc_seg(
        r_outer,
        r_inner,
        angle,
        seg - 4.0,
        rel_color,
        0.9,
        &format!("{} releases", m.releases),
    ));
    if style == Style::Full && m.releases > 0 {
        // ticks extra en el borde exterior
        for i in 0..m.releases.min(24) {
            let a = -90.0 + 240.0 + (i as f64 * (120.0 / m.releases.min(24) as f64));
            let x1 = CX + (r_outer + 2.0) * a.to_radians().cos();
            let y1 = CY + (r_outer + 2.0) * a.to_radians().sin();
            let x2 = CX + (r_outer + 8.0) * a.to_radians().cos();
            let y2 = CY + (r_outer + 8.0) * a.to_radians().sin();
            s.push_str(&format!(
                r##"<line x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="{rel_color}" stroke-width="2"/>"##
            ));
        }
    }
    s
}

/// Centro: círculo con gradiente + iniciales del repo.
fn render_center(m: &RingMetrics, seed_color: &str) -> String {
    let initials = initials(&m.repo_name);
    format!(
        r##"<defs><radialGradient id="cg" cx="0.5" cy="0.4" r="0.7">
  <stop offset="0" stop-color="{c}" stop-opacity="0.35"/>
  <stop offset="1" stop-color="{c}" stop-opacity="0.05"/>
</radialGradient></defs>
<circle cx="{cx}" cy="{cy}" r="92" fill="url(#cg)" stroke="{c}" stroke-opacity="0.4" stroke-width="1.5"/>
<text x="{cx}" y="{cy_text}" text-anchor="middle" font-family="ui-monospace, Menlo, monospace" font-size="42" font-weight="700" fill="{c}">{ini}</text>
<text x="{cx}" y="{cy_sub}" text-anchor="middle" font-family="ui-monospace, Menlo, monospace" font-size="13" fill="#8a94a8">{commits} commits · {authors} autores</text>"##,
        c = seed_color,
        cx = CX,
        cy = CY,
        cy_text = CY + 8.0,
        cy_sub = CY + 32.0,
        ini = esc(&initials),
        commits = m.commits,
        authors = m.authors,
    )
}

fn arc_seg(
    r_outer: f64,
    r_inner: f64,
    angle: f64,
    sweep: f64,
    color: &str,
    opacity: f64,
    title: &str,
) -> String {
    let large = if sweep > 180.0 { 1 } else { 0 };
    let x1 = CX + r_outer * angle.to_radians().cos();
    let y1 = CY + r_outer * angle.to_radians().sin();
    let x2 = CX + r_outer * (angle + sweep).to_radians().cos();
    let y2 = CY + r_outer * (angle + sweep).to_radians().sin();
    let xi2 = CX + r_inner * (angle + sweep).to_radians().cos();
    let yi2 = CY + r_inner * (angle + sweep).to_radians().sin();
    let xi1 = CX + r_inner * angle.to_radians().cos();
    let yi1 = CY + r_inner * angle.to_radians().sin();
    format!(
        r##"<path d="M {x1:.1} {y1:.1} A {ro} {ro} 0 {l} 1 {x2:.1} {y2:.1} L {xi2:.1} {yi2:.1} A {ri} {ri} 0 {l} 0 {xi1:.1} {yi1:.1} Z" fill="{color}" opacity="{op:.2}"><title>{title}</title></path>"##,
        x1 = x1,
        y1 = y1,
        ro = r_outer,
        l = large,
        x2 = x2,
        y2 = y2,
        xi2 = xi2,
        yi2 = yi2,
        ri = r_inner,
        xi1 = xi1,
        yi1 = yi1,
        color = color,
        op = opacity,
        title = esc(title),
    )
}

/// Convierte los primeros bytes del hash en un color HSL agradable.
fn seed_to_color(hex: &str) -> String {
    let bytes = hex.as_bytes();
    let h = bytes[0] as f64 / 255.0 * 360.0;
    let s = 0.55 + (bytes[1] as f64 / 255.0) * 0.25; // 55-80 %
    let l = 0.55 + (bytes[2] as f64 / 255.0) * 0.15; // 55-70 %
    hsl_to_hex(h, s, l)
}

fn hsl_to_hex(h: f64, s: f64, l: f64) -> String {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    format!(
        "#{:02x}{:02x}{:02x}",
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8
    )
}

fn initials(name: &str) -> String {
    // Primero intenta separar por no-alfanuméricos; si solo hay una "palabra",
    // detecta camelCase (cambio de minúscula a mayúscula).
    let words: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();
    let mut letters: Vec<char> = Vec::new();
    if words.len() >= 2 {
        for w in &words {
            if let Some(c) = w.chars().next() {
                letters.push(c);
            }
            if letters.len() >= 2 {
                break;
            }
        }
    } else if let Some(w) = words.first() {
        // camelCase: primera letra + primera mayúscula interna
        let chars: Vec<char> = w.chars().collect();
        if let Some(&first) = chars.first() {
            letters.push(first);
        }
        for &c in chars.iter().skip(1) {
            if c.is_uppercase() {
                letters.push(c);
                break;
            }
        }
        // si no hay mayúscula interna, tomar segunda letra
        if letters.len() < 2 {
            if let Some(&second) = chars.get(1) {
                letters.push(second);
            }
        }
    }
    if letters.is_empty() {
        letters.push('R');
    }
    letters
        .iter()
        .take(2)
        .map(|c| c.to_uppercase().collect::<String>())
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Rasteriza el SVG a PNG (feature `png`).
#[cfg(feature = "png")]
pub fn svg_to_png(svg: &str, out_path: &std::path::Path) -> Result<(), String> {
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_system_fonts();
    let tree = resvg::usvg::Tree::from_data(svg.as_bytes(), &opt).map_err(|e| e.to_string())?;
    let size = tree.size();
    let scale = (SIZE as f32) / size.width();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(SIZE as u32, SIZE as u32)
        .ok_or("no se pudo alojar el framebuffer")?;
    let ts = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, ts, &mut pixmap.as_mut());
    pixmap.save_png(out_path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use readme_ring_scan::RingMetrics;

    fn fixture() -> RingMetrics {
        RingMetrics {
            commits: 142,
            authors: 8,
            monthly: [3, 5, 8, 12, 20, 15, 10, 18, 25, 14, 9, 13],
            fix_ratio: Some(0.4),
            has_ci: true,
            license: Some("MIT".into()),
            releases: 5,
            langs: vec![
                ("Rust".into(), "#dea584".into(), 50000),
                ("Markdown".into(), "#083fa1".into(), 5000),
            ],
            seed_hex: blake3::hash(b"test-repo").to_hex().to_string(),
            repo_name: "test-repo".into(),
        }
    }

    #[test]
    fn svg_is_valid_xml_start() {
        let svg = render_ring(&fixture(), Style::Default);
        assert!(svg.starts_with("<svg"));
        assert!(svg.ends_with("</svg>"));
        assert!(svg.contains("test-repo"));
        assert!(svg.contains("142 commits"));
    }

    #[test]
    fn deterministic() {
        let m = fixture();
        let a = render_ring(&m, Style::Full);
        let b = render_ring(&m, Style::Full);
        assert_eq!(a, b);
    }

    #[test]
    fn styles_differ() {
        let m = fixture();
        let minimal = render_ring(&m, Style::Minimal);
        let full = render_ring(&m, Style::Full);
        assert_ne!(minimal.len(), full.len());
    }

    #[test]
    fn initials_works() {
        assert_eq!(initials("changelogchime"), "CH"); // primeras 2 letras (sin separador)
        assert_eq!(initials("my-cool-repo"), "MC"); // primeras 2 palabras
        assert_eq!(initials("CodePoem"), "CP"); // camelCase
        assert_eq!(initials("a"), "A");
    }

    #[test]
    fn hsl_in_range() {
        let c = hsl_to_hex(200.0, 0.7, 0.6);
        assert!(c.starts_with('#') && c.len() == 7);
    }
}
