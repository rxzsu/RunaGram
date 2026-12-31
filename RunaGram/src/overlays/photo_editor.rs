use super::*;
use std::path::PathBuf;

const CANVAS_W: f32 = 560.0;
const CANVAS_H: f32 = 420.0;

#[derive(Debug, Clone)]
pub struct EditorStroke {
    pub points: Vec<(f32, f32)>,
    pub color: [u8; 4],
    pub radius: f32,
}

#[derive(Debug, Clone)]
pub struct PhotoEditorState {
    pub path: PathBuf,
    pub rotation_q: u8,
    pub flip_h: bool,
    pub flip_v: bool,
    pub brush_color: [u8; 4],
    pub brush_radius: f32,
    pub strokes: Vec<EditorStroke>,
    pub active_stroke: Option<EditorStroke>,
}

impl PhotoEditorState {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            rotation_q: 0,
            flip_h: false,
            flip_v: false,
            brush_color: [0x2D, 0x8C, 0xEB, 0xFF],
            brush_radius: 5.0,
            strokes: Vec::new(),
            active_stroke: None,
        }
    }
}

fn stroke_to_svg(st: &EditorStroke) -> String {
    use std::fmt::Write;
    let pts = &st.points;
    if pts.is_empty() {
        return String::new();
    }
    let mut d = String::with_capacity(pts.len() * 20);
    let to_xy = |(nx, ny): (f32, f32)| (nx * CANVAS_W, ny * CANVAS_H);
    let (x0, y0) = to_xy(pts[0]);
    let _ = write!(d, "M{x0:.1} {y0:.1}");
    if pts.len() == 2 {
        let (x1, y1) = to_xy(pts[1]);
        let _ = write!(d, " L{x1:.1} {y1:.1}");
    } else if pts.len() > 2 {
        // Quadratic Bézier midpoint smoothing: control = P_i, endpoint = (P_i + P_{i+1}) / 2.
        for i in 1..pts.len() - 1 {
            let (cx, cy) = to_xy(pts[i]);
            let (nx, ny) = to_xy(pts[i + 1]);
            let mx = (cx + nx) * 0.5;
            let my = (cy + ny) * 0.5;
            let _ = write!(d, " Q{cx:.1} {cy:.1} {mx:.1} {my:.1}");
        }
        let (lx, ly) = to_xy(pts[pts.len() - 1]);
        let _ = write!(d, " L{lx:.1} {ly:.1}");
    }
    d
}

#[allow(clippy::too_many_arguments)]
fn draw_quad_bezier(
    rgba: &mut [u8],
    w: usize,
    h: usize,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    r: i32,
    color: [u8; 4],
) {
    let chord = ((p1.0 - p0.0).hypot(p1.1 - p0.1) + (p2.0 - p1.0).hypot(p2.1 - p1.1)).max(1.0);
    let steps = (chord / (r as f32 * 0.4).max(1.0)).ceil().max(4.0) as usize;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let inv = 1.0 - t;
        // B(t) = (1-t)^2 * P0 + 2(1-t)t * P1 + t^2 * P2
        let x = inv * inv * p0.0 + 2.0 * inv * t * p1.0 + t * t * p2.0;
        let y = inv * inv * p0.1 + 2.0 * inv * t * p1.1 + t * t * p2.1;
        draw_disc(rgba, w, h, x.round() as i32, y.round() as i32, r, color);
    }
}

fn draw_disc(rgba: &mut [u8], w: usize, h: usize, cx: i32, cy: i32, r: i32, color: [u8; 4]) {
    let r2 = r * r;
    let x0 = (cx - r).max(0);
    let x1 = (cx + r).min(w as i32 - 1);
    let y0 = (cy - r).max(0);
    let y1 = (cy + r).min(h as i32 - 1);
    for y in y0..=y1 {
        let dy = y - cy;
        for x in x0..=x1 {
            let dx = x - cx;
            if dx * dx + dy * dy <= r2 {
                let idx = ((y as usize) * w + (x as usize)) * 4;
                rgba[idx] = color[0];
                rgba[idx + 1] = color[1];
                rgba[idx + 2] = color[2];
                rgba[idx + 3] = color[3];
            }
        }
    }
}

fn transform_rgba(
    src: &[u8],
    sw: usize,
    sh: usize,
    rotation_q: u8,
    flip_h: bool,
    flip_v: bool,
) -> (Vec<u8>, usize, usize) {
    let (dw, dh) = if rotation_q % 2 == 1 {
        (sh, sw)
    } else {
        (sw, sh)
    };
    let mut out = vec![0u8; dw * dh * 4];
    for sy in 0..sh {
        for sx in 0..sw {
            let (mut x, mut y) = (sx, sy);
            if flip_h {
                x = sw - 1 - x;
            }
            if flip_v {
                y = sh - 1 - y;
            }
            let (dx, dy) = match rotation_q % 4 {
                1 => (sh - 1 - y, x),
                2 => (sw - 1 - x, sh - 1 - y),
                3 => (y, sw - 1 - x),
                _ => (x, y),
            };
            let sidx = (sy * sw + sx) * 4;
            let didx = (dy * dw + dx) * 4;
            out[didx..didx + 4].copy_from_slice(&src[sidx..sidx + 4]);
        }
    }
    (out, dw, dh)
}

fn bake_edited_png(ed: &PhotoEditorState) -> Result<PathBuf, String> {
    let bytes = std::fs::read(&ed.path).map_err(|e| format!("Не удалось прочитать фото: {e}"))?;
    let (raw_w, raw_h, raw_rgba) =
        rune::raster_rgba_contain(&bytes, 1280, 1280, rune::ImageLimits::default())
        .map_err(|e| format!("Не удалось декодировать фото: {e}"))?;
    let (mut rgba, w, h) = transform_rgba(
        &raw_rgba,
        raw_w as usize,
        raw_h as usize,
        ed.rotation_q,
        ed.flip_h,
        ed.flip_v,
    );

    // Map normalized canvas coords onto the fitted image rect inside CANVAS_W x CANVAS_H.
    let scale = (CANVAS_W / w as f32).min(CANVAS_H / h as f32);
    let draw_w = w as f32 * scale;
    let draw_h = h as f32 * scale;
    let off_x = (CANVAS_W - draw_w) * 0.5;
    let off_y = (CANVAS_H - draw_h) * 0.5;

    for st in &ed.strokes {
        let r = ((st.radius / scale) * 0.5).round().max(1.0) as i32;
        let to_img = |(nx, ny): (f32, f32)| -> (f32, f32) {
            (
                (nx * CANVAS_W - off_x) / scale,
                (ny * CANVAS_H - off_y) / scale,
            )
        };
        if st.points.len() == 1 {
            let p0 = to_img(st.points[0]);
            draw_disc(&mut rgba, w, h, p0.0.round() as i32, p0.1.round() as i32, r, st.color);
        } else if st.points.len() == 2 {
            let p0 = to_img(st.points[0]);
            let p1 = to_img(st.points[1]);
            let mid = ((p0.0 + p1.0) * 0.5, (p0.1 + p1.1) * 0.5);
            draw_quad_bezier(&mut rgba, w, h, p0, mid, p1, r, st.color);
        } else if st.points.len() > 2 {
            let mut prev = to_img(st.points[0]);
            for i in 1..st.points.len() - 1 {
                let ctrl = to_img(st.points[i]);
                let next = to_img(st.points[i + 1]);
                let mid = ((ctrl.0 + next.0) * 0.5, (ctrl.1 + next.1) * 0.5);
                draw_quad_bezier(&mut rgba, w, h, prev, ctrl, mid, r, st.color);
                prev = mid;
            }
            let last = to_img(st.points[st.points.len() - 1]);
            let mid = ((prev.0 + last.0) * 0.5, (prev.1 + last.1) * 0.5);
            draw_quad_bezier(&mut rgba, w, h, prev, mid, last, r, st.color);
        }
    }

    let png = rune::encode_png_rgba8(w as u32, h as u32, &rgba)
        .map_err(|e| format!("Не удалось закодировать PNG: {e}"))?;
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let out_path = std::env::temp_dir().join(format!("runagram_edit_{ts}.png"));
    std::fs::write(&out_path, png).map_err(|e| format!("Не удалось сохранить PNG: {e}"))?;
    Ok(out_path)
}

pub fn photo_editor_modal(s: &State, t: Theme) -> El {
    let Some(ed) = &s.media.photo_editor else {
        return el().size(0.0, 0.0);
    };

    let mut overlay_shape = Shape::new().view_box(CANVAS_W, CANVAS_H);
    for st in &ed.strokes {
        let d = stroke_to_svg(st);
        if !d.is_empty() {
            overlay_shape = overlay_shape.stroke_svg(
                &d,
                st.radius,
                LineCap::Round,
                Color::srgba_u8(st.color[0], st.color[1], st.color[2], st.color[3]),
            );
        }
    }
    if let Some(st) = &ed.active_stroke {
        let d = stroke_to_svg(st);
        if !d.is_empty() {
            overlay_shape = overlay_shape.stroke_svg(
                &d,
                st.radius,
                LineCap::Round,
                Color::srgba_u8(st.color[0], st.color[1], st.color[2], st.color[3]),
            );
        }
    }

    let sx = if ed.flip_h { -1.0 } else { 1.0 };
    let sy = if ed.flip_v { -1.0 } else { 1.0 };
    let rot = ed.rotation_q as f32 * std::f32::consts::FRAC_PI_2;

    let img = if let Some(dec) = s
        .media
        .images
        .get(&ed.path, false)
        .or_else(|| s.media.images.get(&ed.path, true))
    {
        el().size(CANVAS_W, CANVAS_H)
            .scale_xy(sx, sy)
            .rotate(rot)
            .pixels_fit(&dec.pixels, SurfaceFit::Fit)
    } else {
        el().size(CANVAS_W, CANVAS_H).center().child(
            text("Загрузка фото…")
                .font(type_::LABEL)
                .color(t.text_secondary),
        )
    };

    let canvas = el()
        .key("photo-editor-canvas")
        .size(CANVAS_W, CANVAS_H)
        .radius(14.0)
        .clip_rounded(14.0)
        .fill(Color::srgb_u8(0x0B, 0x0D, 0x12))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .center()
        .on_drag(|s: &mut State, d: &mut Drag, _tx: &mut rune::Tx| {
            let Some(ed) = s.media.photo_editor.as_mut() else {
                return;
            };
            let nx = (d.x / CANVAS_W).clamp(0.0, 1.0);
            let ny = (d.y / CANVAS_H).clamp(0.0, 1.0);
            match d.phase {
                Phase::Down => {
                    ed.active_stroke = Some(EditorStroke {
                        points: vec![(nx, ny)],
                        color: ed.brush_color,
                        radius: ed.brush_radius,
                    });
                }
                Phase::Move => {
                    if let Some(st) = ed.active_stroke.as_mut() {
                        st.points.push((nx, ny));
                    }
                }
                Phase::Up => {
                    if let Some(st) = ed.active_stroke.take() {
                        ed.strokes.push(st);
                    }
                }
            }
        })
        .child(img)
        .child(
            el().absolute(0.0, 0.0)
                .size(CANVAS_W, CANVAS_H)
                .shape(overlay_shape)
                .a11y_hidden(),
        );

    let tool_btn = |key: &'static str, lbl: &'static str, f: fn(&mut PhotoEditorState)| -> El {
        el().key(key)
            .role("button")
            .label(lbl)
            .h(30.0)
            .px(10.0)
            .radius(9.0)
            .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
            .center()
            .on_press(move |s: &mut State| {
                if let Some(ed) = s.media.photo_editor.as_mut() {
                    f(ed);
                }
            })
            .child(
                text(lbl)
                    .font(TextStyle::new(12.0, 600.0))
                    .color(t.text),
            )
    };

    let colors: [[u8; 4]; 6] = [
        [0xFF, 0xFF, 0xFF, 0xFF],
        [0x15, 0x18, 0x1F, 0xFF],
        [0xF0, 0x52, 0x52, 0xFF],
        [0xFF, 0xC8, 0x3D, 0xFF],
        [0x4C, 0xB9, 0x63, 0xFF],
        [0x2D, 0x8C, 0xEB, 0xFF],
    ];
    let mut color_row = row().gap(6.0).center_y();
    for (ci, c) in colors.into_iter().enumerate() {
        let active = ed.brush_color == c;
        color_row = color_row.child(
            el().key(format!("pe-col-{ci}"))
                .role("button")
                .label("Цвет кисти")
                .size(22.0, 22.0)
                .radius(11.0)
                .fill(Color::srgba_u8(c[0], c[1], c[2], c[3]))
                .border(
                    if active { 2.5 } else { 1.0 },
                    if active {
                        Color::WHITE
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x24)
                    },
                )
                .on_press(move |s: &mut State| {
                    if let Some(ed) = s.media.photo_editor.as_mut() {
                        ed.brush_color = c;
                    }
                }),
        );
    }

    let mut size_row = row().gap(5.0).center_y();
    for (si, r) in [3.0_f32, 6.0, 12.0].into_iter().enumerate() {
        let active = (ed.brush_radius - r).abs() < 0.5;
        let dot_sz = r + 5.0;
        size_row = size_row.child(
            el().key(format!("pe-sz-{si}"))
                .role("button")
                .label("Толщина кисти")
                .size(24.0, 24.0)
                .radius(12.0)
                .fill(if active {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18)
                } else {
                    Color::TRANSPARENT
                })
                .center()
                .on_press(move |s: &mut State| {
                    if let Some(ed) = s.media.photo_editor.as_mut() {
                        ed.brush_radius = r;
                    }
                })
                .child(el().size(dot_sz, dot_sz).radius(dot_sz * 0.5).fill(Color::WHITE)),
        );
    }

    let toolbar = row()
        .w_full()
        .justify_between()
        .center_y()
        .child(
            row()
                .gap(6.0)
                .child(tool_btn("pe-rot-l", "↺", |ed| ed.rotation_q = (ed.rotation_q + 3) % 4))
                .child(tool_btn("pe-rot-r", "↻", |ed| ed.rotation_q = (ed.rotation_q + 1) % 4))
                .child(tool_btn("pe-flip-h", "⇄", |ed| ed.flip_h = !ed.flip_h))
                .child(tool_btn("pe-flip-v", "⇅", |ed| ed.flip_v = !ed.flip_v)),
        )
        .child(row().gap(10.0).center_y().child(color_row).child(size_row))
        .child(
            row()
                .gap(6.0)
                .child(tool_btn("pe-undo", "Отмена", |ed| {
                    ed.strokes.pop();
                }))
                .child(tool_btn("pe-reset", "Сброс", |ed| {
                    ed.rotation_q = 0;
                    ed.flip_h = false;
                    ed.flip_v = false;
                    ed.strokes.clear();
                })),
        );

    let header = row()
        .w_full()
        .justify_between()
        .center_y()
        .child(
            text("Редактор фото")
                .font(TextStyle::new(15.5, 700.0))
                .color(t.text),
        )
        .child(
            el().key("pe-close")
                .role("button")
                .label("Закрыть редактор фото")
                .size(28.0, 28.0)
                .radius(14.0)
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .center()
                .on_press(|s: &mut State| s.media.photo_editor = None)
                .child(text("✕").font(type_::LABEL).color(t.text_secondary)),
        );

    let footer = row()
        .w_full()
        .justify_end()
        .gap(8.0)
        .child(
            el().key("pe-cancel")
                .role("button")
                .label("Отмена")
                .h(36.0)
                .px(16.0)
                .radius(10.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                .center()
                .on_press(|s: &mut State| s.media.photo_editor = None)
                .child(
                    text("Отмена")
                        .font(TextStyle::new(13.0, 600.0))
                        .color(t.text),
                ),
        )
        .child(
            el().key("pe-send")
                .role("button")
                .label("Отправить в чат")
                .h(36.0)
                .px(18.0)
                .radius(10.0)
                .fill(tg_blue())
                .hover(tg_blue().alpha(0.88))
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| {
                    let Some(ed) = s.media.photo_editor.clone() else {
                        return;
                    };
                    match bake_edited_png(&ed) {
                        Ok(out_path) => {
                            if let (Some(td), Some(cid)) = (&s.td, s.chat.selected_chat) {
                                let tid = s.is_forum_chat(cid).then_some(s.forum.active_topic).flatten();
                                td.send_file_message(cid, tid, &out_path.to_string_lossy(), "");
                                s.toast("Отредактированное фото отправлено!".into());
                            } else {
                                s.toast(format!("Сохранено: {}", out_path.display()));
                            }
                            s.media.photo_editor = None;
                            s.media.lightbox_path = None;
                        }
                        Err(e) => s.toast(e),
                    }
                })
                .child(
                    text("Отправить в чат")
                        .font(TextStyle::new(13.0, 700.0))
                        .color(Color::WHITE),
                ),
        );

    let card = col()
        .key("photo-editor-card")
        .w(592.0)
        .padding(16.0)
        .gap(12.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x15, 0x18, 0x1F))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .shadow(16.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x76))
        .on_press(|_: &mut State| {})
        .child(header)
        .child(canvas)
        .child(toolbar)
        .child(footer);

    el().key("photo-editor-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x72))
        .backdrop_blur(BackdropBlur::new(16.0))
        .center()
        .on_press(|s: &mut State| s.media.photo_editor = None)
        .child(card)
}
