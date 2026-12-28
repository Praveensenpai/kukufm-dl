mod actions;

use iced::{Subscription, Task};
use std::time::Duration;

use crate::infra::audio::is_ffmpeg_available;
use crate::infra::self_update::check_update_if_due;
use crate::ui::state::{AppState, Message};

pub fn boot() -> (AppState, Task<Message>) {
    let state = AppState::new(is_ffmpeg_available());
    let update_task = Task::perform(
        async {
            tokio::task::spawn_blocking(check_update_if_due)
                .await
                .ok()
                .flatten()
        },
        Message::UpdateChecked,
    );
    (state, update_task)
}

pub fn subscription(state: &AppState) -> Subscription<Message> {
    if state.downloading {
        iced::time::every(Duration::from_millis(60)).map(|_| Message::Tick)
    } else {
        Subscription::none()
    }
}

pub fn update(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::SwitchView(v) => {
            state.view = v;
            Task::none()
        }
        Message::UrlChanged(v) => {
            state.show_url = v;
            Task::none()
        }
        Message::FromEpChanged(v) => {
            state.from_ep = v;
            Task::none()
        }
        Message::ToEpChanged(v) => {
            state.to_ep = v;
            Task::none()
        }
        Message::WorkersChanged(w) => {
            state.workers = w.clamp(1, 8);
            Task::none()
        }
        other => dispatch_action(state, other),
    }
}

fn dispatch_action(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::CookieModeChanged(mode) => {
            state.cookie.mode = mode;
            state.cookie_status = "Mode changed. Test to verify.".to_string();
            Task::none()
        }
        Message::CookieValueChanged(v) => {
            state.cookie.value = v;
            Task::none()
        }
        Message::BrowseCookieFile => actions::pick_cookie_file(),
        Message::CookieFilePicked(path) => {
            if let Some(p) = path {
                state.cookie.value = p.display().to_string();
                state.push_log(format!("Selected cookie file: {}", state.cookie.value));
            }
            Task::none()
        }
        Message::SaveCookiesFile => actions::save_inline_cookies(state),
        Message::TestCookies => actions::start_cookie_test(state),
        Message::CookiesTested(res) => actions::apply_cookie_test(state, res),
        other => dispatch_runtime(state, other),
    }
}

fn dispatch_runtime(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::BrowseOutputDir => actions::pick_output_dir(),
        Message::OutputDirPicked(path) => {
            if let Some(p) = path {
                state.output_dir = p;
                state.push_log(format!("Output folder: {}", state.output_dir.display()));
            }
            Task::none()
        }
        Message::OpenOutputDir => actions::open_output_dir(state),
        Message::OutputDirOpened(res) => {
            if let Err(err) = res {
                state.set_error(err);
            }
            Task::none()
        }
        Message::FetchShow => actions::start_fetch_show(state),
        Message::ShowFetched(res) => actions::apply_show_fetched(state, res),
        Message::StartDownload => actions::start_download(state),
        Message::StopDownload => actions::stop_download(state),
        Message::Tick => actions::drain_events(state),
        Message::ClearLogs => {
            state.logs.clear();
            Task::none()
        }
        Message::CopyLogs => actions::copy_logs(state),
        Message::UpdateChecked(rel) => {
            if let Some(ref info) = rel {
                state.push_log(format!("Update available: v{}", info.version));
            }
            state.available_update = rel;
            Task::none()
        }
        Message::InstallUpdate => actions::start_install_update(state),
        Message::UpdateInstalled(res) => actions::apply_update_installed(state, res),
        _ => Task::none(),
    }
}
