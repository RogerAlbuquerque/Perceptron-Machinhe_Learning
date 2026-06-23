use iced::event::{self, Event};
use iced::{Color, Element, Length, Point, Rectangle, Subscription, Theme, mouse};
use super::enum_message::Message;
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke, Text};
use iced::widget::container;
use super::super::graph::cartesian::GraficoCartesiano;
use super::super::super::Perceptron;
use super::super::super::Dataset;
pub struct App {
    pub perceptron: Perceptron,
    pub dataset: Dataset,
}

impl Default for App {
    fn default() -> Self {
        Self {
            perceptron: Perceptron::new(2),
            dataset: Dataset::and(),
            // w1: -0.5, // Inicializando valores que geram uma reta visível
            // w2: 1.0,
            // b: -20.0,
        }
    }
}


impl App {
    pub fn subscription(&self) -> Subscription<Message> {
        event::listen().map(Message::EventoDoSistema)
    }

    pub fn update(&mut self, message: Message) {
        // if let Message::EventoDoSistema(Event::Keyboard(KeyEvent::KeyPressed { key, .. })) = message
        // {
        //     // match key.as_ref() {
        //     //     // Modifica os pesos e o bias pelas setas do teclado
        //     //     Key::Named(Named::ArrowRight) => self.perceptron.weights[0] += 0.1,
        //     //     Key::Named(Named::ArrowLeft) => self.perceptron.weights[0] -= 0.1,
        //     //     Key::Character(text) if text == "a" => self.perceptron.weights[1] += 0.1,
        //     //     Key::Character(text) if text == "d" => self.perceptron.weights[1] -= 0.1,
        //     //     Key::Named(Named::ArrowUp) => self.perceptron.bias += 0.1,
        //     //     Key::Named(Named::ArrowDown) => self.perceptron.bias -= 0.1,
        //     //     _ => {}
        //     // }
        // }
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