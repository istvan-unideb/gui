use iced::widget::container;
use iced::{Color, Theme, Vector};

/// Fő háttér stílusa (Világos, tiszta prémium SaaS megjelenés)
pub fn app_background(_theme: &Theme) -> container::Appearance {
    container::Appearance {
        background: Some(iced::Background::Color(Color::from_rgb(0.95, 0.96, 0.98))), // Letisztult, világos szürkéskék
        ..Default::default()
    }
}

/// Műszerfal kártyák (Fehér "Üveg" hatás) stílusa
pub fn dashboard_card(_theme: &Theme) -> container::Appearance {
    container::Appearance {
        background: Some(iced::Background::Color(Color::WHITE)), // Tiszta fehér kártyák
        text_color: Some(Color::from_rgb(0.15, 0.18, 0.22)),
        border: iced::Border {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.05), // Alig látható, finom keret
            width: 1.0,
            radius: 16.0.into(), // Modern, lágy lekerekítés
        },
        shadow: iced::Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.06), // Diszkrét prémium árnyék
            offset: Vector::new(0.0, 4.0),
            blur_radius: 16.0,
        },
    }
}