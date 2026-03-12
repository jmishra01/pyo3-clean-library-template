use rslib::{add_rs, greetings};
use pyo3::prelude::*;

#[pyfunction]
pub fn sum_rs(x: f32, y: f32) -> PyResult<f32> {
    Ok(add_rs(x, y))
}

#[pyfunction]
pub fn greetings_rs(name: &str) -> PyResult<String> {
    Ok(greetings(name))
}

#[pymodule]
#[pyo3(name = "_rslib")]
pub fn core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(sum_rs, m)?)?;
    m.add_function(wrap_pyfunction!(greetings_rs, m)?)?;
    Ok(())
}
