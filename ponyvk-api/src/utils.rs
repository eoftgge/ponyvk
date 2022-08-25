use rand::prelude::StdRng;
use rand::SeedableRng;

pub fn std_rng() -> StdRng {
    StdRng::from_rng(rand::thread_rng()).unwrap()
}
