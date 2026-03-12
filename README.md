# PyO3 Clean Library Template

This project shows a clean way to build:

- a reusable Rust library
- a Python library that wraps the Rust library

The main idea is simple:

- keep Rust business logic in one crate
- keep Python bindings in a separate crate
- expose only the functions Python needs

## Objective

The objective of this project is to learn how to:

1. create a Rust library for core logic
2. create a Python package as a wrapper over that Rust library
3. build the Python package with `PyO3` and `maturin`
4. use the Python package like a normal Python module

## Recommended directory structure

```text
pyo3-clean-library-template/
├── Cargo.toml
├── README.md
├── crates/
│   └── rslib/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           └── utils.rs
└── pylib/
    ├── Cargo.toml
    ├── pyproject.toml
    ├── python/
    │   └── pylib/
    │       └── __init__.py
    ├── src/
    │   └── lib.rs
    └── test/
        ├── __main__.py
        └── main.py
```

## What each folder does

### `crates/rslib`

This is the core Rust library.

Use it for:

- business logic
- utility functions
- calculations
- reusable Rust code

This crate should not contain Python-specific code.

### `pylib`

This is the Python wrapper crate.

Use it for:

- importing functions from `rslib`
- exposing Rust functions to Python with `PyO3`
- packaging the module with `maturin`

This crate is the bridge between Rust and Python.

## Project flow

The recommended flow is:

1. Write Rust logic in `crates/rslib/src/utils.rs`
2. Export functions from `crates/rslib/src/lib.rs`
3. Import `rslib` inside `pylib/src/lib.rs`
4. Wrap Rust functions with `#[pyfunction]`
5. Register them in `#[pymodule]`
6. Re-export them in `pylib/python/pylib/__init__.py`
7. Build the Python wheel with `maturin`
8. Install and use it from Python

## Workspace configuration

Root `Cargo.toml`:

```toml
[workspace]
members = ["crates/*", "pylib"]
resolver = "3"

[workspace.dependencies]
rslib = { path = "crates/rslib" }
```

This allows the Python wrapper crate to use the Rust crate from the same workspace.

## Rust core library example

Example from `crates/rslib/src/lib.rs`:

```rust
pub mod utils;

pub use utils::{add_rs, greetings};
```

This keeps the Rust logic reusable and easy to test.

## Python wrapper example

Example structure for `pylib/src/lib.rs`:

```rust
use pyo3::prelude::*;
use rslib::{add_rs, greetings};

#[pyfunction]
fn sum_rs(x: f32, y: f32) -> PyResult<f32> {
    Ok(add_rs(x, y))
}

#[pyfunction]
fn greetings_rs(name: &str) -> PyResult<String> {
    Ok(greetings(name))
}

#[pymodule]
#[pyo3(name = "_rslib")]
fn core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(sum_rs, m)?)?;
    m.add_function(wrap_pyfunction!(greetings_rs, m)?)?;
    Ok(())
}
```

This wrapper does not reimplement logic. It only exposes Rust functions to Python.

## Python package entrypoint

Example `pylib/python/pylib/__init__.py`:

```python
from ._rslib import greetings_rs, sum_rs

__all__ = ("sum_rs", "greetings_rs")
```

Now Python users can do:

```python
import pylib

print(pylib.sum_rs(10, 30))
print(pylib.greetings_rs("Jitendra"))
```

## Build and test

This project uses `run.sh` to build and test the Python wrapper.

The script does this:

1. cleans the Cargo build output
2. installs `maturin` if needed
3. builds the `pylib` wheel
4. uninstalls the old `pylib` package if already installed
5. installs the new wheel
6. runs the Python test code

Run it with:

```bash
./run.sh
```

If needed, install `maturin` manually:

```bash
python -m pip install maturin
```

## Why this structure is clean

This structure is clean because:

- Rust logic stays independent from Python bindings
- Python wrapper stays small and focused
- the Rust crate can be reused by other Rust projects
- the Python package is easier to maintain
- testing and packaging are simpler

## Summary

For a clean and stable setup:

- put core logic in `crates/rslib`
- put Python bindings in `pylib`
- use `PyO3` to expose Rust functions
- use `maturin` to build the Python package
- keep wrapper code thin and keep logic in Rust
