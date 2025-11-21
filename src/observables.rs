use crate::simulator::Simulator;

#[derive(Debug, Clone)]
pub enum Observable {
    Z(usize),            // Pauli-Z on a single qubit
    SumZ(Vec<usize>),    // Sum of Z on many qubits
}

impl Observable {
    pub fn expectation(&self, sim: &Simulator) -> f64 {
        match self {
            Observable::Z(q) => {
                let dim = sim.state.len();
                let mask = 1usize << q;
                let mut exp = 0.0f64;
                for i in 0..dim {
                    let prob = sim.state[i].norm_sqr();
                    let val = if (i & mask) != 0 { -1.0 } else { 1.0 };
                    exp += val * prob;
                }
                exp
            }
            Observable::SumZ(qs) => {
                let mut total = 0.0f64;
                for q in qs.iter() {
                    let mask = 1usize << q;
                    let mut exp = 0.0f64;
                    let dim = sim.state.len();
                    for i in 0..dim {
                        let prob = sim.state[i].norm_sqr();
                        let val = if (i & mask) != 0 { -1.0 } else { 1.0 };
                        exp += val * prob;
                    }
                    total += exp;
                }
                total
            }
        }
    }
}

