use super::*;

pub(super) fn appearance_detail(s: &State, t: Theme) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(section_label("Статус и присутствие", t))
        .child(list_card(vec![
            switch_row(
                "pref-online-dot",
                "Точка «в сети»",
                s.prefs.online_dot,
                |s: &mut State| s.toggle_online_dot(),
                t,
            ),
        ]))
        .child(section_label("Подарки", t))
        .child(list_card(vec![switch_row(
            "pref-gift-animations",
            "Анимации подарков",
            s.prefs.gift_animations,
            |s: &mut State| s.toggle_gift_animations(),
            t,
        )]))
        .child(section_label("Эмодзи и эффекты", t))
        .child(list_card(vec![
            switch_row(
                "opt-animated-emoji",
                "Анимированные эмодзи",
                !option_on(s, "disable_animated_emoji"),
                |s: &mut State| s.toggle_option("disable_animated_emoji"),
                t,
            ),
            cycle_row(
                "pref-font-scale",
                "Масштаб шрифта",
                &format!("{}%", (s.prefs.font_scale * 100.0).round() as i32),
                |s: &mut State| s.cycle_font_scale(),
                t,
            ),
        ]))
        .child(section_label("Энергосбережение", t))
        .child(list_card(vec![
            switch_row(
                "pref-power-gifs",
                "Автовоспроизведение GIF",
                s.prefs.power_autoplay_gifs,
                |s: &mut State| {
                    s.prefs.power_autoplay_gifs = !s.prefs.power_autoplay_gifs;
                    s.persist_prefs();
                },
                t,
            ),
            switch_row(
                "pref-power-videos",
                "Автовоспроизведение видео",
                s.prefs.power_autoplay_videos,
                |s: &mut State| {
                    s.prefs.power_autoplay_videos = !s.prefs.power_autoplay_videos;
                    s.persist_prefs();
                },
                t,
            ),
            switch_row(
                "pref-power-stickers",
                "Анимации стикеров",
                s.prefs.power_animate_stickers,
                |s: &mut State| {
                    s.prefs.power_animate_stickers = !s.prefs.power_animate_stickers;
                    s.persist_prefs();
                },
                t,
            ),
            switch_row(
                "pref-power-blur",
                "Эффекты размытия (Blur)",
                s.prefs.power_blur_effects,
                |s: &mut State| {
                    s.prefs.power_blur_effects = !s.prefs.power_blur_effects;
                    s.persist_prefs();
                },
                t,
            ),
        ]))
        .child(section_label("Акцентный цвет", t))
        .child(accent_picker(s, t))
        .child(section_label("Акцент профиля", t))
        .child(profile_accent_picker(s, t))
        .child(section_label("Язык TDLib", t))
        .child(language_picker(s, t))
        .child(section_label("Обои чатов", t))
        .child(wallpaper_picker(s, t))
        .child(status_line(s, t))
}

fn accent_swatch(id: i32, color: Color, selected: bool) -> El {
    el().key(format!("accent-{id}"))
        .role("button")
        .label(format!("Акцентный цвет {id}"))
        .checked(selected)
        .size(26.0, 26.0)
        .radius(13.0)
        .fill(color)
        .border(
            if selected { 2.0 } else { 1.0 },
            if selected {
                Color::WHITE
            } else {
                Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A)
            },
        )
        .shadow(2.0, 6.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x40))
        .press_scale(0.9)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut State| s.set_accent(id))
}

fn accent_picker(s: &State, t: Theme) -> El {
    let mut swatches = row().w_full().gap(8.0).center_y().flex_wrap();
    for id in ACCENT_IDS {
        let rgb = accent_rgb(id);
        let color = Color::srgb_u8(
            ((rgb >> 16) & 0xFF) as u8,
            ((rgb >> 8) & 0xFF) as u8,
            (rgb & 0xFF) as u8,
        );
        swatches = swatches.child(accent_swatch(id, color, s.prefs.accent_color_id == id));
    }
    for c in &s.settings.custom_accents {
        let color = Color::srgb_u8(
            ((c.rgb >> 16) & 0xFF) as u8,
            ((c.rgb >> 8) & 0xFF) as u8,
            (c.rgb & 0xFF) as u8,
        );
        swatches = swatches.child(accent_swatch(c.id, color, s.prefs.accent_color_id == c.id));
    }
    glass_card()
        .gap(10.0)
        .padding(14.0)
        .child(text("Акцент приложения").font(BODY_13).color(t.text))
        .child(swatches)
        .child(
            text("Меняет цвет кнопок и ссылок RunaGram. В Telegram — для Premium.")
                .font(SMALL_12)
                .color(t.text_secondary)
                .wrap(),
        )
}

fn wallpaper_picker(s: &State, t: Theme) -> El {
    if s.media.installed_backgrounds.is_empty() {
        return col()
            .w_full()
            .padding(14.0)
            .radius(16.0)
            .continuous_corners()
            .fill(card_bg())
            .border_gradient(1.0, card_top_border(), card_bottom_border())
            .child(
                text("Обои загружаются из Telegram…")
                    .font(SMALL_12)
                    .color(t.text_secondary),
            );
    }
    let mut grid = row().w_full().gap(8.0).wrap();
    for bg in s.media.installed_backgrounds.iter().take(12) {
        let fill_color = bg
            .fill_rgb
            .map(|rgb| {
                Color::srgb_u8(
                    ((rgb >> 16) & 0xFF) as u8,
                    ((rgb >> 8) & 0xFF) as u8,
                    (rgb & 0xFF) as u8,
                )
            })
            .unwrap_or_else(|| Color::srgb_u8(0x16, 0x1B, 0x24));
        let path_clone = bg.path.clone();
        let rgb_clone = bg.fill_rgb;
        let is_selected = match (&s.media.default_wallpaper_path, &bg.path) {
            (Some(cur), Some(p)) => cur == p,
            _ => s.media.default_wallpaper_rgb.is_some() && s.media.default_wallpaper_rgb == bg.fill_rgb,
        };
        let thumb = if let Some(p) = &bg.path
            && let Some(decoded) = s.media.images.get(p, false)
        {
            el().size(56.0, 42.0)
                .radius(10.0)
                .clip_rounded(10.0)
                .pixels_fit(&decoded.pixels, SurfaceFit::Fill)
        } else {
            el().size(56.0, 42.0)
                .radius(10.0)
                .fill(fill_color)
        };
        let bg_id = bg.id;
        grid = grid.child(
            el().key(format!("wp-bg-{bg_id}"))
                .role("button")
                .label(format!("Обои {}", bg.name))
                .size(56.0, 42.0)
                .radius(10.0)
                .border(
                    if is_selected { 2.0 } else { 1.0 },
                    if is_selected {
                        tg_blue()
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x16)
                    },
                )
                .press_scale(0.94)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State| {
                    s.select_wallpaper(bg_id, path_clone.clone(), rgb_clone);
                })
                .child(thumb),
        );
    }
    glass_card()
        .gap(10.0)
        .padding(14.0)
        .child(
            text("Фон переписки").font(BODY_13).color(t.text),
        )
        .child(grid)
}

fn profile_accent_picker(s: &State, _t: Theme) -> El {
    let mut swatches = row().w_full().gap(8.0).center_y().flex_wrap();
    for id in ACCENT_IDS {
        let rgb = accent_rgb(id);
        let color = Color::srgb_u8(
            ((rgb >> 16) & 0xFF) as u8,
            ((rgb >> 8) & 0xFF) as u8,
            (rgb & 0xFF) as u8,
        );
        let selected = s.settings.profile_accent_id == id;
        swatches = swatches.child(
            el().key(format!("prof-accent-{id}"))
                .role("button")
                .label(format!("Акцент профиля {id}"))
                .checked(selected)
                .size(24.0, 24.0)
                .radius(12.0)
                .fill(color)
                .border(
                    if selected { 2.0 } else { 1.0 },
                    if selected {
                        Color::WHITE
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A)
                    },
                )
                .press_scale(0.9)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State| s.set_profile_accent(id)),
        );
    }
    for c in s.settings.profile_accents.iter().take(14) {
        let color = Color::srgb_u8(
            ((c.rgb >> 16) & 0xFF) as u8,
            ((c.rgb >> 8) & 0xFF) as u8,
            (c.rgb & 0xFF) as u8,
        );
        let cid = c.id;
        let selected = s.settings.profile_accent_id == cid;
        swatches = swatches.child(
            el().key(format!("prof-accent-c-{cid}"))
                .role("button")
                .label(format!("Акцент профиля {cid}"))
                .checked(selected)
                .size(24.0, 24.0)
                .radius(12.0)
                .fill(color)
                .border(
                    if selected { 2.0 } else { 1.0 },
                    if selected {
                        Color::WHITE
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x1A)
                    },
                )
                .press_scale(0.9)
                .motion(motion::SNAPPY)
                .on_press(move |s: &mut State| s.set_profile_accent(cid)),
        );
    }
    glass_card().gap(8.0).padding(14.0).child(swatches)
}

fn language_picker(s: &State, _t: Theme) -> El {
    let cur = s
        .settings
        .string_options
        .get("language_pack_id")
        .map(|x| x.as_str())
        .unwrap_or("ru");
    let mut chips = row().w_full().gap(6.0).flex_wrap();
    if s.settings.language_packs.is_empty() {
        for (id, label) in [("ru", "Русский"), ("en", "English")] {
            let selected = cur == id;
            let pid = id.to_string();
            chips = chips.child(
                el().key(format!("lang-{id}"))
                    .role("button")
                    .label(format!("Язык {label}"))
                    .h(30.0)
                    .px(12.0)
                    .radius(15.0)
                    .fill(if selected {
                        tg_blue()
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08)
                    })
                    .center()
                    .on_press(move |s: &mut State| s.set_language_pack(pid.clone()))
                    .child(text(label).font(SMALL_12).color(Color::WHITE)),
            );
        }
    } else {
        for lp in s.settings.language_packs.iter().take(12) {
            let selected = cur == lp.id;
            let pid = lp.id.clone();
            let label = if lp.native_name.is_empty() {
                lp.name.clone()
            } else {
                lp.native_name.clone()
            };
            chips = chips.child(
                el().key(format!("lang-{}", lp.id))
                    .role("button")
                    .label(format!("Язык {label}"))
                    .h(30.0)
                    .px(12.0)
                    .radius(15.0)
                    .fill(if selected {
                        tg_blue()
                    } else {
                        Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08)
                    })
                    .center()
                    .on_press(move |s: &mut State| s.set_language_pack(pid.clone()))
                    .child(text(label).font(SMALL_12).color(Color::WHITE)),
            );
        }
    }
    glass_card().gap(8.0).padding(14.0).child(chips)
}
