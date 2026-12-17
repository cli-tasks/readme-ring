//! Tabla embebida extensión → (lenguaje, color) derivada de GitHub Linguist (MIT).
//! Top lenguajes más comunes; el resto cae en "otros".

/// Entrada de la tabla de lenguajes.
pub struct LangEntry {
    pub name: &'static str,
    pub color: &'static str,
}

/// Busca el lenguaje por extensión (sin el punto).
pub fn by_extension(ext: &str) -> Option<LangEntry> {
    let ext = ext.to_lowercase();
    Some(match ext.as_str() {
        "rs" => LangEntry {
            name: "Rust",
            color: "#dea584",
        },
        "py" | "pyi" => LangEntry {
            name: "Python",
            color: "#3572A5",
        },
        "js" | "mjs" | "cjs" => LangEntry {
            name: "JavaScript",
            color: "#f1e05a",
        },
        "ts" | "mts" | "cts" => LangEntry {
            name: "TypeScript",
            color: "#3178c6",
        },
        "tsx" => LangEntry {
            name: "TypeScript",
            color: "#3178c6",
        },
        "jsx" => LangEntry {
            name: "JavaScript",
            color: "#f1e05a",
        },
        "go" => LangEntry {
            name: "Go",
            color: "#00ADD8",
        },
        "java" => LangEntry {
            name: "Java",
            color: "#b07219",
        },
        "c" => LangEntry {
            name: "C",
            color: "#555555",
        },
        "h" => LangEntry {
            name: "C",
            color: "#555555",
        },
        "cpp" | "cc" | "cxx" | "hpp" => LangEntry {
            name: "C++",
            color: "#f34b7d",
        },
        "cs" => LangEntry {
            name: "C#",
            color: "#178600",
        },
        "rb" => LangEntry {
            name: "Ruby",
            color: "#701516",
        },
        "php" => LangEntry {
            name: "PHP",
            color: "#4F5D95",
        },
        "swift" => LangEntry {
            name: "Swift",
            color: "#F05138",
        },
        "kt" | "kts" => LangEntry {
            name: "Kotlin",
            color: "#A97BFF",
        },
        "scala" => LangEntry {
            name: "Scala",
            color: "#c22d40",
        },
        "hs" => LangEntry {
            name: "Haskell",
            color: "#5e5086",
        },
        "lua" => LangEntry {
            name: "Lua",
            color: "#000080",
        },
        "r" => LangEntry {
            name: "R",
            color: "#198CE7",
        },
        "jl" => LangEntry {
            name: "Julia",
            color: "#a270ba",
        },
        "ex" | "exs" => LangEntry {
            name: "Elixir",
            color: "#6e4a7e",
        },
        "erl" => LangEntry {
            name: "Erlang",
            color: "#B83998",
        },
        "clj" | "cljs" => LangEntry {
            name: "Clojure",
            color: "#db5855",
        },
        "dart" => LangEntry {
            name: "Dart",
            color: "#00B4AB",
        },
        "vue" => LangEntry {
            name: "Vue",
            color: "#41b883",
        },
        "svelte" => LangEntry {
            name: "Svelte",
            color: "#ff3e00",
        },
        "html" | "htm" => LangEntry {
            name: "HTML",
            color: "#e34c26",
        },
        "css" => LangEntry {
            name: "CSS",
            color: "#563d7c",
        },
        "scss" | "sass" => LangEntry {
            name: "SCSS",
            color: "#c6538c",
        },
        "less" => LangEntry {
            name: "Less",
            color: "#1d365d",
        },
        "md" | "markdown" => LangEntry {
            name: "Markdown",
            color: "#083fa1",
        },
        "json" => LangEntry {
            name: "JSON",
            color: "#292929",
        },
        "yaml" | "yml" => LangEntry {
            name: "YAML",
            color: "#cb171e",
        },
        "toml" => LangEntry {
            name: "TOML",
            color: "#9c4221",
        },
        "xml" => LangEntry {
            name: "XML",
            color: "#0060ac",
        },
        "sh" | "bash" | "zsh" => LangEntry {
            name: "Shell",
            color: "#89e051",
        },
        "sql" => LangEntry {
            name: "SQL",
            color: "#e38c00",
        },
        "vim" => LangEntry {
            name: "Vim Script",
            color: "#199f4b",
        },
        "zig" => LangEntry {
            name: "Zig",
            color: "#ec915c",
        },
        "nim" => LangEntry {
            name: "Nim",
            color: "#ffc200",
        },
        "v" => LangEntry {
            name: "V",
            color: "#4f87c4",
        },
        _ => return None,
    })
}

/// Color para "otros" lenguajes no listados.
pub const OTHER_COLOR: &str = "#8a94a8";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_extensions() {
        assert_eq!(by_extension("rs").unwrap().name, "Rust");
        assert_eq!(by_extension("py").unwrap().name, "Python");
        assert_eq!(by_extension("TS").unwrap().name, "TypeScript"); // case-insensitive
        assert!(by_extension("xyz123").is_none());
    }
}
