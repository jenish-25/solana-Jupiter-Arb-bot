use rand::Rng;

pub fn generate_random_wsol_amount() -> f64 {
    let mut rng = rand::thread_rng();
    rng.gen_range(0.31..=0.51)
}

pub fn generate_random_wsol_amount_with_seed(seed: u64) -> f64 {
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    
    let mut rng = StdRng::seed_from_u64(seed);
    rng.gen_range(0.31..=0.51)
}

pub fn generate_multiple_random_amounts(count: usize) -> Vec<f64> {
    let mut rng = rand::thread_rng();
    (0..count)
        .map(|_| rng.gen_range(0.31..=0.51))
        .collect()
} 