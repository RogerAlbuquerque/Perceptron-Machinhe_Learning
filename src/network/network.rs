use super::super::Perceptron;
pub struct Network {
    pub hidden_1: Perceptron,
    pub hidden_2: Perceptron,
    pub output: Perceptron,
}

impl Network {
    pub fn new() -> Self {
        Self {
            hidden_1: Perceptron::new(2),
            hidden_2: Perceptron::new(2),
            output: Perceptron::new(2),
        }
    }
    pub fn predict(&self, inputs: &Vec<f64>) -> f64 {
         println!("Inputs, {:?}", vec![inputs[0], inputs[1]]);
        let h1 = self.hidden_1.predict(inputs);

        let h2 = self.hidden_2.predict(inputs);

        let hidden_outputs = vec![h1, h2];
        println!("primeiro, {:?}", vec![h1, h2]);
        let result = self.output.predict(&hidden_outputs);
        println!("final {:?}", result);
        result
    }
}
