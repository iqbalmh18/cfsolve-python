use std::sync::Arc;
use std::time::UNIX_EPOCH;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

use crate::constants::{
    OUTCOME_CLEARED, OUTCOME_TOKEN, PAGE_BLANK, PAGE_HTML, PAGE_NAVIGATE, SAME_SITE_LAX,
    SAME_SITE_STRICT,
};
use crate::sink::PySink;
use crate::types::{
    PyClearance, PyCookie, PyFetchedPage, PyOptions, PyOutcome, PyPageDocument, PyWidget,
};

pub fn parse_url(raw: &str) -> PyResult<cfsolve::Url> {
    cfsolve::Url::parse(raw).map_err(|err| PyValueError::new_err(format!("invalid url: {err}")))
}

pub fn parse_status(code: u16) -> PyResult<cfsolve::StatusCode> {
    cfsolve::StatusCode::from_u16(code)
        .map_err(|err| PyValueError::new_err(format!("invalid status code: {err}")))
}

pub fn to_rust_options(py: Python<'_>, options: Option<&PyOptions>) -> cfsolve::Options {
    let Some(options) = options else {
        return cfsolve::Options::default();
    };
    cfsolve::Options {
        proxy: options.proxy.clone(),
        trusted_root: options.trusted_root.clone(),
        sink: options
            .sink
            .as_ref()
            .map(|sink| Arc::new(PySink::new(sink.clone_ref(py))) as Arc<dyn cfsolve::Sink>),
    }
}

pub fn to_rust_widget(widget: PyWidget) -> cfsolve::Widget {
    cfsolve::Widget {
        sitekey: widget.sitekey,
        action: widget.action,
        cdata: widget.cdata,
    }
}

pub fn to_rust_page_source(
    source: &str,
    html: Option<String>,
    referrer_policy: Option<String>,
) -> PyResult<cfsolve::PageSource> {
    match source {
        PAGE_NAVIGATE => Ok(cfsolve::PageSource::Navigate),
        PAGE_HTML => {
            let html = html.ok_or_else(|| {
                PyValueError::new_err("html is required when page_source is 'html'")
            })?;
            Ok(cfsolve::PageSource::Html {
                html,
                referrer_policy,
            })
        }
        PAGE_BLANK => Ok(cfsolve::PageSource::Blank),
        other => Err(PyValueError::new_err(format!(
            "invalid page_source {other:?}: expected 'navigate', 'html', or 'blank'"
        ))),
    }
}

pub fn to_rust_turnstile(
    url: &str,
    page_source: &str,
    html: Option<String>,
    referrer_policy: Option<String>,
    widget: Option<PyWidget>,
) -> PyResult<cfsolve::Turnstile> {
    Ok(cfsolve::Turnstile {
        url: parse_url(url)?,
        page: to_rust_page_source(page_source, html, referrer_policy)?,
        widget: widget.map(to_rust_widget),
    })
}

pub fn to_rust_fetched_page(page: PyFetchedPage) -> PyResult<cfsolve::FetchedPage> {
    Ok(cfsolve::FetchedPage {
        url: parse_url(&page.url)?,
        status: parse_status(page.status)?,
        html: page.html,
        referrer_policy: page.referrer_policy,
        set_cookies: page.set_cookies,
    })
}

pub fn to_py_cookie(cookie: &cfsolve::Cookie<'_>) -> PyCookie {
    let same_site = if cookie.same_site_strict() {
        Some(SAME_SITE_STRICT.to_owned())
    } else if cookie.same_site_lax() {
        Some(SAME_SITE_LAX.to_owned())
    } else {
        None
    };
    let expires_epoch_s = cookie
        .expires()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_secs());
    PyCookie {
        name: cookie.name().to_owned(),
        value: cookie.value().to_owned(),
        domain: cookie.domain().map(str::to_owned),
        path: cookie.path().map(str::to_owned),
        http_only: cookie.http_only(),
        secure: cookie.secure(),
        same_site,
        max_age: cookie.max_age().map(|duration| duration.as_secs()),
        expires_epoch_s,
    }
}

pub fn to_py_page_document(page: cfsolve::PageDocument) -> PyPageDocument {
    PyPageDocument {
        url: page.url.to_string(),
        status: page.status.as_u16(),
        html: page.html,
    }
}

pub fn to_py_clearance(clearance: cfsolve::Clearance) -> PyClearance {
    PyClearance {
        clearance: clearance.clearance,
        cookies: clearance.cookies.iter().map(to_py_cookie).collect(),
        page: to_py_page_document(clearance.page),
    }
}

pub fn to_py_outcome(outcome: cfsolve::Outcome) -> PyOutcome {
    match outcome {
        cfsolve::Outcome::Token(token) => PyOutcome {
            kind: OUTCOME_TOKEN.to_owned(),
            token: Some(token),
            clearance: None,
        },
        cfsolve::Outcome::Cleared(clearance) => PyOutcome {
            kind: OUTCOME_CLEARED.to_owned(),
            token: None,
            clearance: Some(to_py_clearance(clearance)),
        },
    }
}

pub fn to_json_string(py: Python<'_>, value: &Bound<'_, PyAny>) -> PyResult<String> {
    if let Ok(text) = value.extract::<String>() {
        return Ok(text);
    }
    let json_module = py.import("json")?;
    json_module.call_method1("dumps", (value,))?.extract::<String>()
}
