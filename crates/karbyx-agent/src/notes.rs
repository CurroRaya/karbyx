// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Francisco José Raya García (Curro) y los colaboradores de Karbyx

//! Las notas de un proyecto para el modelo: `AGENTS.md` y `CLAUDE.md`, los de
//! la raíz al empezar y los de cada subcarpeta cuando trabaja en ella, con los
//! archivos que importan con `@ruta`. Como en Claude Code y Codex, para que un
//! proyecto preparado para ellos funcione igual aquí.
//!
//! Nada sale del proyecto: ni enlaces que apunten fuera, ni importaciones de
//! fuera, ni archivos que suelen tener claves.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Los archivos de notas, por orden.
pub const FILES: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];
/// Tamaño máximo de un archivo que se lee.
const FILE_MAX: u64 = 256 * 1024;
/// Importaciones dentro de importaciones, como mucho.
const DEPTH_MAX: usize = 5;

/// Las notas de una carpeta del proyecto, con sus importaciones, en `max`
/// caracteres como mucho. `seen`: archivos ya incluidos (no se repiten).
pub fn of_dir(root: &Path, dir: &Path, max: usize, seen: &mut HashSet<PathBuf>) -> String {
    let mut out = String::new();
    let rel = dir.strip_prefix(root).ok().filter(|r| !r.as_os_str().is_empty());
    for name in FILES {
        let Some(file) = inside(root, &dir.join(name)) else { continue };
        let mut parts = Vec::new();
        collect(root, &file, 0, seen, &mut parts);
        for (path, text) in parts {
            let shown = path.strip_prefix(root).unwrap_or(&path).display().to_string();
            let title = match (rel, path == file) {
                (None, true) => format!("Project notes ({name})"),
                (Some(r), true) => format!("Notes for {}/ ({name})", r.display()),
                (_, false) => format!("Imported by the notes ({shown})"),
            };
            out.push_str(&format!("\n{title}:\n{}\n", text.trim_end()));
        }
    }
    cut(out, max)
}

/// Carpetas entre la raíz (sin ella) y `path`, de arriba abajo. `path` puede
/// ser un archivo o una carpeta; fuera del proyecto no hay ninguna.
pub fn dirs_to(root: &Path, path: &Path) -> Vec<PathBuf> {
    let Ok(p) = path.canonicalize() else { return Vec::new() };
    let dir = if p.is_dir() { p } else { p.parent().map(Path::to_path_buf).unwrap_or_default() };
    if !dir.starts_with(root) {
        return Vec::new();
    }
    let mut v: Vec<PathBuf> = dir.ancestors().take_while(|d| *d != root).map(Path::to_path_buf).collect();
    v.reverse();
    v
}

/// Ruta real de un archivo normal del proyecto que se puede leer.
fn inside(root: &Path, p: &Path) -> Option<PathBuf> {
    let meta = p.symlink_metadata().ok()?;
    if !meta.is_file() || meta.len() > FILE_MAX || crate::tools::looks_secret(p) {
        return None;
    }
    let real = p.canonicalize().ok()?;
    real.starts_with(root).then_some(real)
}

/// Un archivo y lo que importa, en orden, sin repetir.
fn collect(
    root: &Path,
    file: &Path,
    depth: usize,
    seen: &mut HashSet<PathBuf>,
    out: &mut Vec<(PathBuf, String)>,
) {
    if depth > DEPTH_MAX || !seen.insert(file.to_path_buf()) {
        return;
    }
    let Ok(text) = std::fs::read_to_string(file) else { return };
    let base = file.parent().unwrap_or(root).to_path_buf();
    let imports = imports(&text);
    out.push((file.to_path_buf(), text));
    for i in imports {
        if let Some(p) = inside(root, &base.join(&i)) {
            collect(root, &p, depth + 1, seen, out);
        }
    }
}

/// Las `@ruta` de un texto, fuera de los bloques y trozos de código.
fn imports(text: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let mut code = false;
        let mut prev = ' ';
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c == '`' {
                code = !code;
            } else if c == '@' && !code && (prev.is_whitespace() || "([".contains(prev)) {
                let word: String =
                    chars[i + 1..].iter().take_while(|c| !c.is_whitespace() && **c != '`').collect();
                let word = word.trim_end_matches(['.', ',', ';', ':', ')', ']', '!', '?']);
                // Nada de rutas de casa ni absolutas: solo lo del proyecto.
                if !word.is_empty()
                    && !word.starts_with(['~', '/'])
                    && (word.contains('/') || word.contains('.'))
                {
                    v.push(word.to_string());
                }
                i += word.chars().count();
            }
            prev = c;
            i += 1;
        }
    }
    v
}

fn cut(s: String, max: usize) -> String {
    let n = s.chars().count();
    if n <= max {
        return s;
    }
    let kept: String = s.chars().take(max).collect();
    format!("{kept}\n[Cut: {} more characters. Read the notes files to see the rest.]\n", n - max)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "karbyx-notas-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("web/src")).unwrap();
        d.canonicalize().unwrap()
    }

    #[test]
    fn finds_imports_outside_code() {
        let t = "Lee @docs/estilo.md y @README.md.\nCorreo: yo@ejemplo.es\n`@no/esto.md`\n```\n@tampoco.md\n```\nVer (@a/b.md) y @~/secreto.md @/etc/passwd";
        assert_eq!(imports(t), ["docs/estilo.md", "README.md", "a/b.md"]);
    }

    #[test]
    fn root_notes_with_both_files_and_imports() {
        let d = project();
        std::fs::create_dir_all(d.join("docs")).unwrap();
        std::fs::write(d.join("AGENTS.md"), "Usa tabs. Mira @docs/estilo.md\n").unwrap();
        std::fs::write(d.join("CLAUDE.md"), "@AGENTS.md\nY los tests con make test.\n").unwrap();
        std::fs::write(d.join("docs/estilo.md"), "Nombres en español. @../AGENTS.md\n").unwrap();
        std::fs::write(d.join(".env"), "CLAVE=1").unwrap();
        std::fs::write(d.join("docs/x.md"), "@../.env").unwrap();
        let mut seen = HashSet::new();
        let n = of_dir(&d, &d, 10_000, &mut seen);
        assert!(n.contains("Project notes (AGENTS.md):\nUsa tabs."), "{n}");
        assert!(n.contains("Imported by the notes (docs/estilo.md):\nNombres en español."), "{n}");
        assert!(n.contains("Project notes (CLAUDE.md):\n@AGENTS.md\nY los tests"), "{n}");
        assert_eq!(n.matches("Usa tabs").count(), 1, "sin repetir: {n}");
        assert!(!n.contains("CLAVE"));
        let short = of_dir(&d, &d, 20, &mut HashSet::new());
        assert!(short.contains("[Cut:"), "{short}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn notes_of_subfolders() {
        let d = project();
        std::fs::write(d.join("web/AGENTS.md"), "En web, npm.\n").unwrap();
        std::fs::write(d.join("web/src/a.ts"), "x").unwrap();
        assert_eq!(dirs_to(&d, &d.join("web/src/a.ts")), [d.join("web"), d.join("web/src")]);
        assert!(dirs_to(&d, &d.join("nada.txt")).is_empty());
        assert!(dirs_to(&d, Path::new("/etc/hosts")).is_empty());
        let mut seen = HashSet::new();
        let n = of_dir(&d, &d.join("web"), 1000, &mut seen);
        assert!(n.contains("Notes for web/ (AGENTS.md):\nEn web, npm."), "{n}");
        assert_eq!(of_dir(&d, &d.join("web"), 1000, &mut seen), "", "una vez");
        // Un enlace que sale del proyecto no se sigue.
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc/hosts", d.join("web/src/CLAUDE.md")).unwrap();
            assert_eq!(of_dir(&d, &d.join("web/src"), 1000, &mut HashSet::new()), "");
        }
        let _ = std::fs::remove_dir_all(&d);
    }
}
