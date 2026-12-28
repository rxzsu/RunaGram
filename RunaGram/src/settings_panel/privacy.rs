use super::*;

fn privacy_row(kind: PrivacyKind, current: Option<PrivacyMode>, t: Theme) -> El {
    const ALL_MODES: [PrivacyMode; 3] = [
        PrivacyMode::Everyone,
        PrivacyMode::Contacts,
        PrivacyMode::Nobody,
    ];
    const PAIR_MODES: [PrivacyMode; 2] = [PrivacyMode::Everyone, PrivacyMode::Contacts];
    let modes: &[PrivacyMode] = if kind.allow_only() {
        &PAIR_MODES
    } else {
        &ALL_MODES
    };
    let mut seg = row()
        .w_full()
        .h(32.0)
        .padding(3.0)
        .gap(3.0)
        .radius(11.0)
        .continuous_corners()
        .fill(input_bg())
        .border(1.0, Color::srgba_u8(0xFF, 0xFF, 0xFF, 0x08));
    for &mode in modes {
        let selected = current == Some(mode);
        seg = seg.child(
            el()
                .key(format!("privacy-{}-{}", kind.key(), mode.label()))
                .role("button")
                .label(format!("{}: {}", kind.label(), mode.label()))
                .checked(selected)
                .grow(1.0)
                .h(26.0)
                .radius(8.0)
                .continuous_corners()
                .fill(if selected {
                    tg_blue()
                } else {
                    Color::TRANSPARENT
                })
                .hover(hover_bg())
                .press_scale(0.97)
                .motion(motion::SNAPPY)
                .center()
                .child(
                    text(mode.label())
                        .font(TextStyle::new(11.5, 600.0))
                        .color(if selected {
                            Color::WHITE
                        } else {
                            t.text_secondary
                        }),
                )
                .on_press(move |s: &mut State| s.set_privacy(kind, mode)),
        );
    }
    col()
        .key(format!("privacy-row-{}", kind.key()))
        .w_full()
        .gap(7.0)
        .px(14.0)
        .py(11.0)
        .child(text(kind.label()).font(LABEL_14).color(t.text))
        .child(seg)
}

pub(super) fn privacy_detail(s: &State, t: Theme) -> El {
    let mut rows = Vec::new();
    for kind in PrivacyKind::ALL {
        let cur = s.settings.privacy.get(kind.key()).copied();
        rows.push(privacy_row(kind, cur, t));
    }
    col()
        .w_full()
        .gap(12.0)
        .child(section_label("Видимость и взаимодействие", t))
        .child(list_card(rows))
        .child(section_label("Чтение и новые чаты", t))
        .child(list_card(vec![
            switch_row(
                "privacy-read-date",
                "Время прочтения",
                s.settings.read_date,
                |s: &mut State| s.toggle_read_date(),
                t,
            ),
            switch_row(
                "privacy-new-chats",
                "Писать первыми могут все",
                s.settings.allow_new_chats,
                |s: &mut State| s.toggle_new_chats(),
                t,
            ),
        ]))
        .child(section_label("Аккаунт", t))
        .child(list_card(vec![cycle_row(
            "privacy-account-ttl",
            "Удаление при неактивности",
            &days_label(s.settings.account_ttl_days),
            |s: &mut State| s.cycle_account_ttl(),
            t,
        )]))
        .child(status_line(s, t))
}
