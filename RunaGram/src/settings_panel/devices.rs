use super::*;

fn loading_row(t: Theme) -> El {
    row()
        .key("loading-row")
        .w_full()
        .h(44.0)
        .px(14.0)
        .center_y()
        .child(text("Загрузка…").font(BODY_13).color(t.text_secondary))
}

fn badge(label: &str, t: Theme) -> El {
    let _ = t;
    row()
        .h(22.0)
        .px(9.0)
        .radius(9.0)
        .continuous_corners()
        .fill(tg_blue().alpha(0.16))
        .border(1.0, tg_blue().alpha(0.28))
        .center_y()
        .child(
            text(label.to_string())
                .font(TextStyle::new(10.5, 700.0))
                .color(tg_blue()),
        )
}

fn session_card(session: &SessionInfo, t: Theme) -> El {
    let title = if session.app_name.trim().is_empty() {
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
    let mut lines = Vec::new();
    let mut head = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            col()
                .grow(1.0)
                .child(text(title).font(LABEL_14).color(t.text)),
        );
    if session.is_current {
        head = head.child(badge("Это устройство", t));
    }
    lines.push(head);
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
    if !os.is_empty() {
        lines.push(text(os).font(SMALL_12).color(t.text_secondary));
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
    if !net.is_empty() {
        lines.push(text(net).font(SMALL_12).color(t.text_secondary));
    }
    if session.last_active_date > 0 {
        lines.push(
            text(format!(
                "Активность: {}",
                crate::format::format_date_time(session.last_active_date)
            ))
            .font(SMALL_12)
            .color(t.text_secondary),
        );
    }
    if !session.is_current {
        let id = session.id;
        lines.push(
            row().w_full().pt(4.0).child(secondary_btn(
                &format!("session-terminate-{id}"),
                "Завершить сеанс",
                move |s: &mut State| s.terminate_session(id),
            )),
        );
    }
    card_box(lines).key(format!("session-card-{}", session.id))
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
                .center_y()
                .child(
                    text("Нет активных сеансов")
                        .font(BODY_13)
                        .color(t.text_secondary),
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
                row()
                    .key("devices-terminate-others-row")
                    .w_full()
                    .child(secondary_btn(
                        "devices-terminate-others",
                        "Завершить все другие сеансы",
                        |s: &mut State| s.terminate_other_sessions(),
                    )),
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
