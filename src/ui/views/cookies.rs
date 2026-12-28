use iced::widget::{button, column, container, row, space, text, text_input};
use iced::{Alignment, Element, Length};

use crate::domain::models::CookieMode;
use crate::ui::icons;
use crate::ui::state::{AppState, Message};
use crate::ui::theme;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let card = config_card(state);
    let guide = cookie_guide();
    container(column![card, guide].spacing(16).max_width(760.0))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(24)
        .align_x(Alignment::Center)
        .into()
}

fn config_card(state: &AppState) -> Element<'_, Message> {
    let mode_tabs = row![
        mode_tab(
            icons::FILE,
            "LOCAL FILE",
            CookieMode::LocalFile,
            state.cookie.mode
        ),
        mode_tab(
            icons::GLOBE,
            "REMOTE URL",
            CookieMode::RemoteUrl,
            state.cookie.mode
        ),
        mode_tab(
            icons::CODE,
            "INLINE STRING",
            CookieMode::InlineString,
            state.cookie.mode
        ),
    ]
    .spacing(8);

    let placeholder = match state.cookie.mode {
        CookieMode::LocalFile => "cookies.txt",
        CookieMode::RemoteUrl => "https://example.com/cookies.txt",
        CookieMode::InlineString => "session=...; token=...",
    };

    let input = text_input(placeholder, &state.cookie.value)
        .on_input(Message::CookieValueChanged)
        .padding([10, 12])
        .size(13)
        .style(theme::input_style);

    container(
        column![
            text("COOKIE CONFIGURATION")
                .font(theme::HEADING)
                .size(14)
                .color(theme::FG),
            text("KukuFM requires active subscription cookies to fetch and download premium episodes.")
                .font(theme::BODY)
                .size(13)
                .color(theme::FG_MUTED),
            mode_tabs,
            input,
            action_buttons(state),
            status_well(state),
        ]
        .spacing(14),
    )
    .width(Length::Fill)
    .padding(24)
    .style(theme::panel_style)
    .into()
}

fn action_buttons(state: &AppState) -> Element<'_, Message> {
    let mut actions = row![button(
        row![
            icons::icon(icons::SHIELD_CHECK, 13.0, theme::ACTIVE_BG),
            text("TEST COOKIES").font(theme::MONO_BOLD).size(11),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([8, 14])
    .style(theme::primary_button_style)
    .on_press(Message::TestCookies),]
    .spacing(8);

    if state.cookie.mode == CookieMode::LocalFile {
        actions = actions.push(
            button(
                row![
                    icons::icon(icons::FOLDER, 13.0, theme::FG),
                    text("BROWSE FILE").font(theme::MONO_MEDIUM).size(11),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([8, 14])
            .style(theme::secondary_button_style)
            .on_press(Message::BrowseCookieFile),
        );
    }
    if state.cookie.mode == CookieMode::InlineString {
        actions = actions.push(
            button(
                row![
                    icons::icon(icons::SAVE, 13.0, theme::FG),
                    text("SAVE TO cookies.txt")
                        .font(theme::MONO_MEDIUM)
                        .size(11),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([8, 14])
            .style(theme::secondary_button_style)
            .on_press(Message::SaveCookiesFile),
        );
    }
    actions.into()
}

fn status_well(state: &AppState) -> Element<'_, Message> {
    let status_color = match state.cookie_count {
        Some(n) if n > 0 => theme::SUCCESS,
        Some(_) => theme::WARNING,
        None => theme::FG_MUTED,
    };
    container(
        row![
            text("STATUS")
                .font(theme::MONO_MEDIUM)
                .size(11)
                .color(theme::FG_MUTED),
            space().width(Length::Fixed(10.0)),
            text(&state.cookie_status)
                .font(theme::MONO)
                .size(11)
                .color(status_color),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([10, 12])
    .style(theme::sunken_style)
    .into()
}

fn cookie_guide() -> Element<'static, Message> {
    container(
        column![
            text("HOW TO COPY BROWSER COOKIES")
                .font(theme::MONO_MEDIUM)
                .size(11)
                .color(theme::FG_MUTED),
            text("1. Sign in at kukufm.com in your browser.")
                .font(theme::BODY)
                .size(13)
                .color(theme::FG_SECONDARY),
            text("2. Open Developer Tools (F12 or Ctrl+Shift+I) and go to Console.")
                .font(theme::BODY)
                .size(13)
                .color(theme::FG_SECONDARY),
            text("3. Run copy(document.cookie) and paste the value above or into cookies.txt.")
                .font(theme::BODY)
                .size(13)
                .color(theme::FG_SECONDARY),
        ]
        .spacing(8),
    )
    .width(Length::Fill)
    .padding(20)
    .style(theme::panel_style)
    .into()
}

fn mode_tab(
    icon_data: &'static [u8],
    label: &'static str,
    target: CookieMode,
    current: CookieMode,
) -> Element<'static, Message> {
    let active = target == current;
    let (font, fg) = if active {
        (theme::MONO_BOLD, theme::ACTIVE_FG)
    } else {
        (theme::MONO_MEDIUM, theme::FG_SECONDARY)
    };
    button(
        row![
            icons::icon(icon_data, 13.0, fg),
            text(label).font(font).size(11),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([7, 12])
    .style(theme::filter_tab_style(active))
    .on_press(Message::CookieModeChanged(target))
    .into()
}
