# Shared fixtures

What keeps the Rust and Swift engines drawing the same art.

- `images/`: small generated pictures (`scripts/images.py`).
- `cases.txt`: a name, a picture and `dotterel` options per line.
- `renders/`: what each case has to come out as. The Rust engine wrote them.

Both test suites reproduce every render byte for byte, and `scripts/parity.py`
compares the engines on options picked at random.

To add a case, add a line to `cases.txt` and run `scripts/parity.py --write`. If
that changes a render you did not mean to change, one of the engines has a bug.
