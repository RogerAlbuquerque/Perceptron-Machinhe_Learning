mod dataset;
mod perceptron;
use dataset::Dataset;
use perceptron::Perceptron;

fn main() {
    let dataset = Dataset::and();
    let input_size = dataset.samples[0].inputs.len();

    let perceptron = Perceptron::new(input_size);

    // println!("Quantidade de exemplo:{}", dataset.samples.len());
    println!("Número de entradas: {}", input_size);
    println!("Pesos: {:?}", perceptron.weights);
    println!("Bias: {}", perceptron.bias);
    

    // for sample in &dataset.samples{
    //     println!("entradas: {:?} -> Esperado: {}",
    //         sample.inputs,
    //         sample.expected
    //     );
    // }
}
