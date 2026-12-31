use crate::proxy::ProxyType;
use crate::state::{ACCENT_IDS, SettingsConfirm, SettingsTab, State, accent_rgb, tg_blue};
use crate::tdlib::{
    AutoDlField, AutoDlSize, ConnectionStatus, NetPreset, NotifScope, PrivacyKind, PrivacyMode,
    SessionInfo,
};
use rune::tok::{self, Theme, motion};
use rune::{
    Color, El, FileDialogOptions, LineCap, ScrollSpec, Shape, SurfaceFit, TextEdit, TextStyle,
    Transition, Tx, col, el, row, text, text_input,
};
use std::f32::consts::PI;

const PANE_W: f32 = 300.0;

const TITLE_20: TextStyle = TextStyle::new(20.0, 700.0);
const TITLE_15: TextStyle = TextStyle::new(15.0, 600.0);
const TITLE_17: TextStyle = TextStyle::new(17.0, 600.0);
const LABEL_14: TextStyle = TextStyle::new(14.0, 500.0);
const BODY_13: TextStyle = TextStyle::new(13.0, 400.0);
const SMALL_12: TextStyle = TextStyle::new(12.0, 400.0);
const BTN_13: TextStyle = TextStyle::new(13.0, 600.0);


mod widgets;
mod icons;
mod root;
mod account;
mod appearance;
mod chats;
mod notifications;
mod privacy;
mod devices;
mod data;
mod stars;
mod proxy;
mod about;

use self::widgets::*;
use self::root::root_list;
use self::account::account_detail;
use self::appearance::appearance_detail;
use self::chats::chats_detail;
use self::notifications::notifications_detail;
use self::privacy::privacy_detail;
use self::devices::devices_detail;
use self::data::data_detail;
use self::stars::stars_detail;
use self::proxy::proxy_detail;
use self::about::about_detail;


pub fn settings_pane(s: &State, t: Theme) -> El {
    col()
        .key("settings-pane")
        .w(PANE_W)
        .h_full()
        .min_h(0.0)
        .linear_gradient(PI, [(0.0, pane_top()), (1.0, pane_bg())])
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .child(settings_body(s, t, false))
}

/// Fallback modal wrapper for screens without the chat sidebar (auth).
pub fn settings_modal(s: &State) -> El {
    let t = tok::theme(true);
    el().key("settings-overlay")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::srgba_u8(0x00, 0x00, 0x00, 0x88))
        .transition(Transition::opacity())
        .motion(motion::SNAPPY)
        .center()
        .on_press(|s: &mut State| s.close_settings())
        .child(
            col()
                .w(340.0)
                .h(640.0)
                .radius(22.0)
                .continuous_corners()
                .fill(pane_bg())
                .border_gradient(1.0, card_top_border(), card_bottom_border())
                .shadow(16.0, 40.0, Color::srgba_u8(0x00, 0x00, 0x00, 0x60))
                .clip_rounded(22.0)
                .on_press(|_: &mut State| {})
                .child(settings_body(s, t, true)),
        )
}

fn settings_body(s: &State, t: Theme, show_close: bool) -> El {
    if s.settings.tab == SettingsTab::Root {
        root_list(s, t, show_close)
    } else {
        detail(s, t)
    }
}

fn detail(s: &State, t: Theme) -> El {
    let tab = s.settings.tab;
    col()
        .key("settings-detail-view")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .child(
            row()
                .key("settings-detail-header")
                .w_full()
                .h(56.0)
                .px(12.0)
                .center_y()
                .child(back_btn(t))
                .child(
                    el()
                        .grow(1.0)
                        .center()
                        .child(text(tab.label()).font(TITLE_15).color(t.text)),
                )
                .child(el().w(70.0)),
        )
        .child(
            el().key("settings-detail-divider")
                .w_full()
                .h(1.0)
                .fill(hairline()),
        )
        .child(
            col().key("settings-detail-scroll")
                .w_full()
                .grow(1.0)
                .shrink()
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(
                    col()
                        .key(format!("settings-detail-{}", tab.key()))
                        .w_full()
                        .px(12.0)
                        .pt(12.0)
                        .pb(18.0)
                        .gap(14.0)
                        .transition(Transition::opacity())
                        .motion(motion::SNAPPY)
                        .child(detail_content(s, tab, t)),
                ),
        )
}

fn detail_content(s: &State, tab: SettingsTab, t: Theme) -> El {
    match tab {
        SettingsTab::Account => account_detail(s, t),
        SettingsTab::Privacy => privacy_detail(s, t),
        SettingsTab::Devices => devices_detail(s, t),
        SettingsTab::Appearance => appearance_detail(s, t),
        SettingsTab::Chats => chats_detail(s, t),
        SettingsTab::Notifications => notifications_detail(s, t),
        SettingsTab::Data => data_detail(s, t),
        SettingsTab::Stars => stars_detail(s, t),
        SettingsTab::Proxy => proxy_detail(s, t),
        SettingsTab::About | SettingsTab::Root => about_detail(s, t),
    }
}
