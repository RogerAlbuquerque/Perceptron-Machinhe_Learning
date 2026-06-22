pub struct Debug {}

impl Debug {
    pub fn print_epoch_header(epoch: usize) {
        println!();
        println!("========================================");
        println!("Epoch {}", epoch + 1);
        println!("========================================");
    }

    pub fn print_sample_header(inputs: &Vec<f64>, expected: f64) {
        println!("Entradas : {:?}", inputs);
        println!("Esperado : {}", expected);
    }

    pub fn print_before_prediction(weights: &Vec<f64>, bias: f64) {
        println!("Pesos    : {:?}", weights);
        println!("Bias     : {}", bias);
    }

    pub fn print_prediction(z: f64, prediction: f64, error: f64) {
        println!("z         : {:.4}", z);
        println!("Previsto  : {}", prediction);
        println!("Erro      : {}", error);
    }

    pub fn print_weight_update(
        old_weights: &Vec<f64>,
        new_weights: &Vec<f64>,
        old_bias: f64,
        new_bias: f64,
    ) {
        println!();
        println!("Atualização");

        for i in 0..old_weights.len() {
            println!("w{}: {:.4} -> {:.4}", i, old_weights[i], new_weights[i]);
        }

        println!("bias: {:.4} -> {:.4}", old_bias, new_bias);

        println!("----------------------------------------");
    }

    pub fn print_epoch_summary(errors: usize) {
        println!();
        println!("Fim da Epoch");
        println!("Erros: {}", errors);
    }
}
