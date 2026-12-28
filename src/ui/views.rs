pub mod activity;
pub mod cookies;
pub mod download;
pub mod episode_list;

use iced::widget::{button, column, container, row, space, text};
use iced::{Alignment, Element, Length};

use crate::infra::self_update::current_version;
use crate::ui::icons;
use crate::ui::state::{AppState, Message, View};
use crate::ui::theme;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let header = header_bar(state);
    let body = match state.view {
        View::Download => download::view(state),
        View::Cookies => cookies::view(state),
        View::Activity => activity::view(state),
    };
    let footer = footer_bar(state);

    let mut root = column![header, body];
    if let Some(ref err) = state.error_banner {
        root = root.push(error_strip(err));
    }
    root = root.push(footer);

    container(root)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::canvas_style)
        .into()
}

fn header_bar(state: &AppState) -> Element<'_, Message> {
    let brand = brand_header();
    let tabs = row![
        nav_tab(icons::DOWNLOAD, "DOWNLOAD", View::Download, state.view),
        nav_tab(icons::KEY, "COOKIES", View::Cookies, state.view),
        nav_tab(icons::TERMINAL, "ACTIVITY", View::Activity, state.view),
    ]
    .spacing(6);
    let right = header_status(state);

    container(
        row![
            brand,
            space().width(Length::Fill),
            tabs,
            space().width(Length::Fill),
            right
        ]
        .padding([10, 16])
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .style(theme::panel_style)
    .into()
}

fn brand_header() -> Element<'static, Message> {
    row![
        icons::icon(icons::HEADPHONES, 18.0, theme::FG),
        text("KUKUFM-DL")
            .font(theme::DISPLAY)
            .size(16)
            .color(theme::FG),
        container(
            text(format!("v{}", current_version()))
                .font(theme::MONO)
                .size(11)
                .color(theme::FG_MUTED)
        )
        .padding([2, 6])
        .style(theme::card_style),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn header_status(state: &AppState) -> Element<'_, Message> {
    let (ff_color, ff_icon, ff_label) = if state.ffmpeg_ok {
        (theme::SUCCESS, icons::CHECK, "FFMPEG OK")
    } else {
        (theme::WARNING, icons::ALERT, "FFMPEG MISSING")
    };
    let ff_badge = container(
        row![
            icons::icon(ff_icon, 13.0, ff_color),
            text(ff_label)
                .font(theme::MONO_MEDIUM)
                .size(10)
                .color(ff_color),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    )
    .padding([4, 8])
    .style(theme::status_badge_style(ff_color));

    let mut right = row![ff_badge].spacing(8).align_y(Alignment::Center);
    if let Some(ref upd) = state.available_update {
        let label = if state.updating {
            "UPDATING...".to_string()
        } else {
            format!("UPDATE v{}", upd.version)
        };
        let content = row![
            icons::icon(icons::UPDATE, 13.0, theme::ACTIVE_BG),
            text(label).font(theme::MONO_BOLD).size(11),
        ]
        .spacing(5)
        .align_y(Alignment::Center);
        let mut btn = button(content)
            .padding([5, 10])
            .style(theme::primary_button_style);
        if !state.updating {
            btn = btn.on_press(Message::InstallUpdate);
        }
        right = right.push(btn);
    }
    right.into()
}

fn nav_tab(
    icon_data: &'static [u8],
    label: &'static str,
    target: View,
    current: View,
) -> Element<'static, Message> {
    let active = target == current;
    let (font, fg) = if active {
        (theme::MONO_BOLD, theme::ACTIVE_FG)
    } else {
        (theme::MONO_MEDIUM, theme::FG_SECONDARY)
    };
    let content = row![
        icons::icon(icon_data, 13.0, fg),
        text(label).font(font).size(11),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    button(content)
        .padding([6, 12])
        .style(theme::filter_tab_style(active))
        .on_press(Message::SwitchView(target))
        .into()
}

fn error_strip(msg: &str) -> Element<'_, Message> {
    container(
        row![
            icons::icon(icons::ERROR, 14.0, theme::DESTRUCTIVE),
            text("ERROR")
                .font(theme::MONO_BOLD)
                .size(11)
                .color(theme::DESTRUCTIVE),
            text(msg).font(theme::BODY).size(13).color(theme::FG),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([7, 16])
    .style(theme::status_badge_style(theme::DESTRUCTIVE))
    .into()
}

fn footer_bar(state: &AppState) -> Element<'_, Message> {
    let ep_info = format!("{} EPS", state.episodes.len());
    container(
        row![
            text(&state.status_line)
                .font(theme::MONO)
                .size(11)
                .color(theme::FG_MUTED),
            space().width(Length::Fill),
            text(ep_info)
                .font(theme::MONO_MEDIUM)
                .size(11)
                .color(theme::FG_SECONDARY),
        ]
        .padding([7, 16])
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .style(theme::panel_style)
    .into()
}
