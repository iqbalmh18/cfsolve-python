use std::path::PathBuf;
use std::sync::Arc;

use pyo3::prelude::*;
use pyo3::types::PyType;

use crate::constants::PAGE_NAVIGATE;
use crate::convert::{
    parse_url, to_json_string, to_py_clearance, to_py_outcome, to_rust_fetched_page,
    to_rust_options, to_rust_turnstile,
};
use crate::errors::{ConfigError, to_py_err};
use crate::runtime::spawn_async;
use crate::types::{PyFetchedPage, PyOptions, PyWidget};

#[pyclass(name = "Browser", frozen)]
pub struct PyBrowser {
    inner: Arc<cfsolve::Browser>,
}

pub(crate) fn builtin_profile_path(py: Python<'_>, profile: &str) -> PyResult<PathBuf> {
    if profile.is_empty()
        || profile.contains('/')
        || profile.contains('\\')
        || profile.contains("..")
    {
        return Err(ConfigError::new_err(format!(
            "unknown profile: {profile:?}"
        )));
    }
    let pkg_file: PathBuf = py.import("cfsolve")?.getattr("__file__")?.extract()?;
    let Some(pkg_dir) = pkg_file.parent() else {
        return Err(ConfigError::new_err(
            "could not locate cfsolve package directory",
        ));
    };
    Ok(pkg_dir.join("profiles").join(format!("{profile}.json")))
}

#[pymethods]
impl PyBrowser {
    #[classmethod]
    #[pyo3(signature = (profile="safari-26-ios"))]
    pub fn impersonate(_cls: &Bound<'_, PyType>, py: Python<'_>, profile: &str) -> PyResult<Self> {
        let path = builtin_profile_path(py, profile)?;
        let browser = py
            .detach(|| cfsolve::Browser::read(&path))
            .map_err(|err| to_py_err(py, err))?;
        Ok(Self {
            inner: Arc::new(browser),
        })
    }

    #[classmethod]
    pub fn read(_cls: &Bound<'_, PyType>, py: Python<'_>, path: PathBuf) -> PyResult<Self> {
        let browser = py
            .detach(|| cfsolve::Browser::read(path))
            .map_err(|err| to_py_err(py, err))?;
        Ok(Self {
            inner: Arc::new(browser),
        })
    }

    #[classmethod]
    #[pyo3(signature = (fingerprint, answers=None, challenge_page_answers=None))]
    pub fn from_json(
        _cls: &Bound<'_, PyType>,
        py: Python<'_>,
        fingerprint: &Bound<'_, PyAny>,
        answers: Option<&Bound<'_, PyAny>>,
        challenge_page_answers: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        let fp_value: serde_json::Value = parse_json(py, fingerprint, "fingerprint")?;
        let ans: Option<cfsolve::Answers> = answers
            .map(|value| parse_json(py, value, "answers"))
            .transpose()?;
        let cp_ans: Option<cfsolve::Answers> = challenge_page_answers
            .map(|value| parse_json(py, value, "challenge_page_answers"))
            .transpose()?;
        let browser = py
            .detach(|| cfsolve::Browser::try_new(fp_value, ans, cp_ans))
            .map_err(|err| to_py_err(py, err))?;
        Ok(Self {
            inner: Arc::new(browser),
        })
    }

    #[pyo3(signature = (url, page_source=PAGE_NAVIGATE, html=None, referrer_policy=None, widget=None, options=None))]
    pub fn solve_turnstile<'py>(
        &self,
        py: Python<'py>,
        url: &str,
        page_source: &str,
        html: Option<String>,
        referrer_policy: Option<String>,
        widget: Option<PyWidget>,
        options: Option<&PyOptions>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let turnstile = to_rust_turnstile(url, page_source, html, referrer_policy, widget)?;
        let opts = to_rust_options(py, options);
        let browser = Arc::clone(&self.inner);
        spawn_async(
            py,
            async move { browser.solve_turnstile(turnstile, &opts).await },
            |py, token| Ok(token.into_pyobject(py)?.into_any().unbind()),
        )
    }

    #[pyo3(signature = (url, options=None))]
    pub fn clear<'py>(
        &self,
        py: Python<'py>,
        url: &str,
        options: Option<&PyOptions>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let target = parse_url(url)?;
        let opts = to_rust_options(py, options);
        let browser = Arc::clone(&self.inner);
        spawn_async(
            py,
            async move { browser.clear(&target, &opts).await },
            |py, clearance| Py::new(py, to_py_clearance(clearance)).map(Py::into_any),
        )
    }

    #[pyo3(signature = (page, options=None))]
    pub fn clear_fetched<'py>(
        &self,
        py: Python<'py>,
        page: PyFetchedPage,
        options: Option<&PyOptions>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let fetched = to_rust_fetched_page(page)?;
        let opts = to_rust_options(py, options);
        let browser = Arc::clone(&self.inner);
        spawn_async(
            py,
            async move { browser.clear_fetched(fetched, &opts).await },
            |py, clearance| Py::new(py, to_py_clearance(clearance)).map(Py::into_any),
        )
    }

    #[pyo3(signature = (url, options=None))]
    pub fn solve<'py>(
        &self,
        py: Python<'py>,
        url: &str,
        options: Option<&PyOptions>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let target = parse_url(url)?;
        let opts = to_rust_options(py, options);
        let browser = Arc::clone(&self.inner);
        spawn_async(
            py,
            async move { browser.solve(&target, &opts).await },
            |py, outcome| Py::new(py, to_py_outcome(outcome)).map(Py::into_any),
        )
    }
}

pub(crate) fn parse_json<T: serde::de::DeserializeOwned>(
    py: Python<'_>,
    value: &Bound<'_, PyAny>,
    label: &str,
) -> PyResult<T> {
    let text = to_json_string(py, value)
        .map_err(|err| ConfigError::new_err(format!("invalid {label} json: {err}")))?;
    serde_json::from_str(&text)
        .map_err(|err| ConfigError::new_err(format!("invalid {label} json: {err}")))
}
