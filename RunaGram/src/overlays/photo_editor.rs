use super::*;
use rune::{TextEdit, text_input};
use std::path::PathBuf;

const CANVAS_W: f32 = 580.0;
const CANVAS_H: f32 = 400.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditorTab {
    #[default]
    Draw,
    Filters,
    Adjust,
    Transform,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditorTool {
    #[default]
    Pen,
    Marker,
    Neon,
    Arrow,
    Rect,
    Ellipse,
    Mosaic,
    Eraser,
}

impl EditorTool {
    pub const ALL: [EditorTool; 8] = [
        EditorTool::Pen,
        EditorTool::Marker,
        EditorTool::Neon,
        EditorTool::Arrow,
        EditorTool::Rect,
        EditorTool::Ellipse,
        EditorTool::Mosaic,
        EditorTool::Eraser,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EditorTool::Pen => "Кисть",
            EditorTool::Marker => "Маркер",
            EditorTool::Neon => "Неон",
            EditorTool::Arrow => "Стрелка",
            EditorTool::Rect => "Рамка",
            EditorTool::Ellipse => "Овал",
            EditorTool::Mosaic => "Мозаика",
            EditorTool::Eraser => "Ластик",
        }
    }

    pub fn is_shape(self) -> bool {
        matches!(self, EditorTool::Arrow | EditorTool::Rect | EditorTool::Ellipse)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PhotoFilter {
    #[default]
    None,
    Bw,
    Warm,
    Cool,
    Vivid,
    Vintage,
}

impl PhotoFilter {
    pub const ALL: [PhotoFilter; 6] = [
        PhotoFilter::None,
        PhotoFilter::Bw,
        PhotoFilter::Warm,
        PhotoFilter::Cool,
        PhotoFilter::Vivid,
        PhotoFilter::Vintage,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PhotoFilter::None => "Оригинал",
            PhotoFilter::Bw => "Ч/Б",
            PhotoFilter::Warm => "Тёплый",
            PhotoFilter::Cool => "Холодный",
            PhotoFilter::Vivid => "Сочный",
            PhotoFilter::Vintage => "Винтаж",
        }
    }

    /// Returns `(brightness, contrast, saturate)` multipliers for live GPU preview & bake.
    pub fn params(self) -> (f32, f32, f32) {
        match self {
            PhotoFilter::None => (1.0, 1.0, 1.0),
            PhotoFilter::Bw => (1.02, 1.15, 0.0),
            PhotoFilter::Warm => (1.06, 1.06, 1.18),
            PhotoFilter::Cool => (1.0, 1.08, 0.85),
            PhotoFilter::Vivid => (1.04, 1.18, 1.45),
            PhotoFilter::Vintage => (0.96, 0.90, 0.65),
        }
    }
}

#[derive(Debug, Clone)]
pub struct EditorStroke {
    pub tool: EditorTool,
    pub points: Vec<(f32, f32)>,
    pub color: [u8; 4],
    pub radius: f32,
}

#[derive(Debug, Clone)]
pub struct PhotoEditorState {
    pub path: PathBuf,
    pub tab: EditorTab,
    pub tool: EditorTool,
    pub filter: PhotoFilter,
    pub brightness: f32,
    pub contrast: f32,
    pub saturate: f32,
    pub rotation_q: u8,
    pub flip_h: bool,
    pub flip_v: bool,
    pub brush_color: [u8; 4],
    pub brush_radius: f32,
    pub strokes: Vec<EditorStroke>,
    pub redo_strokes: Vec<EditorStroke>,
    pub active_stroke: Option<EditorStroke>,
    // TL `inputMessagePhoto` options
    pub caption: TextEdit,
    pub has_spoiler: bool,
    pub caption_above: bool,
    /// 0 = off, 1 = once (immediately), 2 = 5s, 3 = 10s, 4 = 30s
    pub self_destruct_mode: u8,
}

impl PhotoEditorState {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            tab: EditorTab::Draw,
            tool: EditorTool::Pen,
            filter: PhotoFilter::None,
            brightness: 1.0,
            contrast: 1.0,
            saturate: 1.0,
            rotation_q: 0,
            flip_h: false,
            flip_v: false,
            brush_color: [0x2D, 0x8C, 0xEB, 0xFF],
            brush_radius: 6.0,
            strokes: Vec::new(),
            redo_strokes: Vec::new(),
            active_stroke: None,
            caption: TextEdit::new(""),
            has_spoiler: false,
            caption_above: false,
            self_destruct_mode: 0,
        }
    }

    pub fn effective_bcs(&self) -> (f32, f32, f32) {
        let (fb, fc, fs) = self.filter.params();
        (
            (fb * self.brightness).clamp(0.4, 1.8),
            (fc * self.contrast).clamp(0.4, 1.8),
            (fs * self.saturate).clamp(0.0, 2.2),
        )
    }

    pub fn self_destruct_label(&self) -> &'static str {
        match self.self_destruct_mode {
            1 => "1 раз",
            2 => "5 с",
            3 => "10 с",
            4 => "30 с",
            _ => "Таймер",
        }
    }
}

fn freehand_svg(pts: &[(f32, f32)]) -> String {
    use std::fmt::Write;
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

fn add_stroke_to_shape(mut shape: Shape, st: &EditorStroke) -> Shape {
    if st.points.is_empty() {
        return shape;
    }
    let c = Color::srgba_u8(st.color[0], st.color[1], st.color[2], st.color[3]);
    let p0 = (st.points[0].0 * CANVAS_W, st.points[0].1 * CANVAS_H);
    let p1 = {
        let l = st.points[st.points.len() - 1];
        (l.0 * CANVAS_W, l.1 * CANVAS_H)
    };
    match st.tool {
        EditorTool::Pen => {
            let d = freehand_svg(&st.points);
            if !d.is_empty() {
                shape = shape.stroke_svg(&d, st.radius, LineCap::Round, c);
            }
        }
        EditorTool::Marker => {
            let d = freehand_svg(&st.points);
            if !d.is_empty() {
                let mc = Color::srgba_u8(st.color[0], st.color[1], st.color[2], 0x70);
                shape = shape.stroke_svg(&d, st.radius * 2.2, LineCap::Round, mc);
            }
        }
        EditorTool::Neon => {
            let d = freehand_svg(&st.points);
            if !d.is_empty() {
                let glow = Color::srgba_u8(st.color[0], st.color[1], st.color[2], 0x55);
                let core = Color::srgba_u8(255, 255, 255, 0xF0);
                shape = shape
                    .stroke_svg(&d, st.radius * 2.8, LineCap::Round, glow)
                    .stroke_svg(&d, st.radius * 1.4, LineCap::Round, c)
                    .stroke_svg(&d, (st.radius * 0.55).max(1.5), LineCap::Round, core);
            }
        }
        EditorTool::Mosaic => {
            let d = freehand_svg(&st.points);
            if !d.is_empty() {
                shape = shape.stroke_svg(
                    &d,
                    st.radius * 3.0,
                    LineCap::Round,
                    Color::srgba_u8(0xD0, 0xD5, 0xE0, 0x55),
                );
            }
        }
        EditorTool::Arrow => {
            let dx = p1.0 - p0.0;
            let dy = p1.1 - p0.1;
            let len = dx.hypot(dy);
            if len > 2.0 {
                let ang = dy.atan2(dx);
                let head = (st.radius * 2.8).clamp(10.0, 26.0);
                let a1 = ang + 2.6;
                let a2 = ang - 2.6;
                let d = format!(
                    "M{:.1} {:.1} L{:.1} {:.1} M{:.1} {:.1} L{:.1} {:.1} L{:.1} {:.1}",
                    p0.0,
                    p0.1,
                    p1.0,
                    p1.1,
                    p1.0 + head * a1.cos(),
                    p1.1 + head * a1.sin(),
                    p1.0,
                    p1.1,
                    p1.0 + head * a2.cos(),
                    p1.1 + head * a2.sin()
                );
                shape = shape.stroke_svg(&d, st.radius, LineCap::Round, c);
            }
        }
        EditorTool::Rect => {
            let (x0, x1) = (p0.0.min(p1.0), p0.0.max(p1.0));
            let (y0, y1) = (p0.1.min(p1.1), p0.1.max(p1.1));
            let d = format!(
                "M{x0:.1} {y0:.1} L{x1:.1} {y0:.1} L{x1:.1} {y1:.1} L{x0:.1} {y1:.1} Z"
            );
            shape = shape.stroke_svg(&d, st.radius, LineCap::Round, c);
        }
        EditorTool::Ellipse => {
            let cx = (p0.0 + p1.0) * 0.5;
            let cy = (p0.1 + p1.1) * 0.5;
            let rx = ((p1.0 - p0.0).abs() * 0.5).max(1.0);
            let ry = ((p1.1 - p0.1).abs() * 0.5).max(1.0);
            let d = format!(
                "M{:.1} {:.1} A{rx:.1} {ry:.1} 0 1 0 {:.1} {:.1} A{rx:.1} {ry:.1} 0 1 0 {:.1} {:.1}",
                cx - rx,
                cy,
                cx + rx,
                cy,
                cx - rx,
                cy
            );
            shape = shape.stroke_svg(&d, st.radius, LineCap::Round, c);
        }
        EditorTool::Eraser => {}
    }
    shape
}

fn blend_px(rgba: &mut [u8], idx: usize, color: [u8; 4]) {
    let a = color[3] as f32 / 255.0;
    if a <= 0.0 {
        return;
    }
    let inv = 1.0 - a;
    rgba[idx] = (color[0] as f32 * a + rgba[idx] as f32 * inv).clamp(0.0, 255.0) as u8;
    rgba[idx + 1] = (color[1] as f32 * a + rgba[idx + 1] as f32 * inv).clamp(0.0, 255.0) as u8;
    rgba[idx + 2] = (color[2] as f32 * a + rgba[idx + 2] as f32 * inv).clamp(0.0, 255.0) as u8;
    rgba[idx + 3] = 255;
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
                blend_px(rgba, idx, color);
            }
        }
    }
}

fn pixelate_disc(rgba: &mut [u8], w: usize, h: usize, cx: i32, cy: i32, r: i32, block: i32) {
    let b = block.max(4);
    let bx0 = ((cx - r).max(0) / b) * b;
    let bx1 = (cx + r).min(w as i32 - 1);
    let by0 = ((cy - r).max(0) / b) * b;
    let by1 = (cy + r).min(h as i32 - 1);
    let r2 = (r + b / 2) * (r + b / 2);
    let mut by = by0;
    while by <= by1 {
        let mut bx = bx0;
        while bx <= bx1 {
            let dx = bx + b / 2 - cx;
            let dy = by + b / 2 - cy;
            if dx * dx + dy * dy <= r2 {
                let (mut sr, mut sg, mut sb, mut cnt) = (0u32, 0u32, 0u32, 0u32);
                for y in by..(by + b).min(h as i32) {
                    for x in bx..(bx + b).min(w as i32) {
                        let i = (y as usize * w + x as usize) * 4;
                        sr += rgba[i] as u32;
                        sg += rgba[i + 1] as u32;
                        sb += rgba[i + 2] as u32;
                        cnt += 1;
                    }
                }
                if let (Some(ar), Some(ag), Some(ab)) =
                    (sr.checked_div(cnt), sg.checked_div(cnt), sb.checked_div(cnt))
                {
                    let (ar, ag, ab) = (ar as u8, ag as u8, ab as u8);
                    for y in by..(by + b).min(h as i32) {
                        for x in bx..(bx + b).min(w as i32) {
                            let i = (y as usize * w + x as usize) * 4;
                            rgba[i] = ar;
                            rgba[i + 1] = ag;
                            rgba[i + 2] = ab;
                        }
                    }
                }
            }
            bx += b;
        }
        by += b;
    }
}

fn draw_line(rgba: &mut [u8], w: usize, h: usize, p0: (f32, f32), p1: (f32, f32), r: i32, c: [u8; 4]) {
    let dist = (p1.0 - p0.0).hypot(p1.1 - p0.1).max(1.0);
    let steps = (dist / (r as f32 * 0.4).max(1.0)).ceil().max(2.0) as usize;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = p0.0 + (p1.0 - p0.0) * t;
        let y = p0.1 + (p1.1 - p0.1) * t;
        draw_disc(rgba, w, h, x.round() as i32, y.round() as i32, r, c);
    }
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
        let x = inv * inv * p0.0 + 2.0 * inv * t * p1.0 + t * t * p2.0;
        let y = inv * inv * p0.1 + 2.0 * inv * t * p1.1 + t * t * p2.1;
        draw_disc(rgba, w, h, x.round() as i32, y.round() as i32, r, color);
    }
}

fn apply_bcs_and_filter(rgba: &mut [u8], ed: &PhotoEditorState) {
    let (brightness, contrast, saturate) = ed.effective_bcs();
    let warm = matches!(ed.filter, PhotoFilter::Warm);
    let cool = matches!(ed.filter, PhotoFilter::Cool);
    let vintage = matches!(ed.filter, PhotoFilter::Vintage);
    for px in rgba.as_chunks_mut::<4>().0 {
        let mut r = px[0] as f32 / 255.0;
        let mut g = px[1] as f32 / 255.0;
        let mut b = px[2] as f32 / 255.0;

        // Brightness + contrast
        r = ((r * brightness - 0.5) * contrast + 0.5).clamp(0.0, 1.0);
        g = ((g * brightness - 0.5) * contrast + 0.5).clamp(0.0, 1.0);
        b = ((b * brightness - 0.5) * contrast + 0.5).clamp(0.0, 1.0);

        // Saturation
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        r = (luma + (r - luma) * saturate).clamp(0.0, 1.0);
        g = (luma + (g - luma) * saturate).clamp(0.0, 1.0);
        b = (luma + (b - luma) * saturate).clamp(0.0, 1.0);

        if warm {
            r = (r * 1.06 + 0.02).clamp(0.0, 1.0);
            b = (b * 0.92).clamp(0.0, 1.0);
        } else if cool {
            r = (r * 0.93).clamp(0.0, 1.0);
            b = (b * 1.07 + 0.02).clamp(0.0, 1.0);
        } else if vintage {
            r = (r * 1.05 + 0.04).clamp(0.0, 1.0);
            g = (g * 0.99 + 0.02).clamp(0.0, 1.0);
            b = (b * 0.84 + 0.03).clamp(0.0, 1.0);
        }
        px[0] = (r * 255.0).round() as u8;
        px[1] = (g * 255.0).round() as u8;
        px[2] = (b * 255.0).round() as u8;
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

pub fn bake_edited_png(ed: &PhotoEditorState) -> Result<PathBuf, String> {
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
    apply_bcs_and_filter(&mut rgba, ed);

    let scale = (CANVAS_W / w as f32).min(CANVAS_H / h as f32);
    let draw_w = w as f32 * scale;
    let draw_h = h as f32 * scale;
    let off_x = (CANVAS_W - draw_w) * 0.5;
    let off_y = (CANVAS_H - draw_h) * 0.5;
    let to_img = |(nx, ny): (f32, f32)| -> (f32, f32) {
        (
            (nx * CANVAS_W - off_x) / scale,
            (ny * CANVAS_H - off_y) / scale,
        )
    };

    for st in &ed.strokes {
        let base_r = ((st.radius / scale) * 0.5).round().max(1.0) as i32;
        if st.points.is_empty() {
            continue;
        }
        match st.tool {
            EditorTool::Mosaic => {
                let mr = (base_r * 3).max(8);
                for &pt in &st.points {
                    let p = to_img(pt);
                    pixelate_disc(&mut rgba, w, h, p.0.round() as i32, p.1.round() as i32, mr, 12);
                }
            }
            EditorTool::Arrow => {
                let p0 = to_img(st.points[0]);
                let p1 = to_img(st.points[st.points.len() - 1]);
                draw_line(&mut rgba, w, h, p0, p1, base_r, st.color);
                let ang = (p1.1 - p0.1).atan2(p1.0 - p0.0);
                let head = (st.radius * 2.8 / scale).clamp(12.0, 48.0);
                let a1 = ang + 2.6;
                let a2 = ang - 2.6;
                draw_line(&mut rgba, w, h, p1, (p1.0 + head * a1.cos(), p1.1 + head * a1.sin()), base_r, st.color);
                draw_line(&mut rgba, w, h, p1, (p1.0 + head * a2.cos(), p1.1 + head * a2.sin()), base_r, st.color);
            }
            EditorTool::Rect => {
                let p0 = to_img(st.points[0]);
                let p1 = to_img(st.points[st.points.len() - 1]);
                let (x0, x1) = (p0.0.min(p1.0), p0.0.max(p1.0));
                let (y0, y1) = (p0.1.min(p1.1), p0.1.max(p1.1));
                draw_line(&mut rgba, w, h, (x0, y0), (x1, y0), base_r, st.color);
                draw_line(&mut rgba, w, h, (x1, y0), (x1, y1), base_r, st.color);
                draw_line(&mut rgba, w, h, (x1, y1), (x0, y1), base_r, st.color);
                draw_line(&mut rgba, w, h, (x0, y1), (x0, y0), base_r, st.color);
            }
            EditorTool::Ellipse => {
                let p0 = to_img(st.points[0]);
                let p1 = to_img(st.points[st.points.len() - 1]);
                let cx = (p0.0 + p1.0) * 0.5;
                let cy = (p0.1 + p1.1) * 0.5;
                let rx = ((p1.0 - p0.0).abs() * 0.5).max(1.0);
                let ry = ((p1.1 - p0.1).abs() * 0.5).max(1.0);
                let segs = 64;
                for i in 0..segs {
                    let t0 = i as f32 / segs as f32 * std::f32::consts::TAU;
                    let t1 = (i + 1) as f32 / segs as f32 * std::f32::consts::TAU;
                    draw_line(
                        &mut rgba,
                        w,
                        h,
                        (cx + rx * t0.cos(), cy + ry * t0.sin()),
                        (cx + rx * t1.cos(), cy + ry * t1.sin()),
                        base_r,
                        st.color,
                    );
                }
            }
            EditorTool::Pen | EditorTool::Marker | EditorTool::Neon => {
                let passes: Vec<(i32, [u8; 4])> = match st.tool {
                    EditorTool::Marker => vec![((base_r * 2).max(2), [st.color[0], st.color[1], st.color[2], 0x70])],
                    EditorTool::Neon => vec![
                        ((base_r * 3).max(3), [st.color[0], st.color[1], st.color[2], 0x48]),
                        ((base_r * 2).max(2), st.color),
                        ((base_r / 2).max(1), [255, 255, 255, 0xEE]),
                    ],
                    _ => vec![(base_r, st.color)],
                };
                for (r, color) in passes {
                    if st.points.len() == 1 {
                        let p0 = to_img(st.points[0]);
                        draw_disc(&mut rgba, w, h, p0.0.round() as i32, p0.1.round() as i32, r, color);
                    } else if st.points.len() == 2 {
                        let p0 = to_img(st.points[0]);
                        let p1 = to_img(st.points[1]);
                        let mid = ((p0.0 + p1.0) * 0.5, (p0.1 + p1.1) * 0.5);
                        draw_quad_bezier(&mut rgba, w, h, p0, mid, p1, r, color);
                    } else {
                        let mut prev = to_img(st.points[0]);
                        for i in 1..st.points.len() - 1 {
                            let ctrl = to_img(st.points[i]);
                            let next = to_img(st.points[i + 1]);
                            let mid = ((ctrl.0 + next.0) * 0.5, (ctrl.1 + next.1) * 0.5);
                            draw_quad_bezier(&mut rgba, w, h, prev, ctrl, mid, r, color);
                            prev = mid;
                        }
                        let last = to_img(st.points[st.points.len() - 1]);
                        let mid = ((prev.0 + last.0) * 0.5, (prev.1 + last.1) * 0.5);
                        draw_quad_bezier(&mut rgba, w, h, prev, mid, last, r, color);
                    }
                }
            }
            EditorTool::Eraser => {}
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

#[allow(clippy::too_many_arguments)]
fn adjust_row<F>(
    key: &'static str,
    label: &'static str,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    set: F,
    t: Theme,
) -> El
where
    F: Fn(&mut PhotoEditorState, f32) + Copy + 'static,
{
    let pct = (value * 100.0).round() as i32;
    row()
        .key(key)
        .w_full()
        .h(32.0)
        .gap(8.0)
        .center_y()
        .child(
            text(label)
                .font(TextStyle::new(12.5, 500.0))
                .color(t.text_secondary)
                .w(110.0),
        )
        .child(
            el().key(format!("{key}-minus"))
                .role("button")
                .label(format!("Уменьшить {label}"))
                .size(26.0, 26.0)
                .radius(8.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                .center()
                .on_press(move |s: &mut State| {
                    if let Some(ed) = s.media.photo_editor.as_mut() {
                        set(ed, (value - step).clamp(min, max));
                    }
                })
                .child(text("−").font(TextStyle::new(14.0, 700.0)).color(t.text)),
        )
        .child(
            el().grow(1.0)
                .h(6.0)
                .radius(3.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                .child(
                    el().h(6.0)
                        .radius(3.0)
                        .w((((value - min) / (max - min)).clamp(0.0, 1.0) * 280.0).max(4.0))
                        .fill(tg_blue()),
                ),
        )
        .child(
            el().key(format!("{key}-plus"))
                .role("button")
                .label(format!("Увеличить {label}"))
                .size(26.0, 26.0)
                .radius(8.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
                .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
                .center()
                .on_press(move |s: &mut State| {
                    if let Some(ed) = s.media.photo_editor.as_mut() {
                        set(ed, (value + step).clamp(min, max));
                    }
                })
                .child(text("+").font(TextStyle::new(14.0, 700.0)).color(t.text)),
        )
        .child(
            text(format!("{pct}%"))
                .font(TextStyle::new(12.0, 600.0))
                .color(t.text)
                .w(42.0),
        )
}

pub fn photo_editor_modal(s: &State, t: Theme) -> El {
    let Some(ed) = &s.media.photo_editor else {
        return el().size(0.0, 0.0);
    };

    let mut overlay_shape = Shape::new().view_box(CANVAS_W, CANVAS_H);
    for st in &ed.strokes {
        overlay_shape = add_stroke_to_shape(overlay_shape, st);
    }
    if let Some(st) = &ed.active_stroke {
        overlay_shape = add_stroke_to_shape(overlay_shape, st);
    }

    let sx = if ed.flip_h { -1.0 } else { 1.0 };
    let sy = if ed.flip_v { -1.0 } else { 1.0 };
    let rot = ed.rotation_q as f32 * std::f32::consts::FRAC_PI_2;
    let (eb, ec, es) = ed.effective_bcs();

    let img = if let Some(dec) = s
        .media
        .images
        .get(&ed.path, false)
        .or_else(|| s.media.images.get(&ed.path, true))
    {
        el().size(CANVAS_W, CANVAS_H)
            .scale_xy(sx, sy)
            .rotate(rot)
            .brightness(eb)
            .contrast(ec)
            .saturate(es)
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
        .continuous_corners()
        .clip_rounded(14.0)
        .fill(Color::srgb_u8(0x0A, 0x0C, 0x10))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
        .center()
        .on_drag(|s: &mut State, d: &mut Drag, _tx: &mut rune::Tx| {
            let Some(ed) = s.media.photo_editor.as_mut() else {
                return;
            };
            let nx = (d.x / CANVAS_W).clamp(0.0, 1.0);
            let ny = (d.y / CANVAS_H).clamp(0.0, 1.0);
            if ed.tool == EditorTool::Eraser {
                if matches!(d.phase, Phase::Down | Phase::Move) {
                    let thr = ((ed.brush_radius * 2.5) / CANVAS_W).max(0.025);
                    let thr2 = thr * thr;
                    ed.strokes.retain(|st| {
                        !st.points
                            .iter()
                            .any(|&(px, py)| (px - nx).powi(2) + (py - ny).powi(2) <= thr2)
                    });
                }
                return;
            }
            match d.phase {
                Phase::Down => {
                    ed.active_stroke = Some(EditorStroke {
                        tool: ed.tool,
                        points: vec![(nx, ny)],
                        color: ed.brush_color,
                        radius: ed.brush_radius,
                    });
                }
                Phase::Move => {
                    if let Some(st) = ed.active_stroke.as_mut() {
                        if st.tool.is_shape() {
                            if st.points.len() == 1 {
                                st.points.push((nx, ny));
                            } else if let Some(last) = st.points.last_mut() {
                                *last = (nx, ny);
                            }
                        } else {
                            st.points.push((nx, ny));
                        }
                    }
                }
                Phase::Up => {
                    if let Some(st) = ed.active_stroke.take() {
                        ed.strokes.push(st);
                        ed.redo_strokes.clear();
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

    let tab_btn = |tab: EditorTab, label: &'static str| -> El {
        let active = ed.tab == tab;
        el().key(format!("pe-tab-{label}"))
            .role("button")
            .label(label)
            .checked(active)
            .grow(1.0)
            .h(28.0)
            .radius(8.0)
            .continuous_corners()
            .fill(if active {
                Color::srgb_u8(0x2F, 0x34, 0x40)
            } else {
                Color::TRANSPARENT
            })
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08))
            .motion(motion::SNAPPY)
            .center()
            .on_press(move |s: &mut State| {
                if let Some(ed) = s.media.photo_editor.as_mut() {
                    ed.tab = tab;
                }
            })
            .child(
                text(label)
                    .font(TextStyle::new(12.0, if active { 600.0 } else { 500.0 }))
                    .color(if active { Color::WHITE } else { t.text_secondary }),
            )
    };

    let tabs = row()
        .w_full()
        .h(34.0)
        .padding(3.0)
        .gap(3.0)
        .radius(10.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x05))
        .border(0.5, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C))
        .child(tab_btn(EditorTab::Draw, "Кисти"))
        .child(tab_btn(EditorTab::Filters, "Фильтры"))
        .child(tab_btn(EditorTab::Adjust, "Цвет"))
        .child(tab_btn(EditorTab::Transform, "Поворот"));

    let tool_body = match ed.tab {
        EditorTab::Draw => {
            let mut tools = row().w_full().gap(5.0).flex_wrap();
            for tool in EditorTool::ALL {
                let active = ed.tool == tool;
                tools = tools.child(
                    el().key(format!("pe-tool-{}", tool.label()))
                        .role("button")
                        .label(tool.label())
                        .checked(active)
                        .h(28.0)
                        .px(10.0)
                        .radius(9.0)
                        .continuous_corners()
                        .fill(if active {
                            tg_blue().alpha(0.22)
                        } else {
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
                        })
                        .border(
                            0.5,
                            if active {
                                tg_blue().alpha(0.55)
                            } else {
                                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0A)
                            },
                        )
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .on_press(move |s: &mut State| {
                            if let Some(ed) = s.media.photo_editor.as_mut() {
                                ed.tool = tool;
                            }
                        })
                        .child(
                            text(tool.label())
                                .font(TextStyle::new(11.5, 600.0))
                                .color(if active { tg_blue() } else { t.text }),
                        ),
                );
            }

            let colors: [[u8; 4]; 10] = [
                [0xFF, 0xFF, 0xFF, 0xFF],
                [0x15, 0x18, 0x1F, 0xFF],
                [0xFF, 0x45, 0x3A, 0xFF],
                [0xFF, 0x9F, 0x0A, 0xFF],
                [0xFF, 0xD6, 0x0A, 0xFF],
                [0x30, 0xD1, 0x58, 0xFF],
                [0x64, 0xD2, 0xFF, 0xFF],
                [0x2D, 0x8C, 0xEB, 0xFF],
                [0xBF, 0x5A, 0xF2, 0xFF],
                [0xFF, 0x37, 0x5F, 0xFF],
            ];
            let mut color_row = row().gap(6.0).center_y();
            for (ci, c) in colors.into_iter().enumerate() {
                let active = ed.brush_color == c;
                color_row = color_row.child(
                    el().key(format!("pe-col-{ci}"))
                        .role("button")
                        .label("Цвет кисти")
                        .size(21.0, 21.0)
                        .radius(10.5)
                        .fill(Color::srgba_u8(c[0], c[1], c[2], c[3]))
                        .border(
                            if active { 2.5 } else { 1.0 },
                            if active {
                                Color::WHITE
                            } else {
                                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x24)
                            },
                        )
                        .press_scale(0.9)
                        .on_press(move |s: &mut State| {
                            if let Some(ed) = s.media.photo_editor.as_mut() {
                                ed.brush_color = c;
                            }
                        }),
                );
            }

            let mut size_row = row().gap(4.0).center_y();
            for (si, r) in [3.0_f32, 6.0, 12.0, 20.0].into_iter().enumerate() {
                let active = (ed.brush_radius - r).abs() < 0.5;
                let dot_sz = (r * 0.55 + 4.0).min(15.0);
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

            col()
                .w_full()
                .gap(8.0)
                .child(tools)
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .child(color_row)
                        .child(size_row),
                )
        }
        EditorTab::Filters => {
            let mut pills = row().w_full().gap(6.0).flex_wrap();
            for f in PhotoFilter::ALL {
                let active = ed.filter == f;
                pills = pills.child(
                    el().key(format!("pe-filter-{}", f.label()))
                        .role("button")
                        .label(f.label())
                        .checked(active)
                        .h(34.0)
                        .px(14.0)
                        .radius(10.0)
                        .continuous_corners()
                        .fill(if active {
                            tg_blue().alpha(0.24)
                        } else {
                            Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
                        })
                        .border(
                            0.5,
                            if active {
                                tg_blue().alpha(0.6)
                            } else {
                                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C)
                            },
                        )
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
                        .center()
                        .on_press(move |s: &mut State| {
                            if let Some(ed) = s.media.photo_editor.as_mut() {
                                ed.filter = f;
                            }
                        })
                        .child(
                            text(f.label())
                                .font(TextStyle::new(12.5, 600.0))
                                .color(if active { Color::WHITE } else { t.text_secondary }),
                        ),
                );
            }
            col().w_full().gap(8.0).child(pills)
        }
        EditorTab::Adjust => col()
            .w_full()
            .gap(6.0)
            .child(adjust_row(
                "pe-adj-brightness",
                "Яркость",
                ed.brightness,
                0.5,
                1.5,
                0.08,
                |e, v| e.brightness = v,
                t,
            ))
            .child(adjust_row(
                "pe-adj-contrast",
                "Контраст",
                ed.contrast,
                0.5,
                1.5,
                0.08,
                |e, v| e.contrast = v,
                t,
            ))
            .child(adjust_row(
                "pe-adj-saturate",
                "Насыщенность",
                ed.saturate,
                0.0,
                2.0,
                0.1,
                |e, v| e.saturate = v,
                t,
            )),
        EditorTab::Transform => {
            let tbtn = |key: &'static str, lbl: &'static str, f: fn(&mut PhotoEditorState)| -> El {
                el().key(key)
                    .role("button")
                    .label(lbl)
                    .grow(1.0)
                    .h(36.0)
                    .radius(10.0)
                    .continuous_corners()
                    .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
                    .border(0.5, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E))
                    .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                    .center()
                    .on_press(move |s: &mut State| {
                        if let Some(ed) = s.media.photo_editor.as_mut() {
                            f(ed);
                        }
                    })
                    .child(text(lbl).font(TextStyle::new(12.5, 600.0)).color(t.text))
            };
            row()
                .w_full()
                .gap(8.0)
                .child(tbtn("pe-rot-l", "↺ -90°", |ed| ed.rotation_q = (ed.rotation_q + 3) % 4))
                .child(tbtn("pe-rot-r", "↻ +90°", |ed| ed.rotation_q = (ed.rotation_q + 1) % 4))
                .child(tbtn("pe-flip-h", "⇄ Гориз.", |ed| ed.flip_h = !ed.flip_h))
                .child(tbtn("pe-flip-v", "⇅ Верт.", |ed| ed.flip_v = !ed.flip_v))
        }
    };

    let opt_chip = |key: &'static str, lbl: String, active: bool, f: fn(&mut PhotoEditorState)| -> El {
        el().key(key)
            .role("button")
            .label(lbl.clone())
            .checked(active)
            .h(28.0)
            .px(10.0)
            .radius(9.0)
            .continuous_corners()
            .fill(if active {
                tg_blue().alpha(0.20)
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06)
            })
            .border(
                0.5,
                if active {
                    tg_blue().alpha(0.55)
                } else {
                    Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0E)
                },
            )
            .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
            .center()
            .on_press(move |s: &mut State| {
                if let Some(ed) = s.media.photo_editor.as_mut() {
                    f(ed);
                }
            })
            .child(
                text(lbl)
                    .font(TextStyle::new(11.5, 600.0))
                    .color(if active { tg_blue() } else { t.text_secondary }),
            )
    };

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
            row()
                .gap(6.0)
                .center_y()
                .child(
                    el().key("pe-undo")
                        .role("button")
                        .label("Отменить штрих")
                        .h(28.0)
                        .px(10.0)
                        .radius(8.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                        .center()
                        .on_press(|s: &mut State| {
                            if let Some(ed) = s.media.photo_editor.as_mut()
                                && let Some(st) = ed.strokes.pop()
                            {
                                ed.redo_strokes.push(st);
                            }
                        })
                        .child(text("↶").font(TextStyle::new(14.0, 600.0)).color(t.text)),
                )
                .child(
                    el().key("pe-redo")
                        .role("button")
                        .label("Вернуть штрих")
                        .h(28.0)
                        .px(10.0)
                        .radius(8.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                        .center()
                        .on_press(|s: &mut State| {
                            if let Some(ed) = s.media.photo_editor.as_mut()
                                && let Some(st) = ed.redo_strokes.pop()
                            {
                                ed.strokes.push(st);
                            }
                        })
                        .child(text("↷").font(TextStyle::new(14.0, 600.0)).color(t.text)),
                )
                .child(
                    el().key("pe-reset")
                        .role("button")
                        .label("Сбросить правки")
                        .h(28.0)
                        .px(10.0)
                        .radius(8.0)
                        .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x07))
                        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x14))
                        .center()
                        .on_press(|s: &mut State| {
                            if let Some(ed) = s.media.photo_editor.as_mut() {
                                ed.rotation_q = 0;
                                ed.flip_h = false;
                                ed.flip_v = false;
                                ed.filter = PhotoFilter::None;
                                ed.brightness = 1.0;
                                ed.contrast = 1.0;
                                ed.saturate = 1.0;
                                ed.strokes.clear();
                                ed.redo_strokes.clear();
                            }
                        })
                        .child(text("Сброс").font(TextStyle::new(11.5, 600.0)).color(t.text_secondary)),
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
                ),
        );

    let send_opts = row()
        .w_full()
        .gap(6.0)
        .center_y()
        .child(opt_chip("pe-opt-spoiler", "Спойлер".into(), ed.has_spoiler, |e| {
            e.has_spoiler = !e.has_spoiler;
        }))
        .child(opt_chip("pe-opt-above", "Текст сверху".into(), ed.caption_above, |e| {
            e.caption_above = !e.caption_above;
        }))
        .child(opt_chip(
            "pe-opt-ttl",
            ed.self_destruct_label().into(),
            ed.self_destruct_mode > 0,
            |e| {
                e.self_destruct_mode = (e.self_destruct_mode + 1) % 5;
            },
        ));

    let caption_and_send = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            text_input(&ed.caption, TextStyle::new(13.5, 400.0))
                .selection_style(crate::state::selection_style())
                .key("pe-caption")
                .label("Подпись к фото")
                .placeholder("Добавить подпись…", t.text_secondary)
                .color(t.text)
                .grow(1.0)
                .h(36.0)
                .px(12.0)
                .radius(10.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x06))
                .border(0.5, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x10))
                .on_edit(|s: &mut State| {
                    &mut s.media.photo_editor.as_mut().unwrap().caption
                }),
        )
        .child(
            el().key("pe-send")
                .role("button")
                .label("Отправить в чат")
                .h(36.0)
                .px(18.0)
                .radius(10.0)
                .continuous_corners()
                .fill(tg_blue())
                .hover(tg_blue().alpha(0.88))
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(|s: &mut State| s.start_photo_editor_send())
                .child(
                    text("Отправить")
                        .font(TextStyle::new(13.0, 700.0))
                        .color(Color::WHITE),
                ),
        );

    let card = col()
        .key("photo-editor-card")
        .w(612.0)
        .padding(16.0)
        .gap(10.0)
        .radius(18.0)
        .continuous_corners()
        .fill(Color::srgba_u8(0x14, 0x16, 0x1C, 0xFA))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x12))
        .shadow(16.0, 44.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x7A))
        .on_press(|_: &mut State| {})
        .child(header)
        .child(canvas)
        .child(tabs)
        .child(tool_body)
        .child(el().w_full().h(0.5).fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x0C)))
        .child(send_opts)
        .child(caption_and_send);

    el().key("photo-editor-backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x78))
        .backdrop_blur(BackdropBlur::new(18.0))
        .center()
        .on_press(|s: &mut State| s.media.photo_editor = None)
        .child(card)
}
