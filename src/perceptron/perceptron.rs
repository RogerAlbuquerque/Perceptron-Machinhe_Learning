pub struct Perceptron {
    pub weights: Vec<f64>,
    pub bias: f64,
}

impl Perceptron {
    pub fn new(input_size: usize) -> Self {
        Self {
            weights: vec![0.0; 2],
            bias: 0.0,
        }
    }
}
