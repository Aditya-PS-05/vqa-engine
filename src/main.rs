use vqa_engine::{Circuit, Observable, spsa_optimize, evaluate_cost};

fn main() {
    // Small example: 1-qubit circuit with an RX(theta) gate. We want to prepare |1> from |0>
    // by minimizing the expectation of Z (target -1).
    let mut circ = Circuit::new(1);
    // one parameter at index 0
    circ.add_rx(0, 0);

    let obs = Observable::Z(0);

    let cost = |params: &[f64]| -> f64 {
        evaluate_cost(&circ, params, &obs)
    };

    let init = vec![0.0f64];
    println!("Initial cost: {}", cost(&init));
    let theta = spsa_optimize(init, cost, 200);
    println!("Optimized params: {:?}", theta);
    println!("Final cost: {}", cost(&theta));
}
