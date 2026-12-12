//! Reusable button styles for the UI.

use iced::widget::button;
use iced::{Background, Border, Color, Shadow, Theme, Vector};

/// Lighten or darken a color by a fixed amount, clamped to `[0, 1]`.
pub fn shade(c: Color, amount: f32) -> Color {
    Color::from_rgb(
        (c.r + amount).clamp(0.0, 1.0),
        (c.g + amount).clamp(0.0, 1.0),
        (c.b + amount).clamp(0.0, 1.0),
    )
}

/// Pill-shaped record button: red while recording, neutral dark when idle.
pub fn record_button_style(is_recording: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let base = if is_recording {
            Color::from_rgb(0.86, 0.16, 0.16) // red while actively recording
        } else {
            Color::from_rgb(0.18, 0.18, 0.20) // dark neutral when idle
        };

        let background = match status {
            button::Status::Hovered => shade(base, 0.08),
            button::Status::Pressed => shade(base, -0.08),
            button::Status::Disabled => shade(base, -0.15),
            button::Status::Active => base,
        };

        button::Style {
            background: Some(Background::Color(background)),
            text_color: Color::WHITE,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 24.0.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                offset: Vector::new(0.0, 2.0),
                blur_radius: 6.0,
            },
            ..button::Style::default()
        }
    }
}

/// Subtle dark rounded button used for secondary actions.
pub fn secondary_button_style() -> impl Fn(&Theme, button::Status) -> button::Style {
    |_theme: &Theme, status: button::Status| {
        let base = Color::from_rgb(0.16, 0.16, 0.18);
        let background = match status {
            button::Status::Hovered => shade(base, 0.06),
            button::Status::Pressed => shade(base, -0.06),
            button::Status::Disabled => shade(base, -0.12),
            button::Status::Active => base,
        };

        button::Style {
            background: Some(Background::Color(background)),
            text_color: Color::WHITE,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 10.0.into(),
            },
            ..button::Style::default()
        }
    }
}

/// Amber-tinted button used to draw attention to a warning CTA.
pub fn warning_button_style() -> impl Fn(&Theme, button::Status) -> button::Style {
    |_theme: &Theme, status: button::Status| {
        let base = Color::from_rgb(0.85, 0.55, 0.10);
        let background = match status {
            button::Status::Hovered => shade(base, 0.06),
            button::Status::Pressed => shade(base, -0.06),
            button::Status::Disabled => shade(base, -0.12),
            button::Status::Active => base,
        };

        button::Style {
            background: Some(Background::Color(background)),
            text_color: Color::WHITE,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 10.0.into(),
            },
            ..button::Style::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shade_lightens_and_darkens_channels() {
        let c = Color::from_rgb(0.5, 0.5, 0.5);
        let lighter = shade(c, 0.1);
        assert!((lighter.r - 0.6).abs() < 1e-6);
        assert!((lighter.g - 0.6).abs() < 1e-6);
        assert!((lighter.b - 0.6).abs() < 1e-6);

        let darker = shade(c, -0.1);
        assert!((darker.r - 0.4).abs() < 1e-6);
        assert!((darker.g - 0.4).abs() < 1e-6);
        assert!((darker.b - 0.4).abs() < 1e-6);
    }

    #[test]
    fn shade_clamps_to_unit_range() {
        let bright = shade(Color::from_rgb(0.9, 0.9, 0.9), 0.5);
        assert_eq!(bright.r, 1.0);
        assert_eq!(bright.g, 1.0);
        assert_eq!(bright.b, 1.0);

        let dark = shade(Color::from_rgb(0.1, 0.1, 0.1), -0.5);
        assert_eq!(dark.r, 0.0);
        assert_eq!(dark.g, 0.0);
        assert_eq!(dark.b, 0.0);
    }

    #[test]
    fn record_button_style_switches_color_by_recording_state() {
        let recording = record_button_style(true)(&Theme::Dark, button::Status::Active);
        let idle = record_button_style(false)(&Theme::Dark, button::Status::Active);

        let Some(Background::Color(c)) = recording.background else {
            panic!("expected a color background");
        };
        assert!(c.r > 0.8 && c.g < 0.3, "recording button should be red");

        let Some(Background::Color(c)) = idle.background else {
            panic!("expected a color background");
        };
        assert!(
            c.r < 0.3 && c.g < 0.3 && c.b < 0.3,
            "idle button should be dark neutral"
        );
    }

    #[test]
    fn record_button_hover_is_lighter_than_active() {
        let style = record_button_style(true);
        let active = style(&Theme::Dark, button::Status::Active);
        let hovered = style(&Theme::Dark, button::Status::Hovered);

        let Some(Background::Color(a)) = active.background else {
            panic!("expected a color background");
        };
        let Some(Background::Color(h)) = hovered.background else {
            panic!("expected a color background");
        };
        assert!(h.r > a.r && h.g > a.g && h.b > a.b);
    }
}
