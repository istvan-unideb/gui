use crate::{components::chart::LineChart, state::MockState, Message};
use crate::components::{styles::dashboard_card, utils::*};
use iced::widget::canvas::{self, Canvas};
use iced::widget::{column, container, row, text, Space};
use iced::{alignment, mouse, Alignment, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

/// Egyedi, vászonra rajzolt akkumulátor ikon
struct BatteryIcon {
    pct: f32,
}

impl canvas::Program<Message> for BatteryIcon {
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
        
        // Szín meghatározása a töltöttség alapján
        let color = if self.pct > 75.0 {
            SUCCESS_GREEN
        } else if self.pct >= 20.0 {
            Color::from_rgb(0.9, 0.7, 0.1) // Sárga
        } else {
            ALERT_RED
        };

        let w = bounds.width * 0.85;
        let h = bounds.height * 0.6;
        let x = 0.0;
        let y = (bounds.height - h) / 2.0;

        // Akkumulátor testének körvonala
        let body = Rectangle::new(Point::new(x, y), Size::new(w, h));
        frame.stroke(
            &canvas::Path::rectangle(body.position(), body.size()),
            canvas::Stroke::default().with_color(TEXT_DIM).with_width(2.0),
        );

        // Akkumulátor érintkezője (kupak) jobb oldalon
        let cap_w = bounds.width * 0.08;
        let cap_h = h * 0.4;
        let cap_x = w + 2.0;
        let cap_y = y + (h - cap_h) / 2.0;
        let cap = Rectangle::new(Point::new(cap_x, cap_y), Size::new(cap_w, cap_h));
        frame.fill(&canvas::Path::rectangle(cap.position(), cap.size()), TEXT_DIM);

        // Akkumulátor belső "folyadékszintje" (töltöttség)
        let pad = 3.0;
        let fill_w = (w - pad * 2.0) * (self.pct / 100.0).clamp(0.0, 1.0);
        let fill_h = h - pad * 2.0;
        if fill_w > 0.0 {
            let fill = Rectangle::new(Point::new(x + pad, y + pad), Size::new(fill_w, fill_h));
            frame.fill(&canvas::Path::rectangle(fill.position(), fill.size()), color);
        }

        vec![frame.into_geometry()]
    }
}

pub fn build_power_card(state: &MockState) -> Element<'_, Message> {
    // Szín meghatározása a szöveghez és a grafikonhoz
    let batt_color = if state.battery_pct > 75 {
        SUCCESS_GREEN
    } else if state.battery_pct >= 20 {
        Color::from_rgb(0.9, 0.7, 0.1) // Sárga
    } else {
        ALERT_RED
    };

    let batt_chart = Canvas::new(LineChart { data: &state.battery_history, color: batt_color, min: 0.0, max: 100.0 })
        .width(Length::Fill).height(Length::Fill);

    let battery_icon = Canvas::new(BatteryIcon { pct: state.battery_pct as f32 })
        .width(Length::Fixed(40.0))
        .height(Length::Fixed(20.0));

    container(column![
        text("ENERGIA & AKKU").size(14).style(TEXT_DIM), Space::with_height(10),
        row![
            column![
                lbl("Akkumulátor"),
                row![
                    battery_icon,
                    Space::with_width(10),
                    val(format!("{} %", state.battery_pct), batt_color)
                ].align_items(Alignment::Center)
            ],
            column![lbl("Feszültség"), val(format!("{:.2} V", state.voltage), TEXT_MAIN)]
        ].spacing(30),
        Space::with_height(15), lbl("Akku trend:"),
        container(batt_chart).height(Length::Fill).width(Length::Fill)
    ].spacing(2)).style(dashboard_card).padding(25).width(Length::Fill).height(Length::Fill).into()
}