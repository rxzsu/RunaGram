use super::*;

const VIDEO_W: f32 = 880.0;
const VIDEO_H: f32 = 500.0;
const HUD_W: f32 = 380.0;
const SCRUB_W: f32 = HUD_W - 28.0;
const SCRUB_H: f32 = 16.0;
const SCRUB_KNOB: f32 = 10.0;
const SCRUB_TRACK_H: f32 = 3.0;

pub fn video_player_modal(s: &State, t: Theme) -> El {
    let Some(v) = &s.video_overlay else {
        return el().size(0.0, 0.0);
    };
    let close_btn = el()
        .key("video-close")
        .role("button")
        .label("Закрыть видеоплеер")
        .pin(None, Some(18.0), Some(18.0), None)
        .size(34.0, 34.0)
        .radius(17.0)
        .fill(Color::srgba_u8(0x14, 0x16, 0x1C, 0xB8))
        .backdrop_blur(BackdropBlur::new(18.0).saturate(1.4).brightness(1.02))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A))
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1E))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text("✕")
                .font(TextStyle::new(13.0, 600.0))
                .color(Color::WHITE),
        )
        .on_press(|s: &mut State| s.close_video());

    let video_area = if let Some(p) = &v.player {
        el()
            .key("video-frame")
            .size(VIDEO_W, VIDEO_H)
            .radius(12.0)
            .clip_rounded(12.0)
            .fill(Color::srgba_u8(0x0E, 0x10, 0x16, 0x40))
            .on_press(|s: &mut State| s.toggle_video())
            .video(p, SurfaceFit::Fit)
    } else {
        el()
            .key("video-placeholder")
            .size(VIDEO_W, VIDEO_H)
            .radius(12.0)
            .fill(Color::srgba_u8(0x0E, 0x10, 0x15, 0xF0))
            .center()
            .child(
                col()
                    .gap(10.0)
                    .center()
                    .child(
                        el().size(48.0, 48.0)
                            .radius(24.0)
                            .border(1.5, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x35))
                            .center()
                            .child(
                                el().size(18.0, 18.0).shape(Shape::new().stroke_svg(
                                    "M4.5 3.0 L13.5 9.0 L4.5 15.0 Z",
                                    1.6,
                                    LineCap::Round,
                                    Color::WHITE,
                                )),
                            ),
                    )
                    .child(
                        text(v.status_text())
                            .font(SMALL_12_STYLE)
                            .color(t.text_secondary),
                    ),
            )
    };

    let scrub = if v.player.is_some() {
        video_scrub_bar(v, SCRUB_W)
    } else {
        el().size(SCRUB_W, SCRUB_H)
    };

    let playing = v.player.as_ref().is_some_and(|p| p.is_playing());
    let (cur_s, dur_s, muted, rate, dims) = v
        .player
        .as_ref()
        .map(|p| {
            (
                p.time(),
                p.duration().unwrap_or(0.0),
                p.muted(),
                p.rate(),
                p.natural_size().unwrap_or((0, 0)),
            )
        })
        .unwrap_or((0.0, 0.0, false, 1.0, (0, 0)));
    let shown_time = v.scrub_target.unwrap_or(cur_s).clamp(0.0, dur_s.max(0.0));
    let speed_lbl = if (rate - 1.0).abs() < 0.05 {
        "1×".to_string()
    } else if (rate - 1.25).abs() < 0.05 {
        "1.25×".to_string()
    } else if (rate - 1.5).abs() < 0.05 {
        "1.5×".to_string()
    } else if (rate - 2.0).abs() < 0.05 {
        "2×".to_string()
    } else {
        format!("{rate:.2}×")
    };
    let quality_lbl = if dims.1 > 0 {
        format!("{}p", dims.1)
    } else {
        "HD".to_string()
    };

    let toggle_btn = el()
        .key("video-toggle")
        .role("button")
        .label(if playing { "Пауза" } else { "Смотреть" })
        .size(30.0, 30.0)
        .radius(15.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .press_scale(0.9)
        .motion(motion::SNAPPY)
        .center()
        .child(if playing {
            row()
                .gap(3.0)
                .center()
                .child(el().w(2.5).h(12.0).radius(1.25).fill(Color::WHITE))
                .child(el().w(2.5).h(12.0).radius(1.25).fill(Color::WHITE))
        } else {
            el().size(13.0, 13.0).shape(Shape::new().stroke_svg(
                "M3.0 1.5 L11.0 6.5 L3.0 11.5 Z",
                1.6,
                LineCap::Round,
                Color::WHITE,
            ))
        })
        .on_press(|s: &mut State| s.toggle_video());

    let mute_icon = if muted {
        Shape::new()
            .stroke_svg("M3.0 6.0 L5.8 6.0 L9.2 3.2 L9.2 12.8 L5.8 10.0 L3.0 10.0 Z", 1.4, LineCap::Round, Color::WHITE)
            .stroke_svg("M11.6 6.2 L14.6 9.8", 1.4, LineCap::Round, Color::srgba_u8(0xFF, 0x7A, 0x72, 0xFF))
            .stroke_svg("M14.6 6.2 L11.6 9.8", 1.4, LineCap::Round, Color::srgba_u8(0xFF, 0x7A, 0x72, 0xFF))
    } else {
        Shape::new()
            .stroke_svg("M3.0 6.0 L5.8 6.0 L9.2 3.2 L9.2 12.8 L5.8 10.0 L3.0 10.0 Z", 1.4, LineCap::Round, Color::WHITE)
            .stroke_svg("M11.6 5.6 Q13.6 8.0 11.6 10.4", 1.4, LineCap::Round, Color::WHITE)
    };
    let mute_btn = el()
        .key("video-mute")
        .role("button")
        .label(if muted { "Включить звук" } else { "Выключить звук" })
        .size(30.0, 30.0)
        .radius(15.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .press_scale(0.9)
        .motion(motion::SNAPPY)
        .center()
        .child(el().size(16.0, 16.0).shape(mute_icon))
        .on_press(|s: &mut State| s.toggle_video_mute());

    let speed_btn = el()
        .key("video-speed")
        .role("button")
        .label("Скорость воспроизведения")
        .h(26.0)
        .px(7.0)
        .radius(13.0)
        .hover(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16))
        .press_scale(0.92)
        .motion(motion::SNAPPY)
        .center()
        .child(
            text(speed_lbl)
                .font(TextStyle::new(11.5, 600.0))
                .color(Color::WHITE),
        )
        .on_press(|s: &mut State| s.cycle_video_speed());

    let quality_lbl_el = text(quality_lbl)
        .font(TextStyle::new(11.0, 500.0))
        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x8A));

    let hud_visible = !playing
        || v.scrub_target.is_some()
        || v.last_activity.elapsed().as_secs_f32() < 2.2;
    let hud_opacity = if hud_visible { 1.0 } else { 0.0 };

    let hud = col()
        .key("video-hud")
        .w(HUD_W)
        .px(14.0)
        .py(8.0)
        .gap(4.0)
        .radius(16.0)
        .continuous_corners()
        .fill(Color::srgba_u8(
            0x14,
            0x16,
            0x1C,
            if playing { 0xC8 } else { 0x9C },
        ))
        .backdrop_blur(BackdropBlur::new(22.0).saturate(1.6).brightness(1.04))
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x18))
        .shadow(8.0, 24.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x55))
        .opacity(hud_opacity)
        .motion(motion::SNAPPY)
        .on_press(|_: &mut State| {})
        .child(
            row()
                .w_full()
                .h(28.0)
                .center_y()
                .gap(6.0)
                .child(mute_btn)
                .child(el().grow(1.0))
                .child(toggle_btn)
                .child(el().grow(1.0))
                .child(quality_lbl_el)
                .child(speed_btn),
        )
        .child(scrub)
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    text(clock_label(shown_time))
                        .font(TextStyle::new(11.0, 500.0))
                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0xCC)),
                )
                .child(
                    text(clock_label(dur_s))
                        .font(TextStyle::new(11.0, 500.0))
                        .color(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x7A)),
                ),
        );

    let stage = col()
        .gap(16.0)
        .center()
        .on_press(|_: &mut State| {})
        .on_pointer_move(|s: &mut State, _| s.touch_video_hud())
        .child(video_area)
        .child(hud);

    el().key("video-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .focusable(true)
        .fill(Color::srgba_u8(0x0A, 0x0C, 0x12, 0x64))
        .backdrop_blur(BackdropBlur::new(26.0).saturate(1.2))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .on_key(|s: &mut State, ev: &rune::KeyEvent, _| {
            if ev.key == rune::Key::Escape {
                s.close_video();
                return true;
            }
            false
        })
        .on_pointer_move(|s: &mut State, _| s.touch_video_hud())
        .on_press(|s: &mut State| s.close_video())
        .center()
        .child(stage)
        .child(close_btn.opacity(hud_opacity).motion(motion::SNAPPY))
}

const SMALL_12_STYLE: TextStyle = TextStyle::new(12.0, 400.0);

fn video_scrub_bar(v: &crate::state::VideoOverlay, width: f32) -> El {
    let duration = v
        .player
        .as_ref()
        .and_then(|p| p.duration())
        .filter(|d| *d > 0.0)
        .unwrap_or(0.0);
    let shown = v
        .scrub_target
        .unwrap_or_else(|| v.player.as_ref().map_or(0.0, |p| p.time()))
        .clamp(0.0, duration.max(0.0));
    let progress = if duration > 0.0 {
        (shown / duration).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    let travel = (width - SCRUB_KNOB).max(1.0);
    let to_frac = move |x: f32| ((x - SCRUB_KNOB / 2.0) / travel).clamp(0.0, 1.0);
    el().key("video-scrub")
        .role("slider")
        .label("Позиция видео")
        .range_value(shown, 0.0, duration.max(1e-6))
        .on_step(|s: &mut State, steps, _| {
            s.seek_video_by(steps as f64 * 5.0);
        })
        .on_set_value(|s: &mut State, value, _| {
            s.seek_video_to(value);
        })
        .size(width, SCRUB_H)
        .on_drag(move |s: &mut State, d: &mut Drag, _tx| {
            let frac = to_frac(d.x);
            match d.phase {
                Phase::Down => s.video_scrub_begin(frac),
                Phase::Move => s.video_scrub_move(frac),
                Phase::Up => s.video_scrub_end(frac, d.cancelled()),
            }
        })
        .child(
            el().key("video-scrub-track")
                .size(width, SCRUB_TRACK_H)
                .absolute(0.0, (SCRUB_H - SCRUB_TRACK_H) / 2.0)
                .radius(SCRUB_TRACK_H / 2.0)
                .fill(Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x28))
                .a11y_hidden(),
        )
        .child(
            el().key("video-scrub-fill")
                .size(SCRUB_KNOB / 2.0 + progress * travel, SCRUB_TRACK_H)
                .absolute(0.0, (SCRUB_H - SCRUB_TRACK_H) / 2.0)
                .radius(SCRUB_TRACK_H / 2.0)
                .fill(Color::WHITE)
                .a11y_hidden(),
        )
        .child(
            el().key("video-scrub-knob")
                .size(SCRUB_KNOB, SCRUB_KNOB)
                .absolute(progress * travel, (SCRUB_H - SCRUB_KNOB) / 2.0)
                .radius(SCRUB_KNOB / 2.0)
                .fill(Color::WHITE)
                .a11y_hidden(),
        )
}

fn clock_label(secs: f64) -> String {
    let total = secs.max(0.0).round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let sec = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m:02}:{sec:02}")
    }
}
