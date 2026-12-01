// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Francisco José Raya García (Curro) y los colaboradores de Karbyx

//! Subagentes: el modelo puede encargar una tarea a otra instancia suya, con
//! el contexto limpio, que trabaja con las mismas herramientas (y los mismos
//! permisos) y le devuelve un informe. Los tipos que define un proyecto en
//! `.claude/agents/` o `.karbyx/agents/` (el formato de Claude Code) dan a
//! esa instancia sus instrucciones y, si lo dicen, menos herramientas.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// Nombre de la herramienta.
pub const TOOL: &str = "agent";
/// Tipo sin instrucciones propias.
pub const GENERAL: &str = "general";
const FILE_MAX: u64 = 64 * 1024;
const KINDS_MAX: usize = 30;

/// Un tipo de subagente.
#[derive(Debug, Clone, PartialEq)]
pub struct Kind {
    pub name: String,
    pub description: String,
    /// Herramientas de Karbyx que puede usar; `None`: todas.
    pub tools: Option<Vec<String>>,
    /// Sus instrucciones.
    pub prompt: String,
}

/// Los tipos de un proyecto. Nada que salga de él (enlaces).
pub fn kinds(root: Option<&Path>) -> Vec<Kind> {
    let Some(root) = root.and_then(|r| r.canonicalize().ok()) else { return Vec::new() };
    let mut out: Vec<Kind> = Vec::new();
    for d in [".karbyx/agents", ".claude/agents"] {
        let Ok(entries) = std::fs::read_dir(root.join(d)) else { continue };
        let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        files.sort();
        for f in files {
            if out.len() >= KINDS_MAX {
                break;
            }
            if let Some(k) = read(&f, &root).filter(|k| !out.iter().any(|o| o.name == k.name)) {
                out.push(k);
            }
        }
    }
    out
}

fn read(f: &Path, root: &Path) -> Option<Kind> {
    if f.extension()? != "md" {
        return None;
    }
    let real = f.canonicalize().ok()?;
    let meta = real.metadata().ok()?;
    if !real.starts_with(root) || !meta.is_file() || meta.len() > FILE_MAX {
        return None;
    }
    let text = std::fs::read_to_string(&real).ok()?.replace("\r\n", "\n");
    let (front, body) = match text.strip_prefix("---\n").and_then(|t| t.split_once("\n---")) {
        Some((f, b)) => (f.to_string(), b.trim_start_matches('-').trim().to_string()),
        None => (String::new(), text.trim().to_string()),
    };
    let mut name = f.file_stem()?.to_str()?.to_string();
    let (mut description, mut tools) = (String::new(), None::<Vec<String>>);
    let mut list: Option<&str> = None;
    for l in front.lines() {
        if let (Some(key), Some(item)) = (list, l.trim_start().strip_prefix("- ")) {
            if key == "tools" {
                tools.get_or_insert_with(Vec::new).push(clean(item));
            }
            continue;
        }
        list = None;
        let Some((k, v)) = l.split_once(':') else { continue };
        let v = v.trim();
        match k.trim() {
            "name" if !v.is_empty() => name = clean(v),
            "description" => description = clean(v),
            "tools" if v.is_empty() => list = Some("tools"),
            "tools" => {
                tools =
                    Some(v.trim_matches(['[', ']']).split(',').map(clean).filter(|t| !t.is_empty()).collect())
            }
            _ => {}
        }
    }
    let name: String = name.to_lowercase().replace(['_', ' '], "-");
    if name == GENERAL || !crate::know::valid_name(&name) {
        return None;
    }
    let tools = tools.map(|t| t.iter().filter_map(|t| ours(t)).map(str::to_string).collect());
    Some(Kind { name, description, tools, prompt: body })
}

fn clean(s: &str) -> String {
    s.trim().trim_matches(['"', '\'']).trim().to_string()
}

/// La herramienta de Karbyx que corresponde a una de Claude Code (o la misma).
fn ours(t: &str) -> Option<&'static str> {
    Some(match t {
        "Read" | "read" => "read",
        "Grep" | "search" => "search",
        "Glob" | "find" => "find",
        "LS" | "list" => "list",
        "Bash" | "bash" => "bash",
        "Edit" | "MultiEdit" | "edit" => "edit",
        "Write" | "write" => "write",
        "WebFetch" | "fetch" => "fetch",
        "WebSearch" | "web_search" => "web_search",
        "Skill" | "skill" => "skill",
        _ => return None,
    })
}

/// La definición para el modelo, con los tipos disponibles.
pub fn definition(kinds: &[Kind]) -> Value {
    let mut types = vec![format!("{GENERAL}: no special instructions, all your tools")];
    types.extend(kinds.iter().map(|k| format!("{}: {}", k.name, k.description)));
    let names: Vec<&str> = std::iter::once(GENERAL).chain(kinds.iter().map(|k| k.name.as_str())).collect();
    json!({"type": "function", "function": {"name": TOOL,
        "description": format!(
            "Hand a self-contained task to a subagent: another instance of you with a fresh, empty context and the same tools, \
             that works on its own and returns only a report. Use it for broad searches, for independent parts of a big task, \
             or when one of the types below fits. It cannot see this conversation: give it everything it needs in `prompt`. \
             Its actions still need the user's permission. Types:\n- {}", types.join("\n- ")),
        "parameters": {"type": "object", "properties": {
            "description": {"type": "string", "description": "What it does, in 3 to 6 words"},
            "prompt": {"type": "string", "description": "The full task, with all the context it needs, and what to report"},
            "type": {"type": "string", "enum": names, "description": "Which subagent"}},
            "required": ["description", "prompt"]}}})
}

/// Herramientas para un subagente: ni encargar (no hay subagentes de
/// subagentes) ni tocar la memoria; y, si su tipo lo dice, solo las suyas.
pub fn allowed(name: &str, kind: Option<&Kind>) -> bool {
    if matches!(name, TOOL | "remember" | "forget" | "save_skill") {
        return false;
    }
    match kind.and_then(|k| k.tools.as_ref()) {
        Some(t) => t.iter().any(|t| t == name),
        None => true,
    }
}

/// Lo que se añade a su mensaje del sistema.
pub fn system(kind: Option<&Kind>) -> String {
    let mut s = "\n\nYou are a subagent. Another agent gave you a task, and only your final message reaches it: \
                 work on your own without asking questions, and end with a clear, complete report of what you found or \
                 changed (with file paths), and what you could not do."
        .to_string();
    if let Some(k) = kind.filter(|k| !k.prompt.is_empty()) {
        s.push_str(&format!("\n\nYour instructions ({}):\n{}", k.name, k.prompt));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_claude_agents() {
        let d = std::env::temp_dir().join(format!("karbyx-subagentes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join(".claude/agents")).unwrap();
        std::fs::create_dir_all(d.join(".karbyx/agents")).unwrap();
        std::fs::write(
            d.join(".claude/agents/revisor.md"),
            "---\nname: code-reviewer\ndescription: \"Revisa el código\"\ntools: Read, Grep, Glob, Task\nmodel: sonnet\n---\n\nEres un revisor exigente.\n",
        )
        .unwrap();
        std::fs::write(
            d.join(".claude/agents/tests.md"),
            "---\ndescription: Escribe tests\ntools:\n  - Bash\n  - Edit\n---\nHaz tests.",
        )
        .unwrap();
        std::fs::write(
            d.join(".karbyx/agents/tests.md"),
            "---\ndescription: El del proyecto manda\n---\nOtro.",
        )
        .unwrap();
        std::fs::write(d.join(".claude/agents/general.md"), "No vale: es el nombre del general.").unwrap();
        let k = kinds(Some(&d));
        assert_eq!(k.len(), 2, "{k:?}");
        let tests = k.iter().find(|k| k.name == "tests").unwrap();
        assert_eq!(tests.description, "El del proyecto manda", ".karbyx manda");
        let r = k.iter().find(|k| k.name == "code-reviewer").unwrap();
        assert_eq!(r.description, "Revisa el código");
        assert_eq!(r.tools.as_deref(), Some(&["read".to_string(), "search".into(), "find".into()][..]));
        assert_eq!(r.prompt, "Eres un revisor exigente.");
        assert!(allowed("read", Some(r)) && !allowed("bash", Some(r)));
        assert!(allowed("bash", None) && !allowed(TOOL, None) && !allowed("remember", None));
        let def = definition(&k).to_string();
        assert!(def.contains("code-reviewer: Revisa el código") && def.contains("\"general\""), "{def}");
        assert!(system(Some(r)).contains("Eres un revisor exigente."));
        let _ = std::fs::remove_dir_all(&d);
    }
}
