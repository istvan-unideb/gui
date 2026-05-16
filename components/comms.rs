use crate::{components::chart::LineChart, state::MockState, Message};
use crate::components::{styles::dashboard_card, utils::*};
use iced::widget::canvas::{self, Canvas};
use iced::widget::{column, container, row, text, Space};
use iced::{alignment, mouse, Alignment, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

/// Egyedi, vászonra rajzolt térerő (RSSI) ikon
struct SignalIcon {
    active_bars: usize,
    color: Color,
}

impl canvas::Program<Message> for SignalIcon {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let bar_count = 5;
        let spacing = 2.0;
        let total_spacing = spacing * (bar_count as f32 - 1.0);
        let bar_w = (bounds.width - total_spacing) / bar_count as f32;

        for i in 0..bar_count {
            let height_ratio = (i as f32 + 1.0) / bar_count as f32;
            let bar_h = bounds.height * height_ratio;
            let x = i as f32 * (bar_w + spacing);
            let y = bounds.height - bar_h;

            let bar_color = if i < self.active_bars {
                self.color
            } else {
                Color::from_rgb(0.85, 0.85, 0.85) // Inaktív szürke szín
            };
            
            let rect = Rectangle::new(Point::new(x, y), Size::new(bar_w, bar_h));
            frame.fill(&canvas::Path::rectangle(rect.position(), rect.size()), bar_color);
        }

        vec![frame.into_geometry()]
    }
}

pub fn build_comms_card(state: &MockState) -> Element<'_, Message> {
    // Oszlopok száma és színének meghatározása a dBm (RSSI) érték alapján
    let (active_bars, rssi_color) = match state.rssi {
        -65.. => (5, SUCCESS_GREEN),
        -75..=-66 => (4, PRIMARY_BLUE),
        -85..=-76 => (3, Color::from_rgb(0.9, 0.7, 0.1)), // Sárga
        -95..=-86 => (2, Color::from_rgb(0.95, 0.5, 0.1)), // Narancs
        -105..=-96 => (1, ALERT_RED),
        _ => (0, TEXT_DIM),
    };

    let rssi_chart = Canvas::new(LineChart { data: &state.rssi_history, color: rssi_color, min: -100.0, max: -30.0 })
        .width(Length::Fill).height(Length::Fill);

    let signal_icon = Canvas::new(SignalIcon { active_bars, color: rssi_color })
        .width(Length::Fixed(30.0))
        .height(Length::Fixed(20.0));

    container(column![
        text("KAPCSOLAT & RSSI").size(14).style(TEXT_DIM), Space::with_height(10),
        row![
            column![
                lbl("Jelerősség"),
                row![
                    signal_icon,
                    Space::with_width(10),
                    val(format!("{} %", state.signal_strength), rssi_color)
                ].align_items(Alignment::Center)
            ],
            column![lbl("RSSI Érték"), val(format!("{} dBm", state.rssi), TEXT_MAIN)]
        ].spacing(30),
        Space::with_height(15), lbl("Jelerősség trend:"),
        container(rssi_chart).height(Length::Fill).width(Length::Fill)
    ].spacing(2)).style(dashboard_card).padding(25).width(Length::Fill).height(Length::FillPortion(2)).into()
}