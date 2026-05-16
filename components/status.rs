use crate::{state::MockState, Message};
use crate::components::{styles::dashboard_card, utils::*};
use iced::widget::{column, container, text, Space};
use iced::{Element, Length};

pub fn build_status_card(state: &MockState) -> Element<'_, Message> {
    container(column![
        text("FŐ ÁLLAPOT").size(14).style(TEXT_DIM), Space::with_height(10),        
        lbl("Tápellátás típusa"), val(state.power_source.to_uppercase(), SUCCESS_GREEN), Space::with_height(5),
        lbl("Szerviz mód"), val(if state.service_mode {"AKTÍV"} else {"INAKTÍV"}.to_string(), TEXT_MAIN), Space::with_height(5),
        lbl("Riasztási szint"), val(if state.alarm_active {"KRITIKUS"} else {"BIZTONSÁGOS"}.to_string(), if state.alarm_active { ALERT_RED } else { SUCCESS_GREEN }), Space::with_height(5),
        lbl("Utolsó képforgatás"), text(state.last_rotation_time.clone()).style(TEXT_MAIN),
    ].spacing(2)).style(dashboard_card).padding(25).width(Length::Fill).height(Length::Fill).into()
}