use crate::Message;
use crate::components::utils::TEXT_MAIN;
use iced::widget::{container, text};
use iced::{alignment, Element, Length};

pub fn build_header(hostname: &str) -> Element<'_, Message> {
    container(
        text(format!("BUGTRAP OS MŰSZERFAL // {}", hostname.to_uppercase()))
            .size(26).style(TEXT_MAIN)
    ).width(Length::Fill).align_x(alignment::Horizontal::Center).into()
}