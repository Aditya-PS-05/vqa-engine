use ndarray::prelude::*;
use num_complex::Complex64;

#[derive(Debug, Clone)]
pub struct Simulator {
    pub n: usize,
    pub state: Array1<Complex64>,
}

impl Simulator {
    pub fn new(n: usize) -> Self {
        let dim = 1usize << n;
        let mut state = Array1::<Complex64>::zeros(dim);
        state[0] = Complex64::new(1.0, 0.0);
        Simulator { n, state }
    }

    pub fn apply_one_qubit_gate(&mut self, qubit: usize, gate: [[Complex64; 2]; 2]) {
        let dim = self.state.len();
        let mut out = self.state.clone();
        let mask = 1usize << qubit;
        for i in 0..dim {
            let bit = (i & mask) >> qubit;
            let i0 = i & !mask;
            let j = i0 | (0 << qubit);
            let k = i0 | (1 << qubit);
            // compute new amplitude for basis with this bit
            let a0 = self.state[j];
            let a1 = self.state[k];
            let new0 = gate[0][0] * a0 + gate[0][1] * a1;
            let new1 = gate[1][0] * a0 + gate[1][1] * a1;
            if bit == 0 {
                out[i] = new0;
            } else {
                out[i] = new1;
            }
        }
        self.state = out;
    }

    pub fn apply_cz(&mut self, control: usize, target: usize) {
        let dim = self.state.len();
        let c = 1usize << control;
        let t = 1usize << target;
        for i in 0..dim {
            if (i & c != 0) && (i & t != 0) {
                self.state[i] *= -1.0;
            }
        }
    }
}

pub fn rx_matrix(theta: f64) -> [[Complex64; 2]; 2] {
    let c = (theta / 2.0).cos();
    let s = (theta / 2.0).sin();
    [
        [Complex64::new(c, 0.0), Complex64::new(0.0, -s)],
        [Complex64::new(0.0, -s), Complex64::new(c, 0.0)],
    ]
}

pub fn ry_matrix(theta: f64) -> [[Complex64; 2]; 2] {
    let c = (theta / 2.0).cos();
    let s = (theta / 2.0).sin();
    [
        [Complex64::new(c, 0.0), Complex64::new(-s, 0.0)],
        [Complex64::new(s, 0.0), Complex64::new(c, 0.0)],
    ]
}
