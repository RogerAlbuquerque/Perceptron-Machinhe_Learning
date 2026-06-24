use super::super::super::Dataset;
use super::super::super::Perceptron;
use super::super::graph::cartesian::GraficoCartesiano;
use super::enum_message::Message;
use iced::event::{self, Event};
use iced::keyboard::key::Named;
use iced::keyboard::{self, Event as KeyEvent, Key};
use iced::time;
use iced::time::every;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke, Text};
use iced::widget::container;
use iced::{Color, Element, Length, Point, Rectangle, Subscription, Theme, mouse};
use std::time::Duration;
pub struct App {
    pub perceptron: Perceptron,
    pub dataset: Dataset,
}

impl Default for App {
    fn default() -> Self {
        Self {
            perceptron: Perceptron::new_random(2),
            dataset: Dataset::and(),
            // w1: -0.5, // Inicializando valores que geram uma reta visível
            // w2: 1.0,
            // b: -20.0,
        }
    }
}

impl App {
    pub fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_millis(1000)).map(|_| Message::NextEpoch)
    }

    pub fn update(&mut self, message: Message) {
        // &self.perceptron.train(&self.dataset, 0.1, 10);

        match message {
            Message::NextEpoch => {
                self.perceptron.train_epoch(&self.dataset, 0.1);
            }

            Message::EventoDoSistema(event) => {
                // teclado
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let grafico = Canvas::new(GraficoCartesiano {
            perceptron: &self.perceptron,
            dataset: &self.dataset,
            // w1: self.w1,
            // w2: self.w2,
            // b: self.b,
        })
        .width(Length::Fill)
        .height(Length::Fill);

        container(grafico)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(20)
            .into()
    }
}
