//! Headless software renderer used by the CLI `preview` command.
//!
//! Quality choices that matter for inspecting real Source models:
//! - Z-buffered triangles with perspective-correct UV/normal/depth
//! - smooth vertex-normal lighting (key + fill + hemisphere ambient)
//! - linear-light shading, sRGB output and automatic exposure so dark
//!   game textures remain readable
//! - bilinear texture filtering and 2x supersampling

use crate::viewer::SmdMesh;
use anyhow::Result;
use std::io::BufWriter;

#[derive(Debug, Clone, Copy)]
pub struct RenderOptions {
    pub width: u32,
    pub height: u32,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            width: 1024,
            height: 768,
            yaw: 2.4,
            pitch: 0.35,
            zoom: 1.0,
        }
    }
}

fn fallback_color(material: &str) -> [u8; 3] {
    let mut h: u32 = 2166136261;
    for b in material.as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(16777619);
    }
    let hue = (h % 360) as f32 / 60.0;
    let x = 1.0 - (hue % 2.0 - 1.0).abs();
    let (r, g, b) = match hue as u32 {
        0 => (1.0, x, 0.0),
        1 => (x, 1.0, 0.0),
        2 => (0.0, 1.0, x),
        3 => (0.0, x, 1.0),
        4 => (x, 0.0, 1.0),
        _ => (1.0, 0.0, x),
    };
    [
        ((0.62 + (r - 0.5) * 0.35) * 255.0) as u8,
        ((0.66 + (g - 0.5) * 0.35) * 255.0) as u8,
        ((0.72 + (b - 0.5) * 0.35) * 255.0) as u8,
    ]
}

fn srgb_to_linear(c: u8) -> f32 {
    let v = c as f32 / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let s = if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1e-8 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn sample_bilinear(tex: &crate::texture::TextureImage, u: f32, v: f32) -> [u8; 3] {
    if tex.width == 0 || tex.height == 0 {
        return [128, 128, 128];
    }
    let w = tex.width as i32;
    let h = tex.height as i32;
    let uf = u.rem_euclid(1.0) * tex.width as f32 - 0.5;
    let vf = v.rem_euclid(1.0) * tex.height as f32 - 0.5;
    let x0 = uf.floor() as i32;
    let y0 = vf.floor() as i32;
    let fx = uf - x0 as f32;
    let fy = vf - y0 as f32;
    let px = |x: i32, y: i32| -> [u8; 3] {
        let xx = x.rem_euclid(w) as usize;
        let yy = y.rem_euclid(h) as usize;
        tex.pixels
            .get(yy * tex.width as usize + xx)
            .copied()
            .unwrap_or([128, 128, 128])
    };
    let c00 = px(x0, y0);
    let c10 = px(x0 + 1, y0);
    let c01 = px(x0, y0 + 1);
    let c11 = px(x0 + 1, y0 + 1);
    let mut out = [0u8; 3];
    for c in 0..3 {
        let top = c00[c] as f32 * (1.0 - fx) + c10[c] as f32 * fx;
        let bot = c01[c] as f32 * (1.0 - fx) + c11[c] as f32 * fx;
        out[c] = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
    }
    out
}

fn bg_color(w: usize, h: usize, x: usize, y: usize) -> [u8; 3] {
    let _ = (w, x);
    let t = y as f32 / (h.saturating_sub(1).max(1)) as f32;
    [
        (20.0 + 10.0 * t) as u8,
        (23.0 + 12.0 * t) as u8,
        (30.0 + 15.0 * t) as u8,
    ]
}

struct RawRender {
    hdr: Vec<[f32; 3]>,
    covered: Vec<bool>,
    exposure: f32,
    w: usize,
    h: usize,
}

fn render_raw(
    mesh: &SmdMesh,
    tris: &[[[f32; 3]; 3]],
    opts: RenderOptions,
    w: usize,
    h: usize,
) -> RawRender {
    let mut hdr = vec![[0.0f32; 3]; w * h];
    let mut covered = vec![false; w * h];
    if tris.is_empty() {
        return RawRender {
            hdr,
            covered,
            exposure: 1.0,
            w,
            h,
        };
    }
    let radius = mesh.radius.max(0.001);
    let center = mesh.center;
    let (sy, cy) = opts.yaw.sin_cos();
    let (sp, cp) = opts.pitch.sin_cos();

    // Source models are Z-up. Convert to Y-up render space so the
    // camera orbit matches how the model stands in game.
    let rotate_dir = |p: [f32; 3]| -> [f32; 3] {
        let x = p[0];
        let y = p[2];
        let z = p[1];
        let x1 = x * cy + z * sy;
        let z1 = -x * sy + z * cy;
        let y2 = y * cp - z1 * sp;
        let z2 = y * sp + z1 * cp;
        [x1, y2, z2]
    };
    let to_view = |p: [f32; 3]| -> [f32; 3] {
        rotate_dir([p[0] - center[0], p[1] - center[1], p[2] - center[2]])
    };

    let cam_dist = radius * 4.5;
    let fit = (w.min(h) as f32 * 0.5) / (radius * 1.32) * opts.zoom.clamp(0.02, 64.0);
    let focal = fit * cam_dist;
    let cx = w as f32 * 0.5;
    let cy_screen = h as f32 * 0.5;
    let key_light = normalize([-0.38, 0.62, 0.72]);
    let fill_light = normalize([0.62, 0.18, 0.55]);
    let mut zbuf = vec![f32::NEG_INFINITY; w * h];

    for (ti, tri) in tris.iter().enumerate() {
        let mut v = [[0.0f32; 3]; 3];
        for i in 0..3 {
            v[i] = to_view(tri[i]);
        }
        let mut pts = [[0.0f32; 2]; 3];
        let mut invw = [0.0f32; 3];
        let mut zs = [0.0f32; 3];
        let mut near = false;
        for i in 0..3 {
            let wcam = cam_dist - v[i][2];
            if wcam <= radius * 0.05 {
                near = true;
                break;
            }
            invw[i] = 1.0 / wcam;
            zs[i] = v[i][2];
            pts[i] = [
                cx + v[i][0] * focal * invw[i],
                cy_screen - v[i][1] * focal * invw[i],
            ];
        }
        if near {
            continue;
        }
        let area = (pts[1][0] - pts[0][0]) * (pts[2][1] - pts[0][1])
            - (pts[1][1] - pts[0][1]) * (pts[2][0] - pts[0][0]);
        if area.abs() < 1e-6 {
            continue;
        }
        // Backface culling (Source models are single-sided).
        if area < 0.0 {
            continue;
        }
        let face_n = normalize(cross(
            [v[1][0] - v[0][0], v[1][1] - v[0][1], v[1][2] - v[0][2]],
            [v[2][0] - v[0][0], v[2][1] - v[0][1], v[2][2] - v[0][2]],
        ));
        let normals: [[f32; 3]; 3] = match mesh.normals.get(ti) {
            Some(n) => [rotate_dir(n[0]), rotate_dir(n[1]), rotate_dir(n[2])],
            None => [face_n; 3],
        };
        let use_normals = normals.iter().any(|n| dot(*n, *n) > 1e-8);
        let material = mesh
            .materials
            .get(ti)
            .cloned()
            .unwrap_or_else(|| "default".to_string());
        let tex = mesh.textures.get(&material);
        let fallback = fallback_color(&material);
        let uv = mesh.uv.get(ti).copied().unwrap_or([[0.0; 2]; 3]);

        let min_x = pts[0][0].min(pts[1][0]).min(pts[2][0]).floor().max(0.0) as i32;
        let max_x = pts[0][0]
            .max(pts[1][0])
            .max(pts[2][0])
            .ceil()
            .min(w as f32 - 1.0) as i32;
        let min_y = pts[0][1].min(pts[1][1]).min(pts[2][1]).floor().max(0.0) as i32;
        let max_y = pts[0][1]
            .max(pts[1][1])
            .max(pts[2][1])
            .ceil()
            .min(h as f32 - 1.0) as i32;
        if max_x < min_x || max_y < min_y {
            continue;
        }
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let w0 = (pts[1][0] - pts[0][0]) * (py - pts[0][1])
                    - (pts[1][1] - pts[0][1]) * (px - pts[0][0]);
                let w1 = (pts[2][0] - pts[1][0]) * (py - pts[1][1])
                    - (pts[2][1] - pts[1][1]) * (px - pts[1][0]);
                let w2 = (pts[0][0] - pts[2][0]) * (py - pts[2][1])
                    - (pts[0][1] - pts[2][1]) * (px - pts[2][0]);
                let (b0, b1, b2) = if area > 0.0 {
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    (w1 / area, w2 / area, w0 / area)
                } else {
                    if w0 > 0.0 || w1 > 0.0 || w2 > 0.0 {
                        continue;
                    }
                    (w1 / area, w2 / area, w0 / area)
                };
                let denom = b0 * invw[0] + b1 * invw[1] + b2 * invw[2];
                if denom.abs() < 1e-12 {
                    continue;
                }
                let c0 = b0 * invw[0] / denom;
                let c1 = b1 * invw[1] / denom;
                let c2 = b2 * invw[2] / denom;
                let z = c0 * zs[0] + c1 * zs[1] + c2 * zs[2];
                let idx = y as usize * w + x as usize;
                if z <= zbuf[idx] {
                    continue;
                }
                zbuf[idx] = z;
                let u = c0 * uv[0][0] + c1 * uv[1][0] + c2 * uv[2][0];
                let v_coord = c0 * uv[0][1] + c1 * uv[1][1] + c2 * uv[2][1];
                let base = match tex {
                    Some(t) => sample_bilinear(t, u, 1.0 - v_coord),
                    None => fallback,
                };
                let mut n = if use_normals {
                    normalize([
                        c0 * normals[0][0] + c1 * normals[1][0] + c2 * normals[2][0],
                        c0 * normals[0][1] + c1 * normals[1][1] + c2 * normals[2][1],
                        c0 * normals[0][2] + c1 * normals[1][2] + c2 * normals[2][2],
                    ])
                } else {
                    face_n
                };
                if n[2] < 0.0 {
                    n = [-n[0], -n[1], -n[2]];
                }
                let hemi = 0.5 + 0.5 * n[1];
                let key_term = dot(n, key_light).max(0.0);
                let fill_term = dot(n, fill_light).max(0.0);
                let light = 0.46 + 0.16 * hemi + 0.68 * key_term + 0.30 * fill_term;
                hdr[idx] = [
                    srgb_to_linear(base[0]) * light,
                    srgb_to_linear(base[1]) * light,
                    srgb_to_linear(base[2]) * light,
                ];
                covered[idx] = true;
            }
        }
    }
    // Automatic exposure: center the mean covered luminance around a
    // pleasant mid-tone so very dark game textures stay readable while
    // bright textures do not clip immediately.
    let mut sum = 0.0f32;
    let mut count = 0usize;
    for (i, c) in hdr.iter().enumerate() {
        if covered[i] {
            let y = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
            sum += y;
            count += 1;
        }
    }
    let mean = if count > 0 { sum / count as f32 } else { 0.15 };
    let exposure = (0.24 / mean.max(0.0005)).clamp(0.7, 7.0);
    RawRender {
        hdr,
        covered,
        exposure,
        w,
        h,
    }
}

fn to_rgba8(raw: &RawRender) -> Vec<u8> {
    let mut out = vec![0u8; raw.w * raw.h * 4];
    for y in 0..raw.h {
        for x in 0..raw.w {
            let i = y * raw.w + x;
            let o = i * 4;
            let c = if raw.covered[i] {
                let h = raw.hdr[i];
                let e = raw.exposure;
                [
                    linear_to_srgb(h[0] * e),
                    linear_to_srgb(h[1] * e),
                    linear_to_srgb(h[2] * e),
                ]
            } else {
                bg_color(raw.w, raw.h, x, y)
            };
            out[o] = c[0];
            out[o + 1] = c[1];
            out[o + 2] = c[2];
            out[o + 3] = 255;
        }
    }
    out
}

pub fn render_mesh(mesh: &SmdMesh, tris: &[[[f32; 3]; 3]], opts: RenderOptions) -> Vec<u8> {
    let w = opts.width.clamp(16, 8192) as usize;
    let h = opts.height.clamp(16, 8192) as usize;
    let ss = if w >= 160 && h >= 160 { 2usize } else { 1usize };
    let iw = w * ss;
    let ih = h * ss;
    let raw = render_raw(mesh, tris, opts, iw, ih);
    let rgba = to_rgba8(&raw);
    if ss == 1 {
        return rgba;
    }
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0u32; 4];
            for dy in 0..ss {
                for dx in 0..ss {
                    let i = ((y * ss + dy) * iw + (x * ss + dx)) * 4;
                    acc[0] += rgba[i] as u32;
                    acc[1] += rgba[i + 1] as u32;
                    acc[2] += rgba[i + 2] as u32;
                    acc[3] += rgba[i + 3] as u32;
                }
            }
            let n = (ss * ss) as u32;
            let o = (y * w + x) * 4;
            out[o] = (acc[0] / n) as u8;
            out[o + 1] = (acc[1] / n) as u8;
            out[o + 2] = (acc[2] / n) as u8;
            out[o + 3] = (acc[3] / n) as u8;
        }
    }
    out
}

pub fn save_png(path: &std::path::Path, width: u32, height: u32, rgba: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let file = std::fs::File::create(path)?;
    let w = BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(rgba)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simple_mesh() -> SmdMesh {
        let mut m = SmdMesh::default();
        m.materials = vec!["mat_test".to_string()];
        m.normals = vec![[[0.0, 0.0, 1.0]; 3]];
        m.uv = vec![[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]];
        m.center = [0.0, 0.0, 0.0];
        m.radius = 1.0;
        m.tris = vec![[[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]]];
        m
    }

    #[test]
    fn render_writes_opaque_png_with_drawn_triangle() {
        let mesh = simple_mesh();
        let opts = RenderOptions {
            width: 64,
            height: 48,
            ..Default::default()
        };
        let img = render_mesh(&mesh, &mesh.tris, opts);
        assert_eq!(img.len(), 64 * 48 * 4);
        assert!(img.chunks_exact(4).all(|p| p[3] == 255));
        let centre = ((24 * 64) + 32) * 4;
        let bg = img[..4].to_vec();
        assert_ne!(&img[centre..centre + 3], &bg[..3], "triangle not drawn");
        let dir = std::env::temp_dir().join(format!("crowbarrs-render-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("out.png");
        save_png(&path, 64, 48, &img).unwrap();
        let data = std::fs::read(&path).unwrap();
        assert!(data.starts_with(&[0x89, b'P', b'N', b'G']));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn render_handles_empty_mesh_and_out_of_range_zoom() {
        let mesh = SmdMesh::default();
        let img = render_mesh(
            &mesh,
            &[],
            RenderOptions {
                width: 16,
                height: 16,
                zoom: 999.0,
                ..Default::default()
            },
        );
        assert_eq!(img.len(), 16 * 16 * 4);
        assert!(img.chunks_exact(4).all(|p| p[3] == 255));
    }
}
