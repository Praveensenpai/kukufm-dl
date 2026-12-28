use iced::widget::{button, column, container, row, scrollable, space, text};
use iced::{Alignment, Element, Length};

use crate::ui::icons;
use crate::ui::state::{AppState, Message};
use crate::ui::theme;

pub fn view(state: &AppState) -> Element<'_, Message> {
    let bar = toolbar(state.logs.len());
    let well = log_well(state);
    container(column![bar, well].spacing(12).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(20)
        .into()
}

fn toolbar(count: usize) -> Element<'static, Message> {
    row![
        icons::icon(icons::TERMINAL, 15.0, theme::FG),
        text("ACTIVITY LOG")
            .font(theme::HEADING)
            .size(14)
            .color(theme::FG),
        text(format!("{count} ENTRIES"))
            .font(theme::MONO)
            .size(11)
            .color(theme::FG_MUTED),
        space().width(Length::Fill),
        action_btn(icons::COPY, "COPY", Message::CopyLogs),
        action_btn(icons::TRASH, "CLEAR", Message::ClearLogs),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}

fn action_btn(
    icon_data: &'static [u8],
    label: &'static str,
    msg: Message,
) -> Element<'static, Message> {
    button(
        row![
            icons::icon(icon_data, 13.0, theme::FG),
            text(label).font(theme::MONO_MEDIUM).size(11),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([6, 12])
    .style(theme::secondary_button_style)
    .on_press(msg)
    .into()
}

fn log_well(state: &AppState) -> Element<'_, Message> {
    let lines = if state.logs.is_empty() {
        column![text("No activity recorded yet.")
            .font(theme::MONO)
            .size(12)
            .color(theme::FG_MUTED)]
    } else {
        state.logs.iter().fold(column![].spacing(6), |col, entry| {
            let color = if entry.starts_with("ERROR") || entry.starts_with("Error") {
                theme::DESTRUCTIVE
            } else if entry.starts_with("Warning") {
                theme::WARNING
            } else if entry.starts_with("Completed") || entry.starts_with("Finished") {
                theme::SUCCESS
            } else {
                theme::FG_SECONDARY
            };
            col.push(text(entry).font(theme::MONO).size(12).color(color))
        })
    };

    container(
        scrollable(lines.padding(14))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::scrollable_style),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(theme::sunken_style)
    .into()
}
