pub struct Sample {
    pub inputs: Vec<f64>,
    pub expected: f64,
}

impl Sample {
    pub fn new(inputs: Vec<f64>, expected: f64) -> Self {
        Self { inputs, expected }
    }

    pub fn x(&self) -> f64 {
        self.inputs[0]
    }

    pub fn y(&self) -> f64 {
        self.inputs[1]
    }
}
