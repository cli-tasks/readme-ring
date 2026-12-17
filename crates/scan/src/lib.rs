//! `readme-ring-scan`: escanea un repo local y produce `RingMetrics`.
//!
//! Solo lectura: nunca modifica el repo. Usa `git2` para el historial
//! y `ignore` para recorrer el árbol respetando `.gitignore`.

pub mod langs;

use git2::{Repository, Sort};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    #[error("no es un repo git: {0}")]
    NotARepo(String),
    #[error("error de git: {0}")]
    Git(#[from] git2::Error),
    #[error("error de E/S: {0}")]
    Io(#[from] std::io::Error),
}

/// Métricas del repo para componer el anillo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RingMetrics {
    /// nº total de commits
    pub commits: usize,
    /// nº de autores distintos
    pub authors: usize,
    /// commits por mes, últimos 12 meses (índice 0 = hace 12 meses)
    pub monthly: [u32; 12],
    /// ratio fix/feat (0..1), None si no hay commits
    pub fix_ratio: Option<f64>,
    /// ¿hay CI configurado (.github/workflows)?
    pub has_ci: bool,
    /// licencia detectada (contenido de LICENSE-*, primeras 3 letras)
    pub license: Option<String>,
    /// nº de tags que parecen releases (v*)
    pub releases: usize,
    /// lenguajes: (nombre, color, bytes) ordenados por bytes desc, top 5
    pub langs: Vec<(String, String, u64)>,
    /// hash del remote (o de la ruta si no hay remote) para el color base
    pub seed_hex: String,
    /// nombre del repo (nombre de la carpeta)
    pub repo_name: String,
}

/// Escanea el repo en `path` y devuelve las métricas.
pub fn scan(path: &Path) -> Result<RingMetrics, ScanError> {
    let repo =
        Repository::open(path).map_err(|_| ScanError::NotARepo(path.display().to_string()))?;

    // Commits, autores, monthly
    let mut revwalk = repo.revwalk()?;
    revwalk.set_sorting(Sort::TIME)?;
    revwalk.push_head()?;
    let mut commits = 0usize;
    let mut authors: HashMap<String, ()> = HashMap::new();
    let mut monthly = [0u32; 12];
    let mut fix_count = 0usize;
    let mut feat_count = 0usize;

    let now = time_now_months();
    for oid in revwalk {
        let oid = oid?;
        let commit = repo.find_commit(oid)?;
        commits += 1;
        if let Some(name) = commit.author().email() {
            authors.insert(name.to_string(), ());
        } else if let Some(name) = commit.author().name() {
            authors.insert(name.to_string(), ());
        }
        // mes relativo (0 = mes actual)
        let t = commit.time().seconds();
        if let Some(m) = month_index(t, now) {
            monthly[m] += 1;
        }
        // fix/feat por mensaje
        let msg = commit.message().unwrap_or("").to_lowercase();
        if msg.contains("fix") || msg.contains("bug") || msg.contains("hotfix") {
            fix_count += 1;
        } else if msg.contains("feat") || msg.contains("add") || msg.contains("feature") {
            feat_count += 1;
        }
    }

    let fix_ratio = if fix_count + feat_count > 0 {
        Some(fix_count as f64 / (fix_count + feat_count) as f64)
    } else {
        None
    };

    // Tags v*
    let mut releases = 0usize;
    for name in repo.tag_names(None)?.iter().flatten() {
        if name.starts_with('v') {
            releases += 1;
        }
    }

    // Remote → seed
    let seed_hex = repo
        .find_remote("origin")
        .ok()
        .and_then(|r| r.url().map(|s| s.to_string()))
        .unwrap_or_else(|| path.display().to_string());
    let seed_hex = blake3::hash(seed_hex.as_bytes()).to_hex().to_string();

    // CI
    let has_ci = path.join(".github/workflows").is_dir();

    // Licencia
    let license = detect_license(path);

    // Lenguajes por bytes (walk con ignore)
    let langs = scan_languages(path);

    let repo_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "repo".into());

    Ok(RingMetrics {
        commits,
        authors: authors.len(),
        monthly,
        fix_ratio,
        has_ci,
        license,
        releases,
        langs,
        seed_hex,
        repo_name,
    })
}

fn detect_license(path: &Path) -> Option<String> {
    for entry in std::fs::read_dir(path).ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name().to_string_lossy().to_uppercase();
        if name.starts_with("LICENSE") || name.starts_with("COPYING") {
            let content = std::fs::read_to_string(entry.path()).unwrap_or_default();
            let c = content.to_uppercase();
            if c.contains("MIT LICENSE") || name.contains("MIT") {
                return Some("MIT".into());
            }
            if c.contains("APACHE") {
                return Some("Apache-2.0".into());
            }
            if c.contains("GPL") {
                if c.contains("LESSER") {
                    return Some("LGPL".into());
                }
                return Some("GPL".into());
            }
            if c.contains("BSD") {
                return Some("BSD".into());
            }
            if c.contains("MOZILLA") {
                return Some("MPL-2.0".into());
            }
            return Some("Custom".into());
        }
    }
    None
}

fn scan_languages(path: &Path) -> Vec<(String, String, u64)> {
    let mut by_lang: HashMap<String, (String, u64)> = HashMap::new(); // name → (color, bytes)
    let walker = ignore::WalkBuilder::new(path)
        .hidden(false) // incluir ocultos? no: hidden(true) = skip hidden
        .build();
    //Queremos respetar .gitignore pero incluir archivos ocultos de primer nivel? No: skip hidden
    for entry in walker.flatten() {
        if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            continue;
        }
        let p = entry.path();
        let ext = match p.extension().and_then(|e| e.to_str()) {
            Some(e) => e.to_string(),
            None => continue,
        };
        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        match langs::by_extension(&ext) {
            Some(l) => {
                let e = by_lang
                    .entry(l.name.to_string())
                    .or_insert((l.color.to_string(), 0));
                e.1 += size;
            }
            None => {
                let e = by_lang
                    .entry("Other".to_string())
                    .or_insert((langs::OTHER_COLOR.to_string(), 0));
                e.1 += size;
            }
        }
    }
    let mut v: Vec<_> = by_lang.into_iter().map(|(n, (c, b))| (n, c, b)).collect();
    v.sort_by(|a, b| b.2.cmp(&a.2));
    v.truncate(5);
    if v.is_empty() {
        v.push(("Other".into(), langs::OTHER_COLOR.into(), 0));
    }
    v
}

/// Segundos por "mes" aproximado (30 días exactos para determinismo en tests).
const SECS_PER_MONTH: i64 = 30 * 24 * 3600;

/// Devuelve el nº de "mes" actual desde epoch.
fn time_now_months() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    secs / SECS_PER_MONTH
}

/// Índice de mes relativo: 0 = hace 12 meses, 11 = mes actual. None si fuera de rango.
fn month_index(commit_secs: i64, now_months: i64) -> Option<usize> {
    let commit_months = commit_secs / SECS_PER_MONTH;
    let diff = now_months - commit_months;
    if (0..12).contains(&diff) {
        Some(11 - diff as usize)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_index_basic() {
        let now = 1000i64;
        assert_eq!(month_index(now * SECS_PER_MONTH, now), Some(11)); // mes actual
        assert_eq!(month_index((now - 11) * SECS_PER_MONTH, now), Some(0)); // hace 11 meses
        assert_eq!(month_index((now - 12) * SECS_PER_MONTH, now), None); // fuera de rango
    }

    #[test]
    fn scan_fixture_repo() {
        // Crear un repo temporal con git2
        let dir = tempfile::tempdir().unwrap();
        let repo = Repository::init(dir.path()).unwrap();
        let sig = git2::Signature::now("Test", "test@example.com").unwrap();
        // commit inicial
        std::fs::write(dir.path().join("main.rs"), "fn main() {}").unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("main.rs")).unwrap();
        index.write().unwrap();
        let tree_id = index.write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "feat: initial commit", &tree, &[])
            .unwrap();

        let m = scan(dir.path()).unwrap();
        assert_eq!(m.commits, 1);
        assert_eq!(m.authors, 1);
        assert!(m.langs.iter().any(|(n, _, _)| n == "Rust"));
        assert!(!m.seed_hex.is_empty());
    }
}
