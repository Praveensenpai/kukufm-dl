mod domain;
mod infra;
mod ui;

use iced::{Size, Theme};

fn main() -> iced::Result {
    iced::application(ui::app::boot, ui::app::update, ui::views::view)
        .title("kukufm-dl")
        .theme(|_: &ui::state::AppState| -> Theme { ui::theme::artcraft_theme() })
        .default_font(ui::theme::BODY)
        .font(include_bytes!("../assets/fonts/Archivo-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/Archivo-SemiBold.ttf"))
        .font(include_bytes!("../assets/fonts/Archivo-Display.ttf"))
        .font(include_bytes!("../assets/fonts/GeistMono-Regular.ttf"))
        .font(include_bytes!("../assets/fonts/GeistMono-Medium.ttf"))
        .font(include_bytes!("../assets/fonts/GeistMono-Bold.ttf"))
        .subscription(ui::app::subscription)
        .window_size(Size::new(1080.0, 680.0))
        .run()
}
