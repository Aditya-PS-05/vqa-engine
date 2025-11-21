use crate::simulator::{rx_matrix, ry_matrix, Simulator};

#[derive(Debug, Clone)]
pub enum GateKind {
    RX,
    RY,
    CZ,
}

#[derive(Debug, Clone)]
pub struct Gate {
    pub kind: GateKind,
    pub qubits: Vec<usize>,
    pub param_idx: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct Circuit {
    pub n_qubits: usize,
    pub gates: Vec<Gate>,
}

impl Circuit {
    pub fn new(n_qubits: usize) -> Self {
        Circuit { n_qubits, gates: Vec::new() }
    }

    pub fn add_rx(&mut self, qubit: usize, param_idx: usize) {
        self.gates.push(Gate { kind: GateKind::RX, qubits: vec![qubit], param_idx: Some(param_idx) });
    }

    pub fn add_ry(&mut self, qubit: usize, param_idx: usize) {
        self.gates.push(Gate { kind: GateKind::RY, qubits: vec![qubit], param_idx: Some(param_idx) });
    }

    pub fn add_cz(&mut self, control: usize, target: usize) {
        self.gates.push(Gate { kind: GateKind::CZ, qubits: vec![control, target], param_idx: None });
    }

    /// Apply circuit to the simulator using params slice for parameterized gates.
    pub fn apply(&self, sim: &mut Simulator, params: &[f64]) {
        for g in &self.gates {
            match g.kind {
                GateKind::RX => {
                    let theta = params[g.param_idx.expect("param idx")] ;
                    let m = rx_matrix(theta);
                    sim.apply_one_qubit_gate(g.qubits[0], m);
                }
                GateKind::RY => {
                    let theta = params[g.param_idx.expect("param idx")] ;
                    let m = ry_matrix(theta);
                    sim.apply_one_qubit_gate(g.qubits[0], m);
                }
                GateKind::CZ => {
                    sim.apply_cz(g.qubits[0], g.qubits[1]);
                }
            }
        }
    }
}
