use iced::event::{self, Event};
use iced::{Color, Element, Length, Point, Rectangle, Subscription, Theme, mouse};
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke, Text};
use iced::widget::container;
use super::super::super::Perceptron;
use super::super::super::Dataset;
use super::super::super::Sample;
pub struct GraficoCartesiano<'a> {
    pub perceptron: &'a Perceptron,
    pub dataset: &'a Dataset,
}

impl<'a, Message> canvas::Program<Message> for GraficoCartesiano<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());

        let centro_x = bounds.width / 2.0;
        let centro_y = bounds.height / 2.0;

        // --- EIXOS ---
        let eixos = Path::new(|p| {
            p.move_to(Point::new(0.0, centro_y));
            p.line_to(Point::new(bounds.width, centro_y));
            p.move_to(Point::new(centro_x, 0.0));
            p.line_to(Point::new(centro_x, bounds.height));
        });
        frame.stroke(
            &eixos,
            Stroke::default()
                .with_color(Color::from_rgb8(180, 180, 180))
                .with_width(2.0),
        );

        // ######################################################################

        let pontos = Path::new(|p| {
            for sample in &self.dataset.samples {
                p.circle(
                    Point::new(
                        centro_x + (sample.x() as f32 * 250.0),
                        centro_y - (sample.y() as f32 * 250.0),
                    ),
                    5.0,
                );
            }
        });

        frame.fill(&pontos, Color::from_rgba8(0, 0, 255, 0.9));

        frame.stroke(
            &pontos,
            Stroke::default()
                .with_color(Color::from_rgb8(0, 0, 255))
                .with_width(2.0),
        );

        // ######################################################################
        // Texto informativo exibindo a fronteira de decisão do Perceptron
        frame.fill_text(Text {
            content: format!(
                "Fronteira do Perceptron: ({:.1})x + ({:.1})y + ({:.1}) = 0",
                self.perceptron.weights[0], self.perceptron.weights[1], self.perceptron.bias
            ),
            position: Point::new(10.0, 20.0),
            color: Color::BLACK,
            ..Default::default()
        });

        // --- RETA DE DECISÃO DO PERCEPTRON ---
        // Evita a divisão por zero caso o peso w2 seja nulo (reta perfeitamente vertical)
        // let converter_ponto = |x_mat: f32| -> Point {
        //     let y_mat = if self.perceptron.weights[1] != 0.0 {

        //     (-self.perceptron.weights[0] * x_mat - self.perceptron.bias) / self.perceptron.weights[1]

        //     } else {
        //         0.0
        //     };
        //     Point::new(centro_x + x_mat * 250.0, centro_y - y_mat * 250.0)
        // };

        // let ponto_inicio = converter_ponto(-200.0);
        // let ponto_fim = converter_ponto(200.0);

        let x1 = -0.1;
        let x2 = 0.1;
        if let (Some(y1), Some(y2)) = (
            self.perceptron.calculate_y(x1),
            self.perceptron.calculate_y(x2),
        ) {
            let ponto_inicio = Point::new(centro_x + -10.0 * 250.0, centro_y as f32 - y1 as f32 * 250.0);
            let ponto_fim = Point::new(centro_x + 10.0 * 250.0, centro_y as f32 - y2 as f32 * 250.0);
            let reta = Path::new(|p| {
                p.move_to(ponto_inicio);
                p.line_to(ponto_fim);
            });

            frame.stroke(
                &reta,
                Stroke::default()
                    .with_color(Color::from_rgb8(0, 100, 250))
                    .with_width(3.0),
            );
        };

        // Desenha a fronteira de decisão em Azul

        vec![frame.into_geometry()]
    }
}
