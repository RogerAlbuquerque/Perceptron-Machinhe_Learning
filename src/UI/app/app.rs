use super::super::super::Dataset;
use super::super::super::Perceptron;
use super::super::graph::cartesian::GraficoCartesiano;
use super::enum_message::Message;
use crate::network::network::Network;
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
    pub network: Network,
}

impl Default for App {
    fn default() -> Self {
        Self {
            perceptron: Perceptron::new(2),
            dataset: Dataset::and(),
            network: Network::new(),
            // w1: -0.5, // Inicializando valores que geram uma reta visível
            // w2: 1.0,
            // b: -20.0,
        }
    }
}

impl App {
    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch(vec![
            // Primeira inscrição: O timer a cada 200ms
            time::every(Duration::from_millis(200)).map(|_| Message::NextEpoch),
            // Segunda inscrição: Os eventos do sistema
            event::listen().map(Message::EventoDoSistema),
        ])
    }

    pub fn update(&mut self, message: Message) {
        //    Message::EventoDoSistema(Event::Keyboard(KeyEvent::KeyPressed { key, .. })) => {
        //         match key.as_ref() {
        //             Key::Character(text) if text == "r" => {
        //                 self.perceptron.reset();
        //             }

        //             _ => {}
        //         }
        //     }
        match message {
            Message::NextEpoch => {
                 self.perceptron.train_epoch(&self.dataset, 0.1);
            }

            Message::EventoDoSistema(Event::Keyboard(KeyEvent::KeyPressed { key, .. })) => {
                match key.as_ref() {
                    Key::Character(text) if text == "r" => {
                        self.perceptron.reset(2);
                    }
                    Key::Character(text) if text == "t" => {
                        for sample in &self.dataset.samples {
                            self.network.predict(&sample.inputs);
                            // println!("RODOU");
                        }
                        
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    //  match key.as_ref() {
    //                 Key::Character(text) if text == "r" => {
    //                     self.perceptron.reset(2);
    //                 }
    //                 _ => {}
    //             }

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
