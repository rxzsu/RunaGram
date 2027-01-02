use super::*;
use super::icons::*;

fn loading_row(t: Theme) -> El {
    row()
        .key("loading-row")
        .w_full()
        .h(44.0)
        .px(14.0)
        .gap(10.0)
        .center_y()
        .child(devices_icon(icon_color()))
        .child(text("Загрузка…").font(BODY_13).color(t.text_secondary))
}

fn current_badge() -> El {
    row()
        .h(22.0)
        .px(9.0)
        .radius(9.0)
        .continuous_corners()
        .fill(Color::srgb_u8(0x3A, 0x3A, 0x3C))
        .center_y()
        .child(
            text("Это устройство")
                .font(TextStyle::new(10.5, 600.0))
                .color(Color::srgb_u8(0xF2, 0xF2, 0xF7)),
        )
}

fn session_card(session: &SessionInfo, t: Theme) -> El {
    let base_title = if session.app_name.trim().is_empty() {
        if session.device_model.trim().is_empty() {
            "Устройство".to_string()
        } else {
            session.device_model.clone()
        }
    } else if session.device_model.trim().is_empty() {
        session.app_name.clone()
    } else {
        format!("{} — {}", session.app_name, session.device_model)
    };
    let title = if session.app_version.trim().is_empty() {
        base_title
    } else {
        format!("{base_title} · v{}", session.app_version)
    };
    let mut os = String::new();
    if !session.platform.is_empty() {
        os.push_str(&session.platform);
    }
    if !session.system_version.is_empty() {
        if !os.is_empty() {
            os.push(' ');
        }
        os.push_str(&session.system_version);
    }
    if os.is_empty() {
        os = "Неизвестная платформа".into();
    }
    let mut net = String::new();
    if !session.ip_address.is_empty() {
        net.push_str(&session.ip_address);
    }
    if !session.location.is_empty() {
        if !net.is_empty() {
            net.push_str(" · ");
        }
        net.push_str(&session.location);
    }

    let mut meta = col().gap(3.0).grow(1.0).shrink().min_w(0.0).child(
        text(title)
            .font(TextStyle::new(14.5, 500.0))
            .color(t.text)
            .truncate(),
    );
    if net.is_empty() && session.last_active_date <= 0 {
        meta = meta.child(text(os.clone()).font(SMALL_12).color(secondary_label()));
    }
    let mut head = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(
            el()
                .size(38.0, 38.0)
                .radius(10.0)
                .continuous_corners()
                .fill(Color::srgb_u8(0x2C, 0x2C, 0x2E))
                .center()
                .child(os_icon(&session.platform, &session.system_version)),
        )
        .child(meta);
    if session.is_current {
        head = head.child(current_badge());
    } else if session.is_unconfirmed {
        head = head.child(status_pill(
            "Не подтверждён",
            Color::srgba_u8(0xFF, 0x9F, 0x0A, 0x1E),
            Color::srgb_u8(0xFF, 0xB3, 0x40),
        ));
    }

    let mut lines = vec![head];
    if !net.is_empty() || session.last_active_date > 0 || session.log_in_date > 0 {
        let mut sub = col().w_full().gap(2.5).ml(50.0);
        sub = sub.child(text(os).font(SMALL_12).color(secondary_label()));
        if !net.is_empty() {
            sub = sub.child(text(net).font(SMALL_12).color(secondary_label()));
        }
        if session.last_active_date > 0 {
            sub = sub.child(
                text(format!(
                    "Активность: {}",
                    crate::format::format_date_time(session.last_active_date)
                ))
                .font(SMALL_12)
                .color(secondary_label()),
            );
        }
        if session.log_in_date > 0 && session.log_in_date != session.last_active_date {
            sub = sub.child(
                text(format!(
                    "Вход: {}",
                    crate::format::format_date_time(session.log_in_date)
                ))
                .font(TextStyle::new(11.5, 400.0))
                .color(Color::srgb_u8(0x6E, 0x6E, 0x73)),
            );
        }
        lines.push(sub);
    }

    let id = session.id;
    let mut actions = row().w_full().ml(50.0).pt(4.0).gap(6.0).flex_wrap();
    actions = actions
        .child(chip_toggle(
            &format!("session-calls-{id}"),
            "Звонки",
            session.can_accept_calls,
            move |s: &mut State| s.toggle_session_calls(id),
        ))
        .child(chip_toggle(
            &format!("session-secret-{id}"),
            "Секр. чаты",
            session.can_accept_secret_chats,
            move |s: &mut State| s.toggle_session_secret_chats(id),
        ));
    if !session.is_current {
        actions = actions.child(
            el()
                .key(format!("session-terminate-{id}"))
                .role("button")
                .label("Завершить сеанс")
                .h(28.0)
                .px(11.0)
                .radius(9.0)
                .continuous_corners()
                .fill(Color::srgba_u8(0xFF, 0x69, 0x60, 0x14))
                .hover(Color::srgba_u8(0xFF, 0x69, 0x60, 0x24))
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .on_press(move |s: &mut State| s.terminate_session(id))
                .child(
                    text("Завершить")
                        .font(TextStyle::new(11.5, 600.0))
                        .color(Color::srgb_u8(0xFF, 0x69, 0x60)),
                ),
        );
    }
    lines.push(actions);
    glass_card()
        .padding(14.0)
        .gap(10.0)
        .children(lines)
        .key(format!("session-card-{}", session.id))
}

pub(super) fn devices_detail(s: &State, t: Theme) -> El {
    let mut out = col().w_full().gap(12.0);
    out = out.child(section_label("Активные сеансы", t));
    if s.settings.sessions.is_empty() {
        let row_el = if s.settings.sessions_loaded {
            row()
                .key("sessions-empty-row")
                .w_full()
                .h(44.0)
                .px(14.0)
                .gap(10.0)
                .center_y()
                .child(devices_icon(icon_color()))
                .child(
                    text("Нет активных сеансов")
                        .font(BODY_13)
                        .color(secondary_label()),
                )
        } else {
            loading_row(t)
        };
        out = out.child(list_card(vec![row_el]).key("sessions-empty-card"));
    } else {
        for session in &s.settings.sessions {
            out = out.child(session_card(session, t));
        }
        if s.settings.sessions.iter().any(|sess| !sess.is_current) {
            out = out.child(
                el()
                    .key("devices-terminate-others")
                    .role("button")
                    .label("Завершить все другие сеансы")
                    .h(40.0)
                    .radius(10.0)
                    .fill(Color::srgba_u8(0xFF, 0x69, 0x60, 0x14))
                    .hover(Color::srgba_u8(0xFF, 0x69, 0x60, 0x24))
                    .center()
                    .on_press(|s: &mut State| s.terminate_other_sessions())
                    .child(
                        text("Завершить все другие сеансы")
                            .font(TextStyle::new(14.0, 500.0))
                            .color(Color::srgb_u8(0xFF, 0x69, 0x60)),
                    ),
            );
        }
    }
    out = out
        .child(section_label("Автозавершение неактивных сеансов", t))
        .child(list_card(vec![cycle_row(
            "devices-inactive-ttl",
            "Завершать через",
            &days_label(s.settings.inactive_ttl_days as i64),
            |s: &mut State| s.cycle_inactive_ttl(),
            t,
        )]))
        .child(status_line(s, t));
    out
}
