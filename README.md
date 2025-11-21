vqa-engine
==========

A small Rust-based Variational Quantum Algorithm (VQA) engine for demos and learning.

Features
- Simple statevector simulator (small N)
- Parameterized circuits (RX, RY, CZ)
- Observable evaluation (Pauli-Z, sum)
- SPSA optimizer (black-box)

Try the example

Run the example binary (from workspace root):

```bash
cargo run --release
```

Run tests:

```bash
cargo test
```

Notes
- This is a compact educational implementation intended for small systems (n <= ~16 will be slow due to exponential statevector).
- For production, replace simulator with optimized linear algebra backends.
