//! `--snapshot <dir>`: renders every page × language × theme of the main
//! window to PNG files (used with demo data to review the UI).

use std::path::PathBuf;
use std::time::Duration;

use slint::ComponentHandle;

use crate::{i18n, with_app};

pub struct Plan {
    pub dir: PathBuf,
    pub langs: Vec<i32>,
    pub themes: Vec<i32>,
    pub pages: Vec<i32>,
    pub size: Option<(f32, f32)>,
    pub tag: String,
    /// chart mode, download shown, upload shown
    pub chart: Option<(i32, bool, bool)>,
    /// also capture the desktop widget
    pub widget: bool,
}

impl Plan {
    /// Parses `--snapshot DIR [--langs 0,4,…|all] [--themes 1,2] [--pages 0,1] [--size WxH] [--chart MODE,DOWN,UP]`.
    pub fn from_args(args: &[String]) -> Option<Plan> {
        let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
        let dir = PathBuf::from(get("--snapshot")?);
        let list = |k: &str, all: Vec<i32>| match get(k).as_deref() {
            None | Some("all") => all,
            Some(s) => s.split(',').filter_map(|x| x.trim().parse().ok()).collect(),
        };
        let size = get("--size").and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        });
        let chart = get("--chart").and_then(|s| {
            let v: Vec<i32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            (v.len() == 3).then(|| (v[0], v[1] != 0, v[2] != 0))
        });
        let mut tag = crate::demo::scenario().unwrap_or("live").to_string();
        if let Some(c) = chart {
            tag += &format!("-c{}{}{}", c.0, c.1 as u8, c.2 as u8);
        }
        Some(Plan {
            dir,
            langs: list("--langs", (0..i18n::LANGS.len() as i32).collect()),
            themes: list("--themes", vec![1, 2]),
            pages: list("--pages", vec![0, 1, 2, 3]),
            size,
            tag,
            chart,
            widget: args.iter().any(|a| a == "--widget"),
        })
    }
}

const SETTLE: Duration = Duration::from_millis(900);

pub fn run(plan: Plan) {
    let _ = std::fs::create_dir_all(&plan.dir);
    let mut steps = vec![];
    for &l in &plan.langs {
        for &t in &plan.themes {
            for &p in &plan.pages {
                steps.push((l, t, p));
            }
        }
    }
    let (size, chart, widget) = (plan.size, plan.chart, plan.widget);
    with_app(move |a| {
        a.open_main();
        if widget {
            a.show_widget();
        }
        let Some(m) = &a.main else { return };
        if let Some((w, h)) = size {
            m.window().set_size(slint::LogicalSize::new(w, h));
        }
        if let Some((mode, down, up)) = chart {
            m.set_chart_mode(mode);
            m.set_chart_down(down);
            m.set_chart_up(up);
        }
    });
    slint::Timer::single_shot(SETTLE * 2, move || step(std::rc::Rc::new(plan), steps, 0));
}

fn step(plan: std::rc::Rc<Plan>, steps: Vec<(i32, i32, i32)>, i: usize) {
    let Some(&(l, t, p)) = steps.get(i) else {
        with_app(|a| a.quit());
        return;
    };
    let changed_lang = i == 0 || steps[i - 1].0 != l;
    with_app(move |a| {
        if changed_lang {
            a.set_lang(l);
        }
        a.cfg.theme = t;
        a.apply_theme();
        if let Some(m) = &a.main {
            m.set_theme_mode(t as i32);
            m.set_page(p);
        }
    });
    let wait = if changed_lang { SETTLE * 2 } else { SETTLE };
    slint::Timer::single_shot(wait, move || {
        let plan2 = plan.clone();
        with_app(move |a| {
            let Some(m) = &a.main else { return };
            match m.window().take_snapshot() {
                Ok(buf) => {
                    let code = i18n::code(l);
                    let theme = if t == 2 { "dark" } else { "light" };
                    let name = format!("{}_{}_{}_p{}.png", plan2.tag, code, theme, p);
                    if let Err(e) = save_png(&plan2.dir.join(&name), &buf) {
                        eprintln!("{name}: {e}");
                    } else {
                        println!("{name}");
                    }
                }
                Err(e) => eprintln!("snapshot failed: {e}"),
            }
            if plan2.widget && plan2.pages.first() == Some(&p) {
                if let Some(w) = &a.widget {
                    if let Ok(buf) = w.window().take_snapshot() {
                        let theme = if t == 2 { "dark" } else { "light" };
                        let name = format!("{}_{}_{}_widget.png", plan2.tag, i18n::code(l), theme);
                        let _ = save_png(&plan2.dir.join(&name), &buf);
                        println!("{name}");
                    }
                }
            }
        });
        step(plan, steps, i + 1);
    });
}

fn save_png(path: &std::path::Path, buf: &slint::SharedPixelBuffer<slint::Rgba8Pixel>) -> anyhow::Result<()> {
    let f = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut enc = png::Encoder::new(f, buf.width(), buf.height());
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()?.write_image_data(buf.as_bytes())?;
    Ok(())
}
