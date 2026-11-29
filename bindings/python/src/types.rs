use pyo3::prelude::*;

#[pyclass(name = "Options")]
pub struct PyOptions {
    #[pyo3(get, set)]
    pub proxy: Option<String>,
    #[pyo3(get, set)]
    pub trusted_root: Option<Vec<u8>>,
    pub sink: Option<Py<PyAny>>,
}

#[pymethods]
impl PyOptions {
    #[new]
    #[pyo3(signature = (proxy=None, trusted_root=None, sink=None))]
    pub fn new(
        proxy: Option<String>,
        trusted_root: Option<Vec<u8>>,
        sink: Option<Py<PyAny>>,
    ) -> Self {
        Self {
            proxy,
            trusted_root,
            sink,
        }
    }

    #[getter]
    pub fn sink(&self, py: Python<'_>) -> Option<Py<PyAny>> {
        self.sink.as_ref().map(|sink| sink.clone_ref(py))
    }

    #[setter]
    pub fn set_sink(&mut self, sink: Option<Py<PyAny>>) {
        self.sink = sink;
    }

    fn __repr__(&self) -> String {
        format!(
            "Options(proxy={:?}, trusted_root={}, sink={})",
            self.proxy,
            self.trusted_root.as_ref().map_or(0, Vec::len),
            self.sink.is_some()
        )
    }
}

#[pyclass(name = "Widget", from_py_object)]
#[derive(Clone)]
pub struct PyWidget {
    #[pyo3(get, set)]
    pub sitekey: String,
    #[pyo3(get, set)]
    pub action: Option<String>,
    #[pyo3(get, set)]
    pub cdata: Option<String>,
}

#[pymethods]
impl PyWidget {
    #[new]
    #[pyo3(signature = (sitekey, action=None, cdata=None))]
    pub fn new(sitekey: String, action: Option<String>, cdata: Option<String>) -> Self {
        Self {
            sitekey,
            action,
            cdata,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Widget(sitekey={:?}, action={:?}, cdata={:?})",
            self.sitekey, self.action, self.cdata
        )
    }
}

#[pyclass(name = "FetchedPage", from_py_object)]
#[derive(Clone)]
pub struct PyFetchedPage {
    #[pyo3(get, set)]
    pub url: String,
    #[pyo3(get, set)]
    pub status: u16,
    #[pyo3(get, set)]
    pub html: String,
    #[pyo3(get, set)]
    pub referrer_policy: Option<String>,
    #[pyo3(get, set)]
    pub set_cookies: Vec<String>,
}

#[pymethods]
impl PyFetchedPage {
    #[new]
    #[pyo3(signature = (url, status, html, referrer_policy=None, set_cookies=Vec::new()))]
    pub fn new(
        url: String,
        status: u16,
        html: String,
        referrer_policy: Option<String>,
        set_cookies: Vec<String>,
    ) -> Self {
        Self {
            url,
            status,
            html,
            referrer_policy,
            set_cookies,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "FetchedPage(url={:?}, status={}, html_len={}, set_cookies={})",
            self.url,
            self.status,
            self.html.len(),
            self.set_cookies.len()
        )
    }
}

#[pyclass(name = "Cookie", frozen, from_py_object)]
#[derive(Clone)]
pub struct PyCookie {
    #[pyo3(get)]
    pub name: String,
    #[pyo3(get)]
    pub value: String,
    #[pyo3(get)]
    pub domain: Option<String>,
    #[pyo3(get)]
    pub path: Option<String>,
    #[pyo3(get)]
    pub http_only: bool,
    #[pyo3(get)]
    pub secure: bool,
    #[pyo3(get)]
    pub same_site: Option<String>,
    #[pyo3(get)]
    pub max_age: Option<u64>,
    #[pyo3(get)]
    pub expires_epoch_s: Option<u64>,
}

#[pymethods]
impl PyCookie {
    fn __repr__(&self) -> String {
        format!("Cookie(name={:?}, domain={:?})", self.name, self.domain)
    }
}

#[pyclass(name = "PageDocument", frozen, from_py_object)]
#[derive(Clone)]
pub struct PyPageDocument {
    #[pyo3(get)]
    pub url: String,
    #[pyo3(get)]
    pub status: u16,
    #[pyo3(get)]
    pub html: String,
}

#[pymethods]
impl PyPageDocument {
    fn __repr__(&self) -> String {
        format!(
            "PageDocument(url={:?}, status={}, html_len={})",
            self.url,
            self.status,
            self.html.len()
        )
    }
}

#[pyclass(name = "Clearance", frozen, from_py_object)]
#[derive(Clone)]
pub struct PyClearance {
    #[pyo3(get)]
    pub clearance: String,
    #[pyo3(get)]
    pub cookies: Vec<PyCookie>,
    #[pyo3(get)]
    pub page: PyPageDocument,
}

#[pymethods]
impl PyClearance {
    pub fn cookie_dict(&self) -> std::collections::HashMap<String, String> {
        self.cookies
            .iter()
            .map(|cookie| (cookie.name.clone(), cookie.value.clone()))
            .collect()
    }

    fn __repr__(&self) -> String {
        format!(
            "Clearance(clearance_len={}, cookies={}, page_url={:?})",
            self.clearance.len(),
            self.cookies.len(),
            self.page.url
        )
    }
}

#[pyclass(name = "Outcome", frozen)]
pub struct PyOutcome {
    #[pyo3(get)]
    pub kind: String,
    #[pyo3(get)]
    pub token: Option<String>,
    #[pyo3(get)]
    pub clearance: Option<PyClearance>,
}

#[pymethods]
impl PyOutcome {
    #[getter]
    pub fn is_token(&self) -> bool {
        self.token.is_some()
    }

    #[getter]
    pub fn is_cleared(&self) -> bool {
        self.clearance.is_some()
    }

    fn __repr__(&self) -> String {
        format!("Outcome(kind={:?})", self.kind)
    }
}
