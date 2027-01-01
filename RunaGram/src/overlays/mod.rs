use crate::format;
use crate::state::{State, tg_blue};
use rune::tok::{self, Theme, motion, type_};
use rune::{
    BackdropBlur, Color, Drag, El, LineCap, Phase, Shape, SurfaceFit, TextStyle, Transition,
    VectorFit, col, el, lottie_fit, row, text,
};

mod context_menu;
mod lightbox;
mod gift;
mod accounts;
mod video;
mod comments;
mod channel;
mod connection;
mod wallet;
mod playlist;
mod rating;
mod gram;
mod contacts;
mod scheduled;
mod story;
mod gift_shop;
mod premium;
mod sticker_set;
mod chat_peek;
mod collectible;
mod photo_editor;
mod instant_view;
mod reactions_modal;
mod avatar_viewer;
mod forms;
mod channel_manage;

pub use self::context_menu::{message_context_menu, chat_context_menu, forward_modal};
pub use self::contacts::contacts_modal;
pub use self::scheduled::{scheduled_modal, status_toast_pill};
pub use self::story::story_viewer_modal;
pub use self::gift_shop::gift_shop_modal;
pub use self::premium::premium_showcase_modal;
pub use self::sticker_set::sticker_set_modal;
pub use self::chat_peek::chat_peek_modal;
pub use self::collectible::collectible_modal;
pub use self::photo_editor::{PhotoEditorState, bake_edited_png, photo_editor_modal};
pub use self::instant_view::instant_view_modal;
pub use self::reactions_modal::reactions_modal;
pub use self::avatar_viewer::avatar_viewer_modal;
pub use self::forms::{
    article_modal, attach_menu, checklist_modal, contact_send_modal, invite_edit_modal,
    location_modal, poll_modal, read_date_modal,
};
pub use self::lightbox::{photo_lightbox};
pub use self::gift::{gift_modal};
pub use self::accounts::{account_switcher};
pub use self::video::{video_player_modal};
pub use self::comments::{comments_modal};
pub use self::channel::{event_log_modal, channel_stats_modal};
pub use self::channel_manage::{channel_edit_modal, monetization_modal};
pub use self::connection::status_banners;
pub use self::wallet::{wallet_modal};
pub use self::playlist::{profile_playlist_modal, audio_mini_player, voice_mini_player};
pub use self::rating::{rating_modal};
pub use self::gram::{gram_card_modal};

