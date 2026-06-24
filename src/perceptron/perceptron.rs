use super::debug::Debug;
use crate::dataset::Dataset;
use rand::Rng;
use std::thread;
use std::time::Duration;
pub struct Perceptron {
    pub weights: Vec<f64>,
    pub bias: f64,
}

impl Perceptron {
    pub fn new(input_size: usize) -> Self {
        Self {
            weights: vec![0.0; input_size],
            bias: 0.0,
        }
    }

    pub fn new_random(input_count: usize) -> Self {
        let mut rng = rand::rng();

        let weights = (0..input_count)
            .map(|_| rng.random_range(-10.0..=10.0))
            .collect();

        // let bias = rng.random_range(-1.0..=1.0);

        Self { weights, bias: 0.0 }
    }

    pub fn reset(&mut self, input_count: usize) {
        let mut rng = rand::rng();

        let weights = (0..input_count)
            .map(|_| rng.random_range(-10.0..=10.0))
            .collect();

        self.weights = weights;
        self.bias = 0.0;
    }

    pub fn compute(&self, inputs: &Vec<f64>) -> f64 {
        let mut z = 0.0;

        // z += (self.weights[0] * inputs[0]) + (self.weights[0] * inputs[0]) + bias;
        for i in 0..self.weights.len() {
            z += self.weights[i] * inputs[i];
        }

        z += self.bias;

        z
    }

    pub fn predict(&self, inputs: &Vec<f64>) -> f64 {
        let z = self.compute(inputs);

        if z > 0.0 { 1.0 } else { 0.0 }
    }

    pub fn calculate_error(&self, expected: f64, predicted: f64) -> f64 {
        expected - predicted
    }

    pub fn update_weights(&mut self, inputs: &Vec<f64>, error: f64, learning_rate: f64) {
        for i in 0..self.weights.len() {
            self.weights[i] += learning_rate * error * inputs[i];
        }
        self.bias += learning_rate * error;
    }

    // pub fn train(&mut self, dataset: &Dataset, learning_rate: f64, epochs: usize) {
    //     for _ in 0..epochs {
    //         for sample in &dataset.samples {
    //             let prediction = self.predict(&sample.inputs);
    //             let error = self.calculate_error(sample.expected, prediction);
    //             self.update_weights(&sample.inputs, error, learning_rate);
    //         }
    //     }
    // }

    pub fn train(&mut self, dataset: &Dataset, learning_rate: f64, epochs: usize) {
        for epoch in 0..epochs {
            Debug::print_epoch_header(epoch);

            let mut errors = 0;

            for sample in &dataset.samples {
                Debug::print_sample_header(&sample.inputs, sample.expected);

                Debug::print_before_prediction(&self.weights, self.bias);

                let z = self.compute(&sample.inputs);
                let prediction = self.predict(&sample.inputs);
                let error = self.calculate_error(sample.expected, prediction);
                if error != 0.0 {
                    errors += 1;
                }

                Debug::print_prediction(z, prediction, error);

                let old_weights = self.weights.clone();
                let old_bias = self.bias;

                self.update_weights(&sample.inputs, error, learning_rate);

                Debug::print_weight_update(&old_weights, &self.weights, old_bias, self.bias);
            }

            Debug::print_epoch_summary(errors);
            //   thread::sleep(Duration::from_secs(2));
        }
    }

    pub fn train_epoch(&mut self, dataset: &Dataset, learning_rate: f64) {
        for sample in &dataset.samples {
            let prediction = self.predict(&sample.inputs);
            let error = self.calculate_error(sample.expected, prediction);

            self.update_weights(&sample.inputs, error, learning_rate);
        }
    }

    pub fn calculate_y(&self, x: f64) -> Option<f64> {
        if self.weights[1] == 0.0 {
            return Some(0.1);
        }

        Some((-self.weights[0] * x - self.bias) / self.weights[1])
    }
}
