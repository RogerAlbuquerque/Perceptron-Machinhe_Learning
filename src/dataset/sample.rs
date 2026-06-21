pub struct Sample{
    pub inputs: Vec<f64>,
    pub expected: f64,
}

impl Sample
{
    pub fn new(inputs: Vec<f64>, expected: f64) -> Self
    {
        Self
        {
            inputs,
            expected,
        }
    }
}
