use super::*;

pub(super) fn proxy_detail(s: &State, t: Theme) -> El {
    let active_text = match (&s.proxy.loaded, &s.proxy.active) {
        (true, Some(name)) => format!("Активен: {name}"),
        (true, None) => "Прокси не подключён".into(),
        _ => "Проверка прокси…".into(),
    };
    let creds = if s.proxy.proxy_type == ProxyType::Mtproto {
        field(
            "proxy-secret",
            "Secret",
            "dd...",
            &s.proxy.secret,
            t,
            |s: &mut State| &mut s.proxy.secret,
        )
    } else {
        col()
            .w_full()
            .gap(10.0)
            .child(field(
                "proxy-user",
                "Логин",
                "Опционально",
                &s.proxy.user,
                t,
                |s: &mut State| &mut s.proxy.user,
            ))
            .child(field(
                "proxy-pass",
                "Пароль",
                "Опционально",
                &s.proxy.pass,
                t,
                |s: &mut State| &mut s.proxy.pass,
            ))
    };
    let status_el = if s.proxy.status.is_empty() {
        el().size(0.0, 0.0)
    } else {
        text(s.proxy.status.clone()).font(SMALL_12).color(if s.proxy.status_is_error {
            Color::srgb_u8(0xFF, 0x7E, 0x75)
        } else {
            tg_blue()
        })
    };
    col()
        .w_full()
        .gap(12.0)
        .child(
            card_box(vec![text(active_text).font(SMALL_12).color(t.text_secondary)])
                ,
        )
        .child(segmented_proxy(s.proxy.proxy_type, t))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    col().grow(1.0).shrink().min_w(0.0).child(field(
                        "proxy-server",
                        "Сервер",
                        "127.0.0.1",
                        &s.proxy.server,
                        t,
                        |s: &mut State| &mut s.proxy.server,
                    )),
                )
                .child(
                    col().w(82.0).child(field(
                        "proxy-port",
                        "Порт",
                        "1080",
                        &s.proxy.port,
                        t,
                        |s: &mut State| &mut s.proxy.port,
                    )),
                ),
        )
        .child(creds)
        .child(status_el)
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    secondary_btn("proxy-disable", "Отключить", |s: &mut State| {
                        s.disable_proxy()
                    }),
                )
                .child(primary_btn(
                    "proxy-save",
                    "Сохранить",
                    |s: &mut State| s.save_and_apply_proxy(),
                )),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(secondary_btn("proxy-ping", "Пинг", |s: &mut State| {
                    let srv = s.proxy.server.text.trim().to_string();
                    let port: i32 = s.proxy.port.text.trim().parse().unwrap_or(1080);
                    let pid = s.proxy.active_id.unwrap_or(0);
                    let ptype = match s.proxy.proxy_type {
                        ProxyType::Socks5 => serde_json::json!({
                            "@type": "proxyTypeSocks5",
                            "username": s.proxy.user.text.trim(),
                            "password": s.proxy.pass.text.trim()
                        }),
                        ProxyType::Http => serde_json::json!({
                            "@type": "proxyTypeHttp",
                            "username": s.proxy.user.text.trim(),
                            "password": s.proxy.pass.text.trim(),
                            "http_only": false
                        }),
                        ProxyType::Mtproto => serde_json::json!({
                            "@type": "proxyTypeMtproto",
                            "secret": s.proxy.secret.text.trim()
                        }),
                    };
                    if let Some(td) = &s.td
                        && !srv.is_empty()
                    {
                        td.ping_proxy(pid, &srv, port, ptype);
                        s.toast("Проверка пинга…".into());
                    }
                }))
                .child(secondary_btn("proxy-remove", "Удалить", |s: &mut State| {
                    if let Some(td) = &s.td
                        && let Some(pid) = s.proxy.active_id
                    {
                        td.remove_proxy(pid);
                        s.proxy.active = None;
                        s.proxy.active_id = None;
                        s.toast("Прокси удалён".into());
                    }
                })),
        )
        .child(section_label("Соединение", t))
        .child(list_card(vec![
            switch_row(
                "opt-prefer-ipv6",
                "Предпочитать IPv6",
                option_on(s, "prefer_ipv6"),
                |s: &mut State| s.toggle_option("prefer_ipv6"),
                t,
            ),
            switch_row(
                "opt-use-pfs",
                "PFS для облачных чатов",
                option_on(s, "use_pfs"),
                |s: &mut State| s.toggle_option("use_pfs"),
                t,
            ),
            switch_row(
                "opt-quick-ack",
                "Быстрое подтверждение",
                option_on(s, "use_quick_ack"),
                |s: &mut State| s.toggle_option("use_quick_ack"),
                t,
            ),
        ]))
}

fn segmented_proxy(active: ProxyType, t: Theme) -> El {
    let mut seg = row()
        .w_full()
        .h(36.0)
        .padding(3.0)
        .gap(3.0)
        .radius(11.0)
        .fill(input_bg())
        .border(1.0, hairline());
    for kind in [ProxyType::Socks5, ProxyType::Http, ProxyType::Mtproto] {
        let selected = active == kind;
        seg = seg.child(
            el()
                .key(format!("proxy-type-{}", kind.label()))
                .role("button")
                .label(kind.label())
                .grow(1.0)
                .h(28.0)
                .radius(8.0)
                .fill(if selected {
                    tg_blue().alpha(0.9)
                } else {
                    Color::TRANSPARENT
                })
                .hover(hover_bg())
                .motion(motion::SNAPPY)
                .center()
                .child(
                    text(kind.label())
                        .font(TextStyle::new(11.5, 600.0))
                        .color(if selected { Color::WHITE } else { t.text_secondary }),
                )
                .on_press(move |s: &mut State| s.proxy.proxy_type = kind),
        );
    }
    seg
}
