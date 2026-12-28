use iced::border::Radius;
use iced::font::{Family, Stretch, Style, Weight};
use iced::theme::Palette;
use iced::widget::{button, container, progress_bar, scrollable, text_input};
use iced::{Background, Border, Color, Font, Shadow, Theme};

// ArtCraft brutalist dark palette from DESIGN.md (storytold/artcraft base.css & tailwind.css)
pub const BG: Color = Color::from_rgb8(0x12, 0x13, 0x16);
pub const PANEL: Color = Color::from_rgb8(0x10, 0x10, 0x14);
pub const SUNKEN: Color = Color::from_rgb8(0x06, 0x06, 0x07);
pub const CONTROLS: Color = Color::from_rgb8(0x1E, 0x1F, 0x22);
pub const CONTROLS_HOVER: Color = Color::from_rgb8(0x28, 0x29, 0x2D);

pub const BORDER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.15);
pub const BORDER_HOVER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.25);
pub const TAB_IDLE_BG: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.05);
pub const TAB_HOVER_BG: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.07);
pub const DISABLED_BG: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.03);

pub const FG: Color = Color::from_rgb8(0xF2, 0xF1, 0xEE);
pub const FG_SECONDARY: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.70);
pub const FG_MUTED: Color = Color::from_rgb8(0xA3, 0xA3, 0xA3);
pub const FG_DISABLED: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.30);

pub const PRIMARY: Color = Color::from_rgb8(0x2D, 0x81, 0xFF);
pub const PRIMARY_HOVER: Color = Color::from_rgb8(0x40, 0x8E, 0xFF);
pub const RING: Color = Color::from_rgb8(0x74, 0xAA, 0xFF);

pub const ACTIVE_BG: Color = Color::WHITE;
pub const ACTIVE_FG: Color = Color::BLACK;

pub const DESTRUCTIVE: Color = Color::from_rgb8(0xD9, 0x26, 0x26);
pub const DESTRUCTIVE_HOVER: Color = Color::from_rgb8(0xE0, 0x3E, 0x3E);
pub const SUCCESS: Color = Color::from_rgb8(0x3F, 0xB9, 0x50);
pub const WARNING: Color = Color::from_rgb8(0xD2, 0x99, 0x22);

pub const SCROLL_TRACK: Color = Color::from_rgb8(0x0B, 0x0B, 0x0C);
pub const SCROLL_THUMB: Color = Color::from_rgb8(0x2C, 0x2C, 0x2F);

pub const CONTROL_RADIUS: f32 = 3.0;
pub const SURFACE_RADIUS: f32 = 0.0;
pub const BODY: Font = Font {
    family: Family::Name("Archivo"),
    weight: Weight::Normal,
    stretch: Stretch::Normal,
    style: Style::Normal,
};
pub const HEADING: Font = Font {
    family: Family::Name("Archivo"),
    weight: Weight::Semibold,
    stretch: Stretch::Normal,
    style: Style::Normal,
};
pub const DISPLAY: Font = Font {
    family: Family::Name("Archivo Display"),
    weight: Weight::Normal,
    stretch: Stretch::Normal,
    style: Style::Normal,
};
pub const MONO: Font = Font {
    family: Family::Name("Geist Mono"),
    weight: Weight::Normal,
    stretch: Stretch::Normal,
    style: Style::Normal,
};
pub const MONO_MEDIUM: Font = Font {
    family: Family::Name("Geist Mono Medium"),
    weight: Weight::Normal,
    stretch: Stretch::Normal,
    style: Style::Normal,
};
pub const MONO_BOLD: Font = Font {
    family: Family::Name("Geist Mono"),
    weight: Weight::Bold,
    stretch: Stretch::Normal,
    style: Style::Normal,
};

pub fn artcraft_theme() -> Theme {
    Theme::custom(
        "ArtCraft Dark".to_string(),
        Palette {
            background: BG,
            text: FG,
            primary: PRIMARY,
            success: SUCCESS,
            warning: WARNING,
            danger: DESTRUCTIVE,
        },
    )
}

fn hairline(color: Color, radius: f32) -> Border {
    Border {
        color,
        width: 1.0,
        radius: Radius::from(radius),
    }
}

pub fn canvas_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG)),
        text_color: Some(FG),
        border: Border::default(),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn panel_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(PANEL)),
        text_color: Some(FG),
        border: hairline(BORDER, SURFACE_RADIUS),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn sunken_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(SUNKEN)),
        text_color: Some(FG),
        border: hairline(BORDER, SURFACE_RADIUS),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn card_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(CONTROLS)),
        text_color: Some(FG),
        border: hairline(BORDER, CONTROL_RADIUS),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn divider_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BORDER)),
        ..container::Style::default()
    }
}

pub fn status_badge_style(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(Color { a: 0.12, ..color })),
        text_color: Some(color),
        border: hairline(Color { a: 0.45, ..color }, CONTROL_RADIUS),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn filter_tab_style(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        if active {
            return button::Style {
                background: Some(Background::Color(ACTIVE_BG)),
                text_color: ACTIVE_FG,
                border: hairline(ACTIVE_BG, CONTROL_RADIUS),
                shadow: Shadow::default(),
                snap: true,
            };
        }
        match status {
            button::Status::Hovered | button::Status::Pressed => button::Style {
                background: Some(Background::Color(TAB_HOVER_BG)),
                text_color: ACTIVE_BG,
                border: hairline(BORDER_HOVER, CONTROL_RADIUS),
                shadow: Shadow::default(),
                snap: true,
            },
            button::Status::Disabled => button::Style {
                background: Some(Background::Color(DISABLED_BG)),
                text_color: FG_DISABLED,
                border: hairline(Color::TRANSPARENT, CONTROL_RADIUS),
                shadow: Shadow::default(),
                snap: true,
            },
            button::Status::Active => button::Style {
                background: Some(Background::Color(TAB_IDLE_BG)),
                text_color: FG_SECONDARY,
                border: hairline(BORDER, CONTROL_RADIUS),
                shadow: Shadow::default(),
                snap: true,
            },
        }
    }
}

pub fn primary_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Hovered | button::Status::Pressed => button::Style {
            background: Some(Background::Color(PRIMARY_HOVER)),
            text_color: Color::WHITE,
            border: hairline(RING, CONTROL_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        },
        button::Status::Disabled => button::Style {
            background: Some(Background::Color(DISABLED_BG)),
            text_color: FG_DISABLED,
            border: hairline(BORDER, CONTROL_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        },
        button::Status::Active => button::Style {
            background: Some(Background::Color(PRIMARY)),
            text_color: Color::WHITE,
            border: hairline(PRIMARY, CONTROL_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        },
    }
}

pub fn secondary_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Hovered | button::Status::Pressed => button::Style {
            background: Some(Background::Color(CONTROLS_HOVER)),
            text_color: Color::WHITE,
            border: hairline(BORDER_HOVER, CONTROL_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        },
        button::Status::Disabled => button::Style {
            background: Some(Background::Color(DISABLED_BG)),
            text_color: FG_DISABLED,
            border: hairline(Color::TRANSPARENT, CONTROL_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        },
        button::Status::Active => button::Style {
            background: Some(Background::Color(CONTROLS)),
            text_color: FG,
            border: hairline(BORDER, CONTROL_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        },
    }
}

pub fn destructive_button_style(_theme: &Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Hovered | button::Status::Pressed => button::Style {
            background: Some(Background::Color(DESTRUCTIVE_HOVER)),
            text_color: Color::WHITE,
            border: hairline(DESTRUCTIVE_HOVER, CONTROL_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        },
        button::Status::Disabled => button::Style {
            background: Some(Background::Color(DISABLED_BG)),
            text_color: FG_DISABLED,
            border: hairline(BORDER, CONTROL_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        },
        button::Status::Active => button::Style {
            background: Some(Background::Color(DESTRUCTIVE)),
            text_color: Color::WHITE,
            border: hairline(DESTRUCTIVE, CONTROL_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        },
    }
}

pub fn input_style(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused { .. } => RING,
        text_input::Status::Hovered => BORDER_HOVER,
        text_input::Status::Active | text_input::Status::Disabled => BORDER,
    };
    let text_color = match status {
        text_input::Status::Disabled => FG_DISABLED,
        _ => FG,
    };
    text_input::Style {
        background: Background::Color(SUNKEN),
        border: hairline(border_color, CONTROL_RADIUS),
        icon: FG_MUTED,
        placeholder: FG_MUTED,
        value: text_color,
        selection: PRIMARY,
    }
}

pub fn progress_style(color: Color) -> impl Fn(&Theme) -> progress_bar::Style {
    move |_theme: &Theme| progress_bar::Style {
        background: Background::Color(SUNKEN),
        bar: Background::Color(color),
        border: hairline(BORDER, SURFACE_RADIUS),
    }
}

pub fn scrollable_style(_theme: &Theme, _status: scrollable::Status) -> scrollable::Style {
    let rail = scrollable::Rail {
        background: Some(Background::Color(SCROLL_TRACK)),
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: Background::Color(SCROLL_THUMB),
            border: Border::default(),
        },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: Background::Color(PANEL),
            border: hairline(BORDER, SURFACE_RADIUS),
            shadow: Shadow::default(),
            icon: FG,
        },
    }
}
