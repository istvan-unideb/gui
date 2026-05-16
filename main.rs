#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod components;
mod state;

use iced::{executor, time, Application, Command, Element, Settings, Subscription, Theme};
use state::MockState;
use std::time::Duration;
use std::time::Instant;
use components::view::build_dashboard;

pub fn main() -> iced::Result {
    BugtrapGui::run(Settings {
        window: iced::window::Settings {
            size: iced::Size::new(1280.0, 800.0),
            min_size: Some(iced::Size::new(1024.0, 768.0)),
            ..iced::window::Settings::default()
        },
        ..Settings::default()
    })
}

struct BugtrapGui {
    state: MockState,
    start_time: Instant,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick(Instant),
}

impl Application for BugtrapGui {
    type Executor = executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_flags: ()) -> (Self, Command<Message>) {
        (
            BugtrapGui {
                state: MockState::default(),
                start_time: Instant::now(),
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        String::from("Bugtrap OS - Rendszerdiagnosztika (Iced GUI)")
    }

    fn theme(&self) -> Theme {
        Theme::Light // Modern, letisztult világos téma
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::Tick(_) => {
                self.state.tick(self.start_time.elapsed().as_secs_f64());
            }
        }
        Command::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_millis(100)).map(Message::Tick)
    }

    fn view(&self) -> Element<Message> {
        build_dashboard(&self.state)
    }
}