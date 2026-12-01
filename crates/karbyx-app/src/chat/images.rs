// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Francisco José Raya García (Curro) y los colaboradores de Karbyx

//! Imágenes para el modelo: pegadas (⌘V) o arrastradas a la ventana. Se
//! reducen si son grandes (con `sips`, de macOS) y van como PNG en `data:`.

use std::path::Path;

/// Lado máximo, en píxeles: más no lo aprovecha el modelo y gasta contexto.
const SIDE_MAX: u32 = 1568;
/// Tamaño máximo del archivo que se acepta.
const FILE_MAX: u64 = 30 << 20;
/// Imágenes por mensaje, como mucho.
pub const PER_MESSAGE: usize = 6;

/// Una imagen lista para enviar.
#[derive(Debug, Clone, PartialEq)]
pub struct Attached {
    /// `data:image/png;base64,...`
    pub url: String,
    pub w: u32,
    pub h: u32,
}

impl Attached {
    pub fn label(&self) -> String {
        format!("{}×{}", self.w, self.h)
    }
}

/// Una imagen del portapapeles (RGBA, fila a fila).
pub fn from_rgba(w: u32, h: u32, rgba: &[u8]) -> Result<Attached, String> {
    let mut png = Vec::new();
    {
        let mut e = png::Encoder::new(&mut png, w, h);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let mut wr = e.write_header().map_err(|e| e.to_string())?;
        wr.write_image_data(rgba).map_err(|e| e.to_string())?;
    }
    finish(png, w, h)
}

/// Un archivo de imagen (PNG, JPEG, HEIC, GIF, WebP...): se convierte a PNG.
pub fn from_file(path: &Path) -> Result<Attached, String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > FILE_MAX {
        return Err("no es una imagen que se pueda usar".into());
    }
    let dir = scratch()?;
    let out = dir.path.join("img.png");
    sips(&[std::ffi::OsStr::new("-s"), "format".as_ref(), "png".as_ref(), path.as_os_str()], &out)?;
    let png = std::fs::read(&out).map_err(|e| e.to_string())?;
    let (w, h) = size(&png).ok_or("no es una imagen que se pueda usar")?;
    finish(png, w, h)
}

/// Reduce si hace falta y la pasa a `data:`.
fn finish(png: Vec<u8>, w: u32, h: u32) -> Result<Attached, String> {
    let (png, w, h) = if w.max(h) > SIDE_MAX {
        let dir = scratch()?;
        let (src, out) = (dir.path.join("grande.png"), dir.path.join("img.png"));
        std::fs::write(&src, &png).map_err(|e| e.to_string())?;
        sips(&["-Z".as_ref(), SIDE_MAX.to_string().as_ref(), src.as_os_str()], &out)?;
        let small = std::fs::read(&out).map_err(|e| e.to_string())?;
        let (w, h) = size(&small).ok_or("no se pudo reducir")?;
        (small, w, h)
    } else {
        (png, w, h)
    };
    Ok(Attached { url: format!("data:image/png;base64,{}", base64(&png)), w, h })
}

fn sips(args: &[&std::ffi::OsStr], out: &Path) -> Result<(), String> {
    let o = std::process::Command::new("/usr/bin/sips")
        .args(args)
        .arg("--out")
        .arg(out)
        .output()
        .map_err(|e| format!("no se pudo usar sips: {e}"))?;
    if o.status.success() && out.exists() { Ok(()) } else { Err("no es una imagen que se pueda usar".into()) }
}

/// Ancho y alto de un PNG.
fn size(png: &[u8]) -> Option<(u32, u32)> {
    let d = png::Decoder::new(std::io::Cursor::new(png)).read_info().ok()?;
    let i = d.info();
    Some((i.width, i.height))
}

/// Carpeta temporal propia, que se borra sola.
struct Scratch {
    path: std::path::PathBuf,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn scratch() -> Result<Scratch, String> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "karbyx-img-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    Ok(Scratch { path })
}

fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                s.push(T[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

/// Si un archivo parece una imagen, por su extensión.
pub fn is_image(p: &Path) -> bool {
    let e = p.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    matches!(e.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "heic" | "tiff" | "tif" | "bmp")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_base64() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"M"), "TQ==");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64("año".as_bytes()), "YcOxbw==");
    }

    #[test]
    fn small_and_big_images() {
        let a = from_rgba(2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]).unwrap();
        assert_eq!((a.w, a.h, a.label().as_str()), (2, 1, "2×1"));
        assert!(a.url.starts_with("data:image/png;base64,iVBOR"));
        // Una grande se reduce con sips (macOS).
        if cfg!(target_os = "macos") && Path::new("/usr/bin/sips").exists() {
            let (w, h) = (3000u32, 1000u32);
            let big = from_rgba(w, h, &vec![128; (w * h * 4) as usize]).unwrap();
            assert_eq!(big.w, SIDE_MAX, "el lado largo se reduce");
            assert!((520..=524).contains(&big.h), "y conserva la proporción: {}", big.h);
        }
        assert!(is_image(Path::new("a.JPG")) && !is_image(Path::new("a.txt")));
    }
}
