use iced::widget::{button, column, container, row, space, text, text_input};
use iced::{Alignment, Element, Length};

use crate::ui::icons;
use crate::ui::state::{AppState, Message, View};
use crate::ui::theme;
use crate::ui::views::episode_list;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let sidebar = control_panel(state);
    let stage = episode_list::stage(state);
    row![sidebar, stage].height(Length::Fill).into()
}

fn hud_label(label: &'static str) -> Element<'static, Message> {
    text(label)
        .font(theme::MONO_MEDIUM)
        .size(11)
        .color(theme::FG_MUTED)
        .into()
}

fn icon_label(icon_data: &'static [u8], label: &'static str) -> Element<'static, Message> {
    row![
        icons::icon(icon_data, 13.0, theme::FG_MUTED),
        text(label)
            .font(theme::MONO_MEDIUM)
            .size(11)
            .color(theme::FG_MUTED),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

fn divider() -> Element<'static, Message> {
    container(space())
        .height(1)
        .width(Length::Fill)
        .style(theme::divider_style)
        .into()
}

fn control_panel(state: &AppState) -> Element<'_, Message> {
    let content = column![
        url_section(state),
        divider(),
        range_row(state),
        worker_selector(state.workers),
        output_picker(state),
        divider(),
        primary_cta(state),
        space().height(Length::Fill),
        auth_summary(state),
    ]
    .spacing(14)
    .padding(16);

    container(content)
        .width(Length::Fixed(288.0))
        .height(Length::Fill)
        .style(theme::panel_style)
        .into()
}

fn url_section(state: &AppState) -> Element<'_, Message> {
    let url_input = text_input("https://kukufm.com/show/...", &state.show_url)
        .on_input(Message::UrlChanged)
        .on_submit(Message::FetchShow)
        .padding([8, 10])
        .size(13)
        .style(theme::input_style);

    let (icon_data, label) = if state.fetching {
        (icons::CLOCK, "FETCHING...")
    } else {
        (icons::SEARCH, "FETCH SHOW")
    };
    let fg = if state.fetching || state.downloading {
        theme::FG_DISABLED
    } else {
        theme::FG
    };
    let mut fetch_btn = button(
        row![
            icons::icon(icon_data, 13.0, fg),
            text(label).font(theme::MONO_MEDIUM).size(11),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([9, 12])
    .style(theme::secondary_button_style);
    if !state.fetching && !state.downloading {
        fetch_btn = fetch_btn.on_press(Message::FetchShow);
    }

    column![
        column![icon_label(icons::LINK, "SHOW URL"), url_input].spacing(6),
        fetch_btn
    ]
    .spacing(10)
    .into()
}

fn range_row(state: &AppState) -> Element<'_, Message> {
    row![
        column![
            hud_label("FROM EP"),
            text_input("1", &state.from_ep)
                .on_input(Message::FromEpChanged)
                .padding([7, 10])
                .size(13)
                .style(theme::input_style),
        ]
        .spacing(5)
        .width(Length::Fill),
        column![
            hud_label("TO EP (0=ALL)"),
            text_input("0", &state.to_ep)
                .on_input(Message::ToEpChanged)
                .padding([7, 10])
                .size(13)
                .style(theme::input_style),
        ]
        .spacing(5)
        .width(Length::Fill),
    ]
    .spacing(10)
    .into()
}

fn worker_selector(active: usize) -> Element<'static, Message> {
    let mut tabs = row![].spacing(6);
    for count in [1usize, 2, 3, 4, 6] {
        let font = if active == count {
            theme::MONO_BOLD
        } else {
            theme::MONO_MEDIUM
        };
        tabs = tabs.push(
            button(
                text(format!("{count}"))
                    .font(font)
                    .size(11)
                    .align_x(Alignment::Center)
                    .width(Length::Fill),
            )
            .width(Length::Fill)
            .padding([6, 0])
            .style(theme::filter_tab_style(active == count))
            .on_press(Message::WorkersChanged(count)),
        );
    }
    column![icon_label(icons::LAYERS, "PARALLEL WORKERS"), tabs]
        .spacing(6)
        .into()
}

fn output_picker(state: &AppState) -> Element<'_, Message> {
    let path_well = container(
        text(state.output_dir.display().to_string())
            .font(theme::MONO)
            .size(11)
            .color(theme::FG_SECONDARY),
    )
    .width(Length::Fill)
    .padding([8, 10])
    .style(theme::sunken_style);

    let buttons = row![
        side_button(icons::FOLDER, "BROWSE", Message::BrowseOutputDir),
        side_button(icons::FOLDER_OPEN, "OPEN", Message::OpenOutputDir),
    ]
    .spacing(8);

    column![
        icon_label(icons::FOLDER, "OUTPUT FOLDER"),
        path_well,
        buttons
    ]
    .spacing(6)
    .into()
}

fn side_button(
    icon_data: &'static [u8],
    label: &'static str,
    msg: Message,
) -> Element<'static, Message> {
    button(
        container(
            row![
                icons::icon(icon_data, 13.0, theme::FG),
                text(label).font(theme::MONO_MEDIUM).size(11),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .align_x(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([6, 8])
    .style(theme::secondary_button_style)
    .on_press(msg)
    .into()
}

fn primary_cta(state: &AppState) -> Element<'_, Message> {
    if state.downloading {
        return button(
            container(
                row![
                    icons::icon(icons::STOP, 13.0, theme::ACTIVE_BG),
                    text("STOP DOWNLOAD").font(theme::MONO_BOLD).size(11),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([11, 14])
        .style(theme::destructive_button_style)
        .on_press(Message::StopDownload)
        .into();
    }
    let enabled = state.has_episodes() && state.ffmpeg_ok;
    let icon_fg = if enabled {
        theme::ACTIVE_BG
    } else {
        theme::FG_DISABLED
    };
    let mut btn = button(
        container(
            row![
                icons::icon(icons::PLAY, 13.0, icon_fg),
                text("START DOWNLOAD").font(theme::MONO_BOLD).size(11),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .align_x(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([11, 14])
    .style(theme::primary_button_style);
    if enabled {
        btn = btn.on_press(Message::StartDownload);
    }
    btn.into()
}

fn auth_summary(state: &AppState) -> Element<'_, Message> {
    let count_text = match state.cookie_count {
        Some(n) => format!("{n} keys"),
        None => "untested".to_string(),
    };
    let card = column![
        row![
            icon_label(icons::KEY, "AUTH SOURCE"),
            space().width(Length::Fill),
            text(count_text)
                .font(theme::MONO)
                .size(10)
                .color(theme::FG_MUTED),
        ],
        text(state.cookie.summary())
            .font(theme::BODY)
            .size(12)
            .color(theme::FG_SECONDARY),
    ]
    .spacing(4);

    button(container(card).width(Length::Fill).padding(10))
        .width(Length::Fill)
        .padding(0)
        .style(theme::secondary_button_style)
        .on_press(Message::SwitchView(View::Cookies))
        .into()
}
