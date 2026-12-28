//! Bundled Lucide SVG icons tinted to ArtCraft palette tokens.

use iced::widget::svg;
use iced::{Color, Element, Length};

use crate::ui::state::Message;

pub const HEADPHONES: &[u8] = include_bytes!("../../assets/icons/headphones.svg");
pub const DOWNLOAD: &[u8] = include_bytes!("../../assets/icons/download.svg");
pub const KEY: &[u8] = include_bytes!("../../assets/icons/key-round.svg");
pub const TERMINAL: &[u8] = include_bytes!("../../assets/icons/terminal.svg");
pub const FOLDER: &[u8] = include_bytes!("../../assets/icons/folder.svg");
pub const FOLDER_OPEN: &[u8] = include_bytes!("../../assets/icons/folder-open.svg");
pub const SEARCH: &[u8] = include_bytes!("../../assets/icons/search.svg");
pub const PLAY: &[u8] = include_bytes!("../../assets/icons/play.svg");
pub const STOP: &[u8] = include_bytes!("../../assets/icons/square.svg");
pub const CHECK: &[u8] = include_bytes!("../../assets/icons/check.svg");
pub const ALERT: &[u8] = include_bytes!("../../assets/icons/triangle-alert.svg");
pub const ERROR: &[u8] = include_bytes!("../../assets/icons/circle-x.svg");
pub const COPY: &[u8] = include_bytes!("../../assets/icons/copy.svg");
pub const TRASH: &[u8] = include_bytes!("../../assets/icons/trash-2.svg");
pub const LINK: &[u8] = include_bytes!("../../assets/icons/link.svg");
pub const FILE: &[u8] = include_bytes!("../../assets/icons/file.svg");
pub const GLOBE: &[u8] = include_bytes!("../../assets/icons/globe.svg");
pub const CODE: &[u8] = include_bytes!("../../assets/icons/code.svg");
pub const LAYERS: &[u8] = include_bytes!("../../assets/icons/layers.svg");
pub const CLOCK: &[u8] = include_bytes!("../../assets/icons/clock.svg");
pub const MUSIC: &[u8] = include_bytes!("../../assets/icons/music.svg");
pub const UPDATE: &[u8] = include_bytes!("../../assets/icons/refresh-cw.svg");
pub const SAVE: &[u8] = include_bytes!("../../assets/icons/save.svg");
pub const SHIELD_CHECK: &[u8] = include_bytes!("../../assets/icons/shield-check.svg");

pub fn icon(data: &'static [u8], size: f32, color: Color) -> Element<'static, Message> {
    svg(svg::Handle::from_memory(data))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_theme, _status| svg::Style { color: Some(color) })
        .into()
}
