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

fn tri(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let s = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| (p.0 - r.0) * (q.1 - r.1) - (q.0 - r.0) * (p.1 - r.1);
    let (d1, d2, d3) = (s(p, a, b), s(p, b, c), s(p, c, a));
    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(neg && pos)
}

/// 0 = transparent, 1 = accent, 2 = white. Keep in sync with packaging/make_icons.py.
fn sample(x: f32, y: f32) -> u8 {
    let r = 0.22;
    let (cx, cy) = (x.clamp(r, 1.0 - r), y.clamp(r, 1.0 - r));
    if (x - cx).powi(2) + (y - cy).powi(2) > r * r {
        return 0;
    }
    let white = ((x - 0.35).abs() < 0.04 && (0.20..=0.56).contains(&y))
        || tri((x, y), (0.22, 0.52), (0.48, 0.52), (0.35, 0.78))
        || ((x - 0.65).abs() < 0.04 && (0.44..=0.80).contains(&y))
        || tri((x, y), (0.52, 0.48), (0.78, 0.48), (0.65, 0.22));
    if white {
        2
    } else {
        1
    }
}

pub fn icon(size: u32) -> SharedPixelBuffer<Rgba8Pixel> {
    const SS: u32 = 4;
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(size, size);
    let px = buf.make_mut_slice();
    for j in 0..size {
        for i in 0..size {
            let (mut r, mut g, mut b, mut a) = (0u32, 0u32, 0u32, 0u32);
            for sj in 0..SS {
                for si in 0..SS {
                    let x = (i as f32 + (si as f32 + 0.5) / SS as f32) / size as f32;
                    let y = (j as f32 + (sj as f32 + 0.5) / SS as f32) / size as f32;
                    let c = match sample(x, y) {
                        0 => continue,
                        1 => (0x2F, 0x6B, 0xFF),
                        _ => (255, 255, 255),
                    };
                    r += c.0;
                    g += c.1;
                    b += c.2;
                    a += 255;
                }
            }
            let p = &mut px[(j * size + i) as usize];
            if a > 0 {
                *p = Rgba8Pixel {
                    r: (r * 255 / a) as u8,
                    g: (g * 255 / a) as u8,
                    b: (b * 255 / a) as u8,
                    a: (a / (SS * SS)) as u8,
                };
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
        assert!(s.iter().any(|p| p.a == 255 && p.b == 255 && p.r == 0x2F));
    }
}
