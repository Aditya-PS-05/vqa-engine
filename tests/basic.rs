use vqa_engine::{Circuit, Observable, evaluate_cost};
use std::f64::consts::PI;

#[test]
fn rx_pi_gives_minus_one() {
    let mut circ = Circuit::new(1);
    circ.add_rx(0, 0);
    let obs = Observable::Z(0);
    let params = [PI];
    let val = evaluate_cost(&circ, &params, &obs);
    assert!( (val + 1.0).abs() < 1e-8, "expect -1.0 got {}", val);
}
