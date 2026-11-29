//! Formatting helpers and the runtime-drawn app icon (no image decoder needed).

use slint::{Rgba8Pixel, SharedPixelBuffer};

pub fn bytes(n: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{n} B")
    } else if v >= 100.0 {
        format!("{v:.0} {}", UNITS[u])
    } else if v >= 10.0 {
        format!("{v:.1} {}", UNITS[u])
    } else {
        format!("{v:.2} {}", UNITS[u])
    }
}

pub fn rate(n: u64) -> String {
    format!("{}/s", bytes(n))
}

// The Android launcher icon (gauge arc + down/up arrows), in its 108-unit adaptive-icon space.
// Keep in sync with packaging/make_icons.py.
const BG: [f32; 3] = [52.0, 120.0, 246.0];
const CROP: (f32, f32) = (14.0, 80.0);
const ARC_C: (f32, f32) = (54.0, 55.43);
const ARC_R: f32 = 21.6;
const ARC_W: f32 = 2.7;
const ARROWS: [((f32, f32), (f32, f32)); 6] = [
    ((49.68, 48.24), (49.68, 62.64)),
    ((45.0, 57.96), (49.68, 62.64)),
    ((49.68, 62.64), (54.36, 57.96)),
    ((58.32, 62.64), (58.32, 48.24)),
    ((53.64, 52.92), (58.32, 48.24)),
    ((58.32, 48.24), (63.0, 52.92)),
];

fn seg_dist(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
}

fn on_arc(p: (f32, f32), from: f32, to: f32) -> bool {
    let (dx, dy) = (p.0 - ARC_C.0, p.1 - ARC_C.1);
    let ang = dy.atan2(dx).to_degrees().rem_euclid(360.0);
    let within = if from <= to { (from..=to).contains(&ang) } else { ang >= from || ang <= to };
    let cap = |deg: f32| {
        let r = deg.to_radians();
        let e = (ARC_C.0 + ARC_R * r.cos(), ARC_C.1 + ARC_R * r.sin());
        (p.0 - e.0).powi(2) + (p.1 - e.1).powi(2) <= ARC_W * ARC_W
    };
    (within && ((dx * dx + dy * dy).sqrt() - ARC_R).abs() <= ARC_W) || cap(from) || cap(to)
}

/// Colour at unit coordinates, or `None` outside the rounded square.
fn sample(x: f32, y: f32) -> Option<[f32; 3]> {
    let r = 0.22;
    let (cx, cy) = (x.clamp(r, 1.0 - r), y.clamp(r, 1.0 - r));
    if (x - cx).powi(2) + (y - cy).powi(2) > r * r {
        return None;
    }
    let p = (CROP.0 + x * CROP.1, CROP.0 + y * CROP.1);
    let white = [255.0; 3];
    if (p.0 - 75.52).powi(2) + (p.1 - 53.56).powi(2) <= 1.62 * 1.62 {
        return Some(BG);
    }
    if on_arc(p, 135.0, 355.0) || ARROWS.iter().any(|&(a, b)| seg_dist(p, a, b) <= 1.44) {
        return Some(white);
    }
    if on_arc(p, 355.0, 45.0) {
        let k = 0x52 as f32 / 255.0;
        return Some([0, 1, 2].map(|i| BG[i] * (1.0 - k) + 255.0 * k));
    }
    Some(BG)
}

pub fn icon(size: u32) -> SharedPixelBuffer<Rgba8Pixel> {
    const SS: u32 = 4;
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(size, size);
    let px = buf.make_mut_slice();
    for j in 0..size {
        for i in 0..size {
            let (mut c, mut n) = ([0f32; 3], 0u32);
            for sj in 0..SS {
                for si in 0..SS {
                    let x = (i as f32 + (si as f32 + 0.5) / SS as f32) / size as f32;
                    let y = (j as f32 + (sj as f32 + 0.5) / SS as f32) / size as f32;
                    if let Some(s) = sample(x, y) {
                        for k in 0..3 {
                            c[k] += s[k];
                        }
                        n += 1;
                    }
                }
            }
            if n > 0 {
                let ch = |k: usize| (c[k] / n as f32).round() as u8;
                px[(j * size + i) as usize] =
                    Rgba8Pixel { r: ch(0), g: ch(1), b: ch(2), a: (n * 255 / (SS * SS)) as u8 };
            }
        }
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(1536), "1.50 KB");
        assert_eq!(bytes(15 * 1024 * 1024), "15.0 MB");
        assert_eq!(bytes(300 * 1024 * 1024 * 1024), "300 GB");
        assert_eq!(rate(2048), "2.00 KB/s");
    }

    #[test]
    fn icon_has_both_colors() {
        let b = icon(32);
        let s = b.as_slice();
        assert_eq!(s[0].a, 0);
        assert!(s.iter().any(|p| p.a == 255 && p.r == 255 && p.g == 255));
        assert!(s.iter().any(|p| p.a == 255 && p.r == 52 && p.g == 120 && p.b == 246));
    }
}
