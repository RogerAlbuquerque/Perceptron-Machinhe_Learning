use super::sample::Sample;
pub struct Dataset
{
    pub samples: Vec<Sample>,
}


impl Dataset {
    pub fn new(samples: Vec<Sample>) -> Self {
        Self {
            samples,
        }
    }

    pub fn and() -> Self {
        Self::new(vec![
            Sample::new(vec![0.0, 0.0], 0.0),
            Sample::new(vec![0.0, 1.0], 0.0),
            Sample::new(vec![1.0, 0.0], 0.0),
            Sample::new(vec![1.0, 1.0], 1.0),
        ])
    }

        pub fn xor() -> Self {
        Self::new(vec![
            Sample::new(vec![0.0, 0.0], 0.0),
            Sample::new(vec![0.0, 1.0], 1.0),
            Sample::new(vec![1.0, 0.0], 1.0),
            Sample::new(vec![1.0, 1.0], 0.0),
        ])
    }
}
