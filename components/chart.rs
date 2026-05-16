use crate::Message;
use iced::widget::canvas::{self, Frame, Geometry, Stroke};
use iced::{mouse, Color, Point, Rectangle};
use std::collections::VecDeque;

pub struct LineChart<'a> {
    pub data: &'a VecDeque<f32>,
    pub color: Color,
    pub min: f32,
    pub max: f32,
}

impl<'a> canvas::Program<Message> for LineChart<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        if self.data.len() < 2 { return vec![frame.into_geometry()]; }

        let step_x = bounds.width / (self.data.len() - 1) as f32;
        let range = (self.max - self.min).max(1.0);

        let mut path_builder = canvas::path::Builder::new();
        let mut fill_builder = canvas::path::Builder::new();

        for (i, &val) in self.data.iter().enumerate() {
            let x = i as f32 * step_x;
            let normalized_y = ((val - self.min) / range).clamp(0.0, 1.0);
            let y = bounds.height - (normalized_y * bounds.height);
            let p = Point::new(x, y);

            if i == 0 { path_builder.move_to(p); fill_builder.move_to(p); } 
            else { path_builder.line_to(p); fill_builder.line_to(p); }
        }

        let line_path = path_builder.build();
        frame.stroke(&line_path, Stroke::default().with_color(self.color).with_width(3.0));

        fill_builder.line_to(Point::new(bounds.width, bounds.height));
        fill_builder.line_to(Point::new(0.0, bounds.height));
        fill_builder.close();
        let fill_path = fill_builder.build();
        frame.fill(&fill_path, Color::from_rgba(self.color.r, self.color.g, self.color.b, 0.15));

        vec![frame.into_geometry()]
    }
}