// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Francisco José Raya García (Curro) y los colaboradores de Karbyx

//! ¿Hay una versión nueva? Se pregunta a GitHub por la última publicada del
//! repositorio. No se envía nada más que la petición.

use serde_json::Value;

/// La última versión publicada en `repo` (`https://github.com/dueño/nombre`),
/// si es más nueva que `current`.
pub fn newer(repo: &str, current: &str) -> Option<String> {
    let path = repo.strip_prefix("https://github.com/")?.trim_end_matches('/');
    let url = format!("https://api.github.com/repos/{path}/releases/latest");
    let mut r = crate::web::agent().get(&url).header("Accept", "application/vnd.github+json").call().ok()?;
    if r.status().as_u16() != 200 {
        return None;
    }
    let body = r.body_mut().with_config().limit(crate::web::BODY_MAX).read_to_string().ok()?;
    let v: Value = serde_json::from_str(&body).ok()?;
    let tag = v.get("tag_name")?.as_str()?;
    is_newer(tag, current).then(|| tag.trim_start_matches('v').to_string())
}

fn version(s: &str) -> Option<(u64, u64, u64)> {
    let mut p = s.trim().trim_start_matches('v').split(['.', '-', '+']).map(|n| n.parse::<u64>());
    Some((p.next()?.ok()?, p.next()?.ok()?, p.next().and_then(Result::ok).unwrap_or(0)))
}

fn is_newer(tag: &str, current: &str) -> bool {
    matches!((version(tag), version(current)), (Some(a), Some(b)) if a > b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("v0.3.0", "0.2.0"));
        assert!(is_newer("v0.10.0", "0.9.5"));
        assert!(is_newer("1.0", "0.9.9"));
        assert!(!is_newer("v0.2.0", "0.2.0"));
        assert!(!is_newer("v0.1.9", "0.2.0"));
        assert!(!is_newer("nightly", "0.2.0"));
        assert_eq!(newer("https://example.com/x", "0.1.0"), None, "solo GitHub");
    }
}
