use iced::widget::text;
use iced::Color;

pub const PRIMARY_BLUE: Color = Color::from_rgb(0.2, 0.5, 0.9);
pub const SUCCESS_GREEN: Color = Color::from_rgb(0.1, 0.7, 0.5);
pub const ALERT_RED: Color = Color::from_rgb(0.9, 0.25, 0.35);
pub const TEXT_MAIN: Color = Color::from_rgb(0.2, 0.25, 0.3);
pub const TEXT_DIM: Color = Color::from_rgb(0.5, 0.55, 0.6);

pub fn lbl(t: &str) -> iced::widget::Text<'static> { text(t.to_string()).size(14).style(TEXT_DIM) }
pub fn val(t: String, c: Color) -> iced::widget::Text<'static> { text(t).size(24).style(c) }