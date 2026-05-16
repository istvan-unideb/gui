use crate::{state::MockState, Message};
use crate::components::{styles::dashboard_card, utils::*};
use iced::widget::{column, container, scrollable, text, Space};
use iced::{Element, Length};

pub fn build_events_card(state: &MockState) -> Element<'_, Message> {
    let events_list = state.recent_events.iter().fold(
        column![].spacing(8),
        |col, event| col.push(text(event).size(14).style(TEXT_MAIN))
    );
    
    container(column![
        text("RENDSZER ESEMÉNYEK").size(14).style(TEXT_DIM), Space::with_height(10),
        scrollable(events_list).height(Length::Fill)
    ].spacing(2)).style(dashboard_card).padding(25).width(Length::Fill).height(Length::FillPortion(2)).into()
}