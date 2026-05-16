use crate::{state::MockState, Message};
use crate::components::{styles::dashboard_card, utils::*};
use iced::widget::{column, container, progress_bar, text, Space};
use iced::{Element, Length};

pub fn build_hardware_card(state: &MockState) -> Element<'_, Message> {
    container(column![
        text("TELEMETRIA").size(14).style(TEXT_DIM), Space::with_height(10),
        lbl("CPU Hőmérséklet"), val(format!("{:.1} °C", state.cpu_temp), TEXT_MAIN), Space::with_height(5),
        lbl("RAM Használat"), progress_bar(0.0..=100.0, state.ram_usage as f32), val(format!("{:.1} %", state.ram_usage), TEXT_MAIN), Space::with_height(5),
        lbl("Tárhely"), progress_bar(0.0..=100.0, state.disk_usage as f32), val(format!("{:.1} %", state.disk_usage), TEXT_MAIN), Space::with_height(5),
        lbl("Dőlésszög (Tilt)"), val(format!("{:.2} °", state.tilt), PRIMARY_BLUE),
    ].spacing(2)).style(dashboard_card).padding(25).width(Length::Fill).height(Length::Fill).into()
}