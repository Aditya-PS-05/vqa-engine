use rand::prelude::*;
use rand::distributions::Uniform;

/// Simple gradient-descent config (finite-diff not implemented here fully)
pub struct GradientDescentConfig {
    pub lr: f64,
    pub steps: usize,
}

/// SPSA optimizer for noisy/blackbox functions.
/// `cost_fn` takes a parameter slice and returns scalar cost.
pub fn spsa_optimize<F>(theta: Vec<f64>, mut cost_fn: F, steps: usize) -> Vec<f64>
where
    F: FnMut(&[f64]) -> f64,
{
    // Simple stochastic hill-climb: propose random perturbations with decreasing radius
    let mut rng = thread_rng();
    let mut current = theta;
    let mut best_cost = cost_fn(&current);
    for k in 0..steps {
        let frac = 1.0 - (k as f64) / (steps as f64 + 1.0);
        let radius = 0.5 * frac.max(0.01);
        let uni = Uniform::new(-radius, radius);
        let mut proposal = current.clone();
        for i in 0..proposal.len() {
            proposal[i] += rng.sample(uni);
        }
        let y = cost_fn(&proposal);
        if y < best_cost {
            best_cost = y;
            current = proposal;
        }
    }
    current
}
