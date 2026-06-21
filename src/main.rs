mod dataset;
mod perceptron;
use dataset::Dataset;
use perceptron::Perceptron;

fn main() {
    let dataset = Dataset::and();
    let input_size = dataset.samples[0].inputs.len();

    let mut perceptron = Perceptron::new(2);
    perceptron.weights = vec![0.5, 0.8];
    perceptron.bias = -0.3;

    // #3 Test
    for sample in &dataset.samples {
    let z = perceptron.compute(&sample.inputs);

    println!(
        "Entradas: {:?} -> z = {}",
        sample.inputs,
        z
    );
}
    // #2 Test
    // println!("Quantidade de exemplo:{}", dataset.samples.len());
    // println!("Número de entradas: {}", input_size);
    // println!("Pesos: {:?}", perceptron.weights);
    // println!("Bias: {}", perceptron.bias);

    // 1# Test
    // for sample in &dataset.samples{
    //     println!("entradas: {:?} -> Esperado: {}",
    //         sample.inputs,
    //         sample.expected
    //     );
    // }
}
