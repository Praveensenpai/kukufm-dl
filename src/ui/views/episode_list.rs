use iced::widget::{column, container, image, progress_bar, row, scrollable, space, text};
use iced::{Alignment, Color, ContentFit, Element, Length};

use crate::domain::models::{EpisodeStage, ShowInfo};
use crate::infra::utils::human_readable_size;
use crate::ui::icons;
use crate::ui::state::{AppState, EpisodeRow, Message};
use crate::ui::theme;

pub fn stage(state: &AppState) -> Element<'_, Message> {
    let Some(ref show) = state.show else {
        return empty_stage(state);
    };
    let header = show_header(state, show);
    let cols = queue_header();
    let rows = state.episodes.iter().fold(column![], |col, item| {
        col.push(episode_row(item)).push(
            container(space())
                .height(1)
                .width(Length::Fill)
                .style(theme::divider_style),
        )
    });
    let scroll = scrollable(rows)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::scrollable_style);

    column![header, cols, scroll]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn show_header<'a>(state: &'a AppState, show: &'a ShowInfo) -> Element<'a, Message> {
    let cover = cover_tile(state.cover_handle.as_ref());
    let meta = column![
        text(&show.title)
            .font(theme::DISPLAY)
            .size(20)
            .color(theme::FG),
        text(format!(
            "{}  /  {}  /  {} episodes",
            show.author,
            show.language.to_uppercase(),
            state.episodes.len()
        ))
        .font(theme::MONO)
        .size(11)
        .color(theme::FG_MUTED),
        summary_stats(state),
    ]
    .spacing(6);

    container(row![cover, meta].spacing(16).align_y(Alignment::Center))
        .width(Length::Fill)
        .padding(16)
        .style(theme::panel_style)
        .into()
}

fn cover_tile(handle: Option<&image::Handle>) -> Element<'_, Message> {
    if let Some(h) = handle {
        return container(
            image(h.clone())
                .width(Length::Fixed(84.0))
                .height(Length::Fixed(84.0))
                .content_fit(ContentFit::Cover),
        )
        .style(theme::sunken_style)
        .into();
    }
    container(
        text("NO\nCOVER")
            .font(theme::MONO)
            .size(10)
            .color(theme::FG_MUTED)
            .align_x(Alignment::Center),
    )
    .width(Length::Fixed(84.0))
    .height(Length::Fixed(84.0))
    .align_x(Alignment::Center)
    .align_y(Alignment::Center)
    .style(theme::sunken_style)
    .into()
}

fn queue_header() -> Element<'static, Message> {
    container(
        row![
            col_label("EP", Length::Fixed(48.0)),
            col_label("TITLE", Length::FillPortion(4)),
            col_label("PROGRESS", Length::FillPortion(2)),
            col_label("STATE", Length::Fixed(92.0)),
            col_label("SIZE", Length::Fixed(80.0)),
        ]
        .spacing(12)
        .padding([8, 16]),
    )
    .width(Length::Fill)
    .style(theme::sunken_style)
    .into()
}

fn col_label(label: &'static str, width: Length) -> Element<'static, Message> {
    text(label)
        .font(theme::MONO_MEDIUM)
        .size(10)
        .color(theme::FG_MUTED)
        .width(width)
        .into()
}

fn summary_stats(state: &AppState) -> Element<'_, Message> {
    let mut parts = vec![format!("DONE {}", state.completed_count)];
    if state.total_bytes > 0 {
        parts.push(human_readable_size(state.total_bytes));
    }
    if let Some(secs) = state.last_elapsed {
        parts.push(format!("{secs:.1}s"));
    }
    text(parts.join("  |  "))
        .font(theme::MONO)
        .size(11)
        .color(theme::FG_SECONDARY)
        .into()
}

fn stage_color(stage: &EpisodeStage) -> Color {
    match stage {
        EpisodeStage::Done(_) => theme::SUCCESS,
        EpisodeStage::Failed(_) => theme::DESTRUCTIVE,
        EpisodeStage::Cancelled => theme::WARNING,
        EpisodeStage::Queued => theme::FG_MUTED,
        EpisodeStage::Playlist
        | EpisodeStage::Downloading
        | EpisodeStage::Merging
        | EpisodeStage::Tagging => theme::PRIMARY,
    }
}

fn episode_row(item: &EpisodeRow) -> Element<'_, Message> {
    let color = stage_color(&item.stage);
    let size_text = match item.stage {
        EpisodeStage::Done(b) => human_readable_size(b),
        _ => "-".to_string(),
    };
    let bar_color = match item.stage {
        EpisodeStage::Done(_) => theme::SUCCESS,
        EpisodeStage::Failed(_) => theme::DESTRUCTIVE,
        _ => theme::PRIMARY,
    };
    let bar =
        container(progress_bar(0.0..=1.0, item.progress).style(theme::progress_style(bar_color)))
            .height(Length::Fixed(8.0))
            .width(Length::FillPortion(2));

    let badge = container(
        text(item.stage.label())
            .font(theme::MONO_MEDIUM)
            .size(10)
            .color(color),
    )
    .padding([3, 6])
    .width(Length::Fixed(92.0))
    .align_x(Alignment::Center)
    .style(theme::status_badge_style(color));

    row![
        text(format!("{:03}", item.episode.index))
            .font(theme::MONO)
            .size(12)
            .color(theme::FG_MUTED)
            .width(Length::Fixed(48.0)),
        text(&item.episode.title)
            .font(theme::BODY)
            .size(13)
            .color(theme::FG)
            .width(Length::FillPortion(4)),
        bar,
        badge,
        text(size_text)
            .font(theme::MONO)
            .size(11)
            .color(theme::FG_MUTED)
            .width(Length::Fixed(80.0)),
    ]
    .spacing(12)
    .padding([10, 16])
    .align_y(Alignment::Center)
    .into()
}

fn empty_stage(state: &AppState) -> Element<'_, Message> {
    let (icon_data, headline, sub) = if state.fetching {
        (
            icons::CLOCK,
            "FETCHING SHOW...",
            "Contacting KukuFM API and reading episode list.",
        )
    } else {
        (
            icons::MUSIC,
            "NO SHOW LOADED",
            "Enter a KukuFM show URL in the left panel and click FETCH SHOW.",
        )
    };
    container(
        container(
            column![
                icons::icon(icon_data, 28.0, theme::FG_MUTED),
                text(headline)
                    .font(theme::DISPLAY)
                    .size(15)
                    .color(theme::FG),
                text(sub)
                    .font(theme::BODY)
                    .size(13)
                    .color(theme::FG_MUTED)
                    .align_x(Alignment::Center),
            ]
            .spacing(10)
            .align_x(Alignment::Center),
        )
        .padding(32)
        .style(theme::panel_style),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(24)
    .align_x(Alignment::Center)
    .align_y(Alignment::Center)
    .into()
}
