mod dataset;
mod perceptron;
use dataset::Dataset;
use perceptron::Perceptron;

fn main() {
    let dataset = Dataset::and();

    println!("Quantidade de exemplo:{}", dataset.samples.len());

    for sample in &dataset.samples{
        println!("entradas: {:?} -> Esperado: {}",
            sample.inputs,
            sample.expected
        );
    }
}
