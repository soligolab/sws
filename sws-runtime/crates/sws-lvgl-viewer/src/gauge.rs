//! The gauge of the panel, drawn as the web draws it (phase 1 of
//! `docs/plans/2026-12-12-revisione-gauge.md`, 13-12-2026).
//!
//! Before, the panel used an `lv_meter`: it rounded the scale, the value, the
//! zones and the setpoint to integers (a 49–51 Hz gauge moved only on 49, 50
//! or 51), drew on a square of side `min(w, h)`, ignored `show_value`, the
//! ticks of the thresholds and `bg_color`, and drew the zones at full opacity.
//!
//! Now the positions come from the layout shared with the web
//! (`sws_core::gauge_layout`, twin of `gauge/gaugeLayout.ts`, cases in
//! `tests/fixtures/gauge-layout.json`). Here only the drawing: the shapes in a
//! tiny-skia pixmap, the texts as [`Testo`] that `lvgl_render` writes with LVGL
//! labels, as for the bar chart (`barre.rs`).

use resvg::tiny_skia::{FillRule, LineCap, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};
use sws_core::gauge_layout as gl;

use crate::lvgl_render::parse_hex_color;
use crate::trend::{Orizz, Rgb, Testo, Vert};

/// The gauge of the project without its live values: the value and the
/// setpoint go in at each drawing.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub input: gl::Input,
    /// `bg_color`: a rectangle with corners of 4 px under the gauge, as
    /// `bgLayer` on the web. `None`: transparent.
    pub sfondo: Option<Rgb>,
}

fn paint(c: Rgb, alfa: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c.0, c.1, c.2, (alfa.clamp(0.0, 1.0) * 255.0).round() as u8);
    p.anti_alias = true;
    p
}

fn cap(c: gl::Cap) -> LineCap {
    match c {
        gl::Cap::Round => LineCap::Round,
        gl::Cap::Butt => LineCap::Butt,
    }
}

/// A point of a circle at an angle in degrees from north, clockwise.
fn punto(cx: f64, cy: f64, r: f64, a: f64) -> (f32, f32) {
    let rad = a.to_radians();
    ((cx + r * rad.sin()) as f32, (cy - r * rad.cos()) as f32)
}

/// An arc as cubic Bézier curves, each at most 45°: the error is less than
/// 0.01 % of the radius.
fn arco(pb: &mut PathBuilder, cx: f64, cy: f64, r: f64, start: f64, end: f64) {
    let n = ((end - start) / 45.0).ceil().max(1.0) as usize;
    let passo = (end - start) / n as f64;
    let k = 4.0 / 3.0 * (passo.to_radians() / 4.0).tan() * r;
    let (x0, y0) = punto(cx, cy, r, start);
    pb.move_to(x0, y0);
    for s in 0..n {
        let a0 = start + passo * s as f64;
        let a1 = a0 + passo;
        let (x0, y0) = punto(cx, cy, r, a0);
        let (x3, y3) = punto(cx, cy, r, a1);
        // The tangent of a clockwise arc at the angle a is (cos a, sin a).
        let (t0x, t0y) = (a0.to_radians().cos() * k, a0.to_radians().sin() * k);
        let (t1x, t1y) = (a1.to_radians().cos() * k, a1.to_radians().sin() * k);
        pb.cubic_to(
            x0 + t0x as f32,
            y0 + t0y as f32,
            x3 - t1x as f32,
            y3 - t1y as f32,
            x3,
            y3,
        );
    }
}

fn tratto(px: &mut Pixmap, pb: PathBuilder, c: Rgb, alfa: f32, larghezza: f64, estremi: gl::Cap) {
    let st = Stroke {
        width: larghezza as f32,
        line_cap: cap(estremi),
        ..Default::default()
    };
    if let Some(p) = pb.finish() {
        px.stroke_path(&p, &paint(c, alfa), &st, Transform::identity(), None);
    }
}

fn riempi(px: &mut Pixmap, pb: PathBuilder, c: Rgb) {
    if let Some(p) = pb.finish() {
        px.fill_path(
            &p,
            &paint(c, 1.0),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

/// The background with corners of 4 px, as `bgLayer(…, 4)` on the web.
fn sfondo(px: &mut Pixmap, w: f32, h: f32, c: Rgb) {
    let r = 4.0f32.min(w / 2.0).min(h / 2.0);
    let mut pb = PathBuilder::new();
    pb.move_to(r, 0.0);
    pb.line_to(w - r, 0.0);
    pb.quad_to(w, 0.0, w, r);
    pb.line_to(w, h - r);
    pb.quad_to(w, h, w - r, h);
    pb.line_to(r, h);
    pb.quad_to(0.0, h, 0.0, h - r);
    pb.line_to(0.0, r);
    pb.quad_to(0.0, 0.0, r, 0.0);
    pb.close();
    if r <= 0.0 {
        if let Some(rc) = Rect::from_xywh(0.0, 0.0, w, h) {
            px.fill_rect(rc, &paint(c, 1.0), Transform::identity(), None);
        }
        return;
    }
    riempi(px, pb, c);
}

/// A text of the layout as an LVGL label. The layout gives the baseline; the
/// label hangs from the bottom of its line, which is the descent of the font
/// (0.236 of the size for DejaVu) under the baseline.
fn testo(t: &gl::Text) -> Option<Testo> {
    Some(Testo {
        x: t.x as f32,
        y: (t.y + t.size * 0.236) as f32,
        testo: t.text.clone(),
        colore: parse_hex_color(&t.color)?,
        px: t.size.round().clamp(6.0, 200.0) as u16,
        orizz: match t.anchor {
            gl::Anchor::Start => Orizz::Sx,
            gl::Anchor::Middle => Orizz::Centro,
            gl::Anchor::End => Orizz::Dx,
        },
        vert: Vert::Basso,
        angolo: 0.0,
        grassetto: t.bold,
    })
}

/// The layout with these live values.
pub fn disposizione(cfg: &Config, valore: Option<f64>, setpoint: Option<f64>) -> gl::Layout {
    let mut i = cfg.input.clone();
    i.value = valore.filter(|v| v.is_finite());
    i.setpoint = setpoint.filter(|v| v.is_finite());
    gl::layout(&i)
}

/// Draws the gauge in `px` (the size of the object, origin at its corner)
/// and gives the texts to write. A colour that is not `#rrggbb` is not drawn.
pub fn disegna(
    cfg: &Config,
    valore: Option<f64>,
    setpoint: Option<f64>,
    px: &mut Pixmap,
) -> Vec<Testo> {
    px.fill(resvg::tiny_skia::Color::TRANSPARENT);
    if let Some(c) = cfg.sfondo {
        sfondo(px, px.width() as f32, px.height() as f32, c);
    }
    let d = disposizione(cfg, valore, setpoint);
    for s in &d.shapes {
        match s {
            gl::Shape::Arc {
                cx,
                cy,
                r,
                start,
                end,
                width,
                color,
                opacity,
                cap,
                ..
            } => {
                let Some(c) = parse_hex_color(color) else {
                    continue;
                };
                let mut pb = PathBuilder::new();
                arco(&mut pb, *cx, *cy, *r, *start, *end);
                tratto(px, pb, c, *opacity as f32, *width, *cap);
            }
            gl::Shape::Line {
                x1,
                y1,
                x2,
                y2,
                width,
                color,
                cap,
                ..
            } => {
                let Some(c) = parse_hex_color(color) else {
                    continue;
                };
                let mut pb = PathBuilder::new();
                pb.move_to(*x1 as f32, *y1 as f32);
                pb.line_to(*x2 as f32, *y2 as f32);
                tratto(px, pb, c, 1.0, *width, *cap);
            }
            gl::Shape::Circle {
                cx, cy, r, color, ..
            } => {
                let Some(c) = parse_hex_color(color) else {
                    continue;
                };
                if let Some(p) = PathBuilder::from_circle(*cx as f32, *cy as f32, *r as f32) {
                    px.fill_path(
                        &p,
                        &paint(c, 1.0),
                        FillRule::Winding,
                        Transform::identity(),
                        None,
                    );
                }
            }
            gl::Shape::Polygon { points, color, .. } => {
                let Some(c) = parse_hex_color(color) else {
                    continue;
                };
                let mut pb = PathBuilder::new();
                for (k, p) in points.chunks_exact(2).enumerate() {
                    if k == 0 {
                        pb.move_to(p[0] as f32, p[1] as f32);
                    } else {
                        pb.line_to(p[0] as f32, p[1] as f32);
                    }
                }
                pb.close();
                riempi(px, pb, c);
            }
        }
    }
    d.texts.iter().filter_map(testo).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config {
            input: gl::Input {
                w: 160.0,
                h: 140.0,
                min: 0.0,
                max: 100.0,
                needle_color: "#e2e8f0".into(),
                value_color: "#e2e8f0".into(),
                unit: Some("bar".into()),
                ..Default::default()
            },
            sfondo: None,
        }
    }

    fn colore(px: &Pixmap, x: f32, y: f32) -> (u8, u8, u8, u8) {
        let p = px
            .pixel(x.round() as u32, y.round() as u32)
            .unwrap()
            .demultiply();
        (p.red(), p.green(), p.blue(), p.alpha())
    }

    #[test]
    fn the_arcs_and_the_needle_are_where_the_layout_says() {
        let c = cfg();
        let mut px = Pixmap::new(160, 140).unwrap();
        let t = disegna(&c, Some(50.3), None, &mut px);
        let d = disposizione(&c, Some(50.3), None);
        // The value arc at the top of the circle (0°), in the colour of the fill.
        let (x, y) = punto(d.cx, d.cy, d.r, 0.0);
        assert_eq!(colore(&px, x, y), (0x22, 0xc5, 0x5e, 255));
        // The track after the value (90°, right).
        let (x, y) = punto(d.cx, d.cy, d.r, 90.0);
        assert_eq!(colore(&px, x, y), (0x33, 0x41, 0x55, 255));
        // The needle at 0.5 of its length, a bit after north: 50.3 is not 50.
        let a = -135.0 + 0.503 * 270.0;
        let (x, y) = punto(d.cx, d.cy, d.r * 0.5, a);
        assert_eq!(colore(&px, x, y), (0xe2, 0xe8, 0xf0, 255));
        assert!(t.iter().any(|x| x.testo == "50.3" && x.grassetto));
        assert!(t.iter().any(|x| x.testo == "bar" && !x.grassetto));
        assert!(t.iter().any(|x| x.testo == "0") && t.iter().any(|x| x.testo == "100"));
    }

    #[test]
    fn a_value_not_known_has_no_needle_and_a_question_mark() {
        let c = cfg();
        let mut px = Pixmap::new(160, 140).unwrap();
        let t = disegna(&c, None, None, &mut px);
        let d = disposizione(&c, None, None);
        let (x, y) = punto(d.cx, d.cy, d.r * 0.5, -135.0);
        assert_eq!(colore(&px, x, y).3, 0, "no needle at the start");
        let (x, y) = punto(d.cx, d.cy, d.r, 0.0);
        assert_eq!(colore(&px, x, y), (0x33, 0x41, 0x55, 255), "only the track");
        assert!(t.iter().any(|x| x.testo == "?"));
        assert_eq!(
            disegna(
                &c,
                Some(f64::NAN),
                None,
                &mut Pixmap::new(160, 140).unwrap()
            ),
            t
        );
    }

    #[test]
    fn show_value_false_has_no_value_and_no_unit() {
        let mut c = cfg();
        c.input.show_value = Some(false);
        let t = disegna(&c, Some(20.0), None, &mut Pixmap::new(160, 140).unwrap());
        assert!(!t.iter().any(|x| x.testo == "20.0" || x.testo == "bar"));
    }

    #[test]
    fn the_zones_are_at_0_55_and_the_background_is_drawn() {
        let mut c = cfg();
        c.input.zones = vec![gl::Zone {
            from: 60.0,
            to: 100.0,
            color: "#ef4444".into(),
        }];
        c.sfondo = Some((0x0f, 0x17, 0x2a));
        let mut px = Pixmap::new(160, 140).unwrap();
        disegna(&c, Some(10.0), None, &mut px);
        let d = disposizione(&c, Some(10.0), None);
        // Over the track #334155, the red at 0.55.
        let (x, y) = punto(d.cx, d.cy, d.r, 100.0);
        let p = colore(&px, x, y);
        let atteso = |a: u8, b: u8| (a as f32 * 0.45 + b as f32 * 0.55).round() as i32;
        assert!((p.0 as i32 - atteso(0x33, 0xef)).abs() <= 2, "{p:?}");
        assert!((p.1 as i32 - atteso(0x41, 0x44)).abs() <= 2, "{p:?}");
        // The background in a corner.
        assert_eq!(colore(&px, 6.0, 6.0), (0x0f, 0x17, 0x2a, 255));
    }

    #[test]
    fn the_thresholds_colour_the_arc_and_have_their_ticks() {
        let mut c = cfg();
        c.input.warn_high = Some(70.0);
        c.input.alarm_high = Some(90.0);
        let mut px = Pixmap::new(160, 140).unwrap();
        disegna(&c, Some(95.0), None, &mut px);
        let d = disposizione(&c, Some(95.0), None);
        let (x, y) = punto(d.cx, d.cy, d.r, 0.0);
        assert_eq!(colore(&px, x, y), (0xef, 0x44, 0x44, 255));
        assert!(
            d.shapes
                .iter()
                .filter(|s| s.role() == gl::ShapeRole::Threshold)
                .count()
                == 2
        );
    }
}
