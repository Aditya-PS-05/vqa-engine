use vqa_engine::{Circuit, Observable, spsa_optimize, evaluate_cost};

#[test]
fn spsa_finds_pi_for_rx() {
    let mut circ = Circuit::new(1);
    circ.add_rx(0, 0);
    let obs = Observable::Z(0);

    let cost = |params: &[f64]| -> f64 { evaluate_cost(&circ, params, &obs) };
    let init = vec![0.0f64];
    let theta = spsa_optimize(init, cost, 200);
    let final_cost = cost(&theta);
    // Expect final cost to be near -1 (state |1>)
    assert!(final_cost < -0.9, "final cost was {} (expected < -0.9)", final_cost);
}
