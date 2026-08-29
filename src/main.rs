#![allow(warnings)]
mod UI;
mod dataset;
mod perceptron;
mod network;
use UI::app::app::App;
use dataset::Dataset;
use dataset::sample::Sample;
use perceptron::Perceptron;

fn main() -> iced::Result {
    // let dataset = Dataset::and();

    // let mut perceptron = Perceptron::new(2);

    // perceptron.train(&dataset, 0.1, 10);
    
    iced::application("Machine Learning", App::update, App::view)
        .subscription(App::subscription)
        .run()

    // #5 test---------------------------
    // let sample = Sample::new(vec![1.0, 0.0], 0.0);

    // let mut perceptron = Perceptron::new(2);

    // perceptron.weights = vec![0.2, 0.4];
    // perceptron.bias = 0.1;

    // let prediction = perceptron.predict(&sample.inputs);

    // let error = perceptron.calculate_error(sample.expected, prediction);

    // println!("Antes do treinamento");
    // println!("Pesos: {:?}", perceptron.weights);
    // println!("Bias: {}", perceptron.bias);
    // println!("Previsão: {}", prediction);
    // println!("Erro: {}", error);

    // perceptron.update_weights(&sample.inputs, error, 0.1);

    // println!();

    // println!("Depois do treinamento");
    // println!("Pesos: {:?}", perceptron.weights);
    // println!("Bias: {}", perceptron.bias);

    // #00 Test - ---------------------------------------------
    // let dataset = Dataset::and();
    // let input_size = dataset.samples[0].inputs.len();

    // let mut perceptron = Perceptron::new(2);
    // perceptron.weights = vec![0.2, 0.4];
    // perceptron.bias = 0.1;

    // #4 Test - prediction calc--------------------------------------
    // for sample in &dataset.samples {
    //     let z = perceptron.compute(&sample.inputs);
    //     let prediction = perceptron.predict(&sample.inputs);

    //     println!(
    //         "Entradas: {:?} | z = {:.2} | Previsto = {} | Esperado = {}",
    //         sample.inputs, z, prediction, sample.expected
    //     );
    // }

    // #3 Test - Z Calc----------------------------------------------
    // for sample in &dataset.samples {
    //     let z = perceptron.compute(&sample.inputs);

    //     println!("Entradas: {:?} -> z = {}", sample.inputs, z);
    // }
    // #2 Test - Perceptron use with static weights and bias----------------------------------
    // println!("Quantidade de exemplo:{}", dataset.samples.len());
    // println!("Número de entradas: {}", input_size);
    // println!("Pesos: {:?}", perceptron.weights);
    // println!("Bias: {}", perceptron.bias);

    // 1# Test - dataset samples test if it's ok-----------------------------
    // for sample in &dataset.samples{
    //     println!("entradas: {:?} -> Esperado: {}",
    //         sample.inputs,
    //         sample.expected
    //     );
    // }
}
