use iced::event::{self, Event};

#[derive(Debug, Clone)]
pub enum Message {
    EventoDoSistema(Event),
    NextEpoch,
}
