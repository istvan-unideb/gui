use crate::{state::MockState, Message};
use crate::components::styles::app_background;
use crate::components::header::build_header;
use crate::components::status::build_status_card;
use crate::components::power::build_power_card;
use crate::components::hardware::build_hardware_card;
use crate::components::comms::build_comms_card;
use crate::components::events::build_events_card;
use iced::widget::{column, container, row, Space};
use iced::{Element, Length};

pub fn build_dashboard(state: &MockState) -> Element<'_, Message> {
    let top_row = row![
        build_status_card(state),
        build_power_card(state),
        build_hardware_card(state)
    ].spacing(15).height(Length::FillPortion(3));

    let bot_row = row![
        build_comms_card(state),
        build_events_card(state)
    ].spacing(15).height(Length::FillPortion(2));

    let content = column![
        build_header(&state.hostname),
        Space::with_height(15),
        top_row,
        bot_row,
    ].spacing(20).padding(30);

    container(content).width(Length::Fill).height(Length::Fill).style(app_background).into()
}