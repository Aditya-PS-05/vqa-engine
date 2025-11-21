pub mod circuit;
pub mod simulator;
pub mod observables;
pub mod optimizers;

pub use circuit::{Circuit, GateKind};
pub use simulator::Simulator;
pub use observables::Observable;
pub use optimizers::{spsa_optimize, GradientDescentConfig};

/// Small convenience: evaluate a circuit with parameters and an observable
pub fn evaluate_cost(circuit: &Circuit, params: &[f64], obs: &Observable) -> f64 {
    let mut sim = Simulator::new(circuit.n_qubits);
    circuit.apply(&mut sim, params);
    obs.expectation(&sim)
}
