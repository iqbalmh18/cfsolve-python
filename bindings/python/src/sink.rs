use anyhow::Result;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

pub struct PySink {
    inner: Py<PyAny>,
}

impl PySink {
    pub fn new(inner: Py<PyAny>) -> Self {
        Self { inner }
    }
}

impl cfsolve::Sink for PySink {
    fn artifact(&self, name: &str, contents: &[u8]) -> Result<()> {
        Python::attach(|py| {
            let payload = PyBytes::new(py, contents);
            self.inner
                .call_method1(py, "artifact", (name, payload))
                .map(|_| ())
                .map_err(|err| anyhow::anyhow!(err.to_string()))
        })
    }

    fn progress(&self, message: &str) {
        Python::attach(|py| {
            let _ = self.inner.call_method1(py, "progress", (message,));
        });
    }
}
