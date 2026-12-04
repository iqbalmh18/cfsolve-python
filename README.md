# cfsolve-python

[![PyPI](https://img.shields.io/pypi/v/cfsolve-python)](https://pypi.org/project/cfsolve-python/)
[![Python Versions](https://img.shields.io/badge/python-3.10%20%7C%203.11%20%7C%203.12%20%7C%203.13-blue)](https://pypi.org/project/cfsolve-python/)
[![Platform](https://img.shields.io/badge/platform-linux%20x86__64-lightgrey)](https://pypi.org/project/cfsolve-python/)
[![CI](https://github.com/iqbalmh18/cfsolve-python/actions/workflows/ci.yml/badge.svg)](https://github.com/iqbalmh18/cfsolve-python/actions/workflows/ci.yml)
[![Release](https://github.com/iqbalmh18/cfsolve-python/actions/workflows/release.yml/badge.svg)](https://github.com/iqbalmh18/cfsolve-python/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

> Independent fork of [chris124567/cfsolve](https://github.com/chris124567/cfsolve) by **Christopher Tarry** (MIT License, `Copyright (c) 2026 Christopher Tarry`), maintained at [iqbalmh18/cfsolve-python](https://github.com/iqbalmh18/cfsolve-python). See [`LICENSE`](LICENSE).

Cloudflare Turnstile widgets and interstitial challenge pages normally require running JavaScript inside a real browser. `cfsolve-python` solves these challenges directly in Python using `asyncio` by emulating a browser profile (TLS/HTTP2 fingerprint and recorded browser probe answers), without launching Chromium or Playwright.

### Supported Challenge Types

- **Turnstile Widgets** (returns a token string):
  - `managed`
  - `non-interactive`
  - `invisible`
- **Cloudflare Challenge Pages** (returns `cf_clearance` + cookies + page HTML):
  - `managed`
  - `non-interactive`
  - `interactive`
  - `precursor_interstitial`

> [!NOTE]
> When using `cf_clearance` cookies returned by `clear()`, `clear_fetched()`, or `solve()`, send follow-up HTTP requests from the **same IP address and User-Agent** as the browser profile you loaded (for example [`profiles/safari-26-ios.json`](profiles/safari-26-ios.json)).

---

## What Changed

Compared to the upstream Rust-only repository, this fork focuses on Python usability and packaging:

- **Python distribution (`cfsolve-python`)**: Packaged with PyO3 and Maturin under `bindings/python/`.
- **Clean Python namespace**: Imports as `import cfsolve`, backed by the `cfsolve._native` extension and full `.pyi` type stubs (`py.typed`).
- **Leaner native wheel**: The Python extension builds only the solver core without bundling unused Rust MITM proxy/capture tooling.

---

## What's New

- **Native Python `asyncio` API**: `Browser`, `Options`, `Widget`, `FetchedPage`, `Outcome`, `Clearance`, `Cookie`, `PageDocument`, `SinkProtocol`, and typed `CfSolveError` exceptions.
- **Precursor interstitial & chained challenge support**: Added support for `precursor_interstitial` challenge pages and chained challenges (where a clearance form submission returns a follow-up challenge page, up to 4 hops in the same cookie jar) returning `cf_clearance`.
- **Hardening & regression tests**: Bounded WebSocket probe close timeouts, improved challenge script handling, and an offline + async cancellation test suite in Python.

---

## Architecture

```text
Your Python App (asyncio)
    ↓
cfsolve Python API (cfsolve/__init__.py, _native.pyi)
    ↓
PyO3 Adapter (cfsolve._native)
    ↓
Rust Execution Engine (HTTP/TLS impersonation, JS solver)
```

Python handles ergonomics, typing, and `asyncio` integration, while Rust performs the heavy network and challenge-solving work concurrently without blocking the Python GIL.

---

## Installation

Requires **Python >= 3.10** (verified on CPython 3.13, Linux `x86_64`).

```bash
uv add cfsolve-python
# or with pip
pip install cfsolve-python
```

### Building from source

If no prebuilt wheel is available for your platform, you need:

- Rust toolchain (see `rust-toolchain.toml`)
- CMake, a C/C++ compiler, `libclang`, and `git`
- `uv` or `maturin` (`>=1.7,<2.0`)

```bash
cd bindings/python
uvx maturin build --release
```

---

## Quick Start

### 1. Auto-detect Widget or Challenge Page (`browser.solve`)

Use `solve()` when you are not sure whether a URL shows a Turnstile widget or a Cloudflare challenge page:

```python
import asyncio

from cfsolve import Browser, CfSolveError, Profile


async def main() -> None:
    browser = Browser.impersonate(Profile.CHROME_149_LINUX)  # or Profile.SAFARI_26_IOS / "chrome-149-linux"

    try:
        outcome = await browser.solve("https://example.com/")
        if outcome.is_token:
            print("Turnstile token:", outcome.token)
        elif outcome.is_cleared and outcome.clearance is not None:
            print("cf_clearance:", outcome.clearance.clearance)
            print("Cookies:", outcome.clearance.cookie_dict())
            print("Final URL:", outcome.clearance.page.url)
    except CfSolveError as err:
        print(f"Failed ({type(err).__name__}): {err}")


asyncio.run(main())
```

### 2. Solve a Turnstile Widget (`browser.solve_turnstile`)

If you already know the `sitekey` (and optional `action` / `cdata`), you can solve directly on a blank page without fetching the target HTML:

```python
import asyncio

from cfsolve import Browser, Profile, Widget


async def main() -> None:
    browser = Browser.impersonate(Profile.CHROME_149_LINUX)

    token = await browser.solve_turnstile(
        "https://example.com/login",
        page_source="blank",
        widget=Widget(sitekey="0x4AAAAAA000000000000000", action="login"),
    )
    print("Token:", token)


asyncio.run(main())
```

You can also use `page_source="navigate"` (default) to let `cfsolve` fetch the page automatically, or `page_source="html"` with `html="..."` if you already fetched the page yourself.

### 3. Clear a Challenge Page (`browser.clear` / `browser.clear_fetched`)

```python
import asyncio

from cfsolve import Browser, FetchedPage, Profile


async def main() -> None:
    browser = Browser.impersonate(Profile.SAFARI_26_IOS)

    # Option A: let cfsolve fetch and clear the URL
    clearance = await browser.clear("https://example.com/")
    print("Cookies:", clearance.cookie_dict())

    # Option B: pass a challenge page you already fetched
    page = FetchedPage(url="https://example.com/", status=403, html="<html>...</html>")
    clearance = await browser.clear_fetched(page)
    print("cf_clearance:", clearance.clearance)


asyncio.run(main())
```

### 4. Proxy, Custom CA, & Progress Logging (`Options`)

```python
from cfsolve import Browser, Options, SinkProtocol


class ConsoleSink:
    def artifact(self, name: str, contents: bytes) -> None:
        print(f"[artifact] {name}: {len(contents)} bytes")

    def progress(self, message: str) -> None:
        print(f"[progress] {message}")


sink: SinkProtocol = ConsoleSink()
options = Options(proxy="socks5h://127.0.0.1:1080", sink=sink)
```

You can also load a `Browser` from in-memory JSON strings or dicts instead of a file:

```python
browser = Browser.from_json(fingerprint_dict, answers=answers_dict)
```

### 5. Scraping Workflow (Lazy Solve + Reusing `cf_clearance`)

In a scraper, load `Browser` once and only call `clear_fetched()` when your HTTP client hits a Cloudflare challenge. Reuse the returned `clearance.cookie_dict()` together with the **same proxy/IP** and the profile's **`User-Agent`**:

```python
import json
from importlib.resources import files

from cfsolve import Browser, FetchedPage, NotChallengedError, Options, Profile

profile = Profile.CHROME_149_LINUX
profile_data = json.loads((files("cfsolve") / "profiles" / f"{profile.value}.json").read_text(encoding="utf-8"))
user_agent = profile_data["transport"]["headers"]["User-Agent"]
proxy = "socks5h://127.0.0.1:1080"

browser = Browser.impersonate(profile)
options = Options(proxy=proxy)


async def fetch_with_clearance(url: str) -> tuple[str, dict[str, str]]:
    # 1. Fetch with your own HTTP client using the same User-Agent and proxy
    status, html, set_cookies = await your_http_get(
        url, headers={"User-Agent": user_agent}, proxy=proxy
    )

    # 2. If challenged, clear it and reuse the returned cookies
    try:
        clearance = await browser.clear_fetched(
            FetchedPage(url=url, status=status, html=html, set_cookies=set_cookies),
            options=options,
        )
        return clearance.page.html, clearance.cookie_dict()
    except NotChallengedError:
        return html, {}
```

### 6. Capture & Use a Custom Browser Profile (`CaptureProxy` + `generate_profile`)

You can record a real browser session through `CaptureProxy`, build a validated profile + `answers.json` with `generate_profile`, and load it dynamically with `Browser.read(...)` or `Browser.from_json(...)`:

```python
import asyncio
import logging
import cfsolve

logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)s] %(message)s")
log = logging.getLogger("cfsolve.capture")


async def main() -> None:
    # 1. Start the MITM capture proxy and browse the target through it (2-3 loads recommended)
    async with await cfsolve.CaptureProxy.start(
        out_dir="./captures",
        sites=["zerocaptcha.io"],
        listen="127.0.0.1:8888",
        ca_dir="./ca",  # optional; auto-generates & reuses CA cert/key
    ) as proxy:
        log.info("Capture proxy listening on %s (CA: ./ca/ca-cert.pem)", proxy.address)
        await asyncio.to_thread(input, "Open target in browser via proxy, then press Enter...")

    # 2. Generate and validate the profile + answers from the captured sessions
    profile, answers = cfsolve.generate_profile(
        "./captures",
        output_path="./my-profile.json",
        base_profile=cfsolve.Profile.CHROME_149_LINUX,
    )

    # 3a. Use directly from memory:
    browser = cfsolve.Browser.from_json(profile, answers=answers)
    # 3b. Or load the saved file later without re-capturing:
    # browser = cfsolve.Browser.read("./my-profile.json")

    outcome = await browser.solve("https://zerocaptcha.io/captcha-test/cloudflare-turnstile-managed")
    log.info("Solved: %s", outcome.kind)


asyncio.run(main())
```

> [!TIP]
> Launch Chrome/Chromium against the proxy in another terminal:
> ```bash
> google-chrome --proxy-server="http://127.0.0.1:8888" --user-data-dir=/tmp/cf-cap-chrome --ignore-certificate-errors "https://zerocaptcha.io/captcha-test/cloudflare-turnstile-managed"
> ```
> When `ca_dir` is provided, `CaptureProxy` automatically generates and reuses `ca-cert.der`, `ca-key.der`, and `ca-cert.pem` (also served at `http://proxy.ca/ssl` or `proxy.ca_pem`). The CA is only used during capture, not when solving with `Browser.read` / `Browser.from_json`.

> [!IMPORTANT]
> `Browser.solve_turnstile`, `Browser.clear`, `Browser.clear_fetched`, `Browser.solve`, `CaptureProxy.start`, and `proxy.stop` return an `asyncio.Future`. Await them directly or pass them to `asyncio.gather(...)`. Do **not** pass them directly to `asyncio.create_task(...)` (which expects a coroutine); wrap the `await` in an `async def` function if you need a `Task`.

---

## API Reference

### `Browser`

| Method | Description | Return Type |
| --- | --- | --- |
| `Browser.impersonate(profile=Profile.SAFARI_26_IOS)` | Load a bundled browser profile (`Profile.SAFARI_26_IOS`, `Profile.CHROME_149_LINUX`, or string name). | `Browser` |
| `Browser.read(path)` | Load a custom browser profile from a JSON file (`str \| PathLike[str]`). | `Browser` |
| `Browser.from_json(fingerprint, answers=None, challenge_page_answers=None)` | Load a browser profile from JSON strings or dicts. | `Browser` |
| `browser.solve(url, options=None)` | Solve either a Turnstile widget or a challenge page. | `Future[Outcome]` |
| `browser.solve_turnstile(url, page_source="navigate", html=None, referrer_policy=None, widget=None, options=None)` | Solve a Turnstile widget (`page_source`: `"navigate"`, `"html"`, or `"blank"`). | `Future[str]` |
| `browser.clear(url, options=None)` | Fetch and clear a Cloudflare challenge page. | `Future[Clearance]` |
| `browser.clear_fetched(page, options=None)` | Clear a challenge page from a pre-fetched `FetchedPage`. | `Future[Clearance]` |

### Profile Capture & Generation

| Symbol | Description | Return Type |
| --- | --- | --- |
| `CaptureProxy.start(out_dir, sites=None, listen="127.0.0.1:0", ca_dir=None, upstream_proxy=None, base_profile=None)` | Start a local MITM capture proxy (`address`, `out_dir`, `ca_pem`, `stop()`, `async with`). | `Future[CaptureProxy]` |
| `generate_profile(capture_dir, output_path=None, base_profile=None, worker_fetch_rejected=None)` | Build and validate `(profile, answers)` from a capture directory; optionally write `<stem>.json` and `<stem>/answers.json` or override `worker_fetch_rejected`. | `tuple[dict, dict]` |

### Data & Configuration Types

| Type | Key Attributes / Methods |
| --- | --- |
| `Options(proxy=None, trusted_root=None, sink=None)` | Per-call proxy URL, optional trusted root certificate bytes (`bytes \| bytearray \| Sequence[int] \| None`; getter returns `bytes \| None`), and optional `SinkProtocol` callback. |
| `Widget(sitekey, action=None, cdata=None)` | Explicit Turnstile widget parameters. |
| `FetchedPage(url, status, html, referrer_policy=None, set_cookies=())` | Pre-fetched challenge response passed to `clear_fetched`. |
| `Outcome` | `.kind` (`"token"` \| `"cleared"`), `.token`, `.clearance`, `.is_token`, `.is_cleared`. |
| `Clearance` | `.clearance`, `.cookies` (`list[Cookie]`), `.page` (`PageDocument`), `.cookie_dict()`. |
| `Cookie` | `.name`, `.value`, `.domain`, `.path`, `.http_only`, `.secure`, `.same_site`, `.max_age`, `.expires_epoch_s`. |
| `PageDocument` | `.url`, `.status`, `.html`. |
| `Profile` | `str` enum of bundled profiles: `Profile.SAFARI_26_IOS` (`"safari-26-ios"`), `Profile.CHROME_149_LINUX` (`"chrome-149-linux"`). |
| `SinkProtocol` | `typing.Protocol` with `artifact(name: str, contents: bytes) -> None` and `progress(message: str) -> None`. |

### Exceptions

All solver exceptions inherit from `CfSolveError`:

| Exception | When it is raised | Extra Attributes |
| --- | --- | --- |
| `ConfigError` | Invalid profile, JSON, or options. | — |
| `NetworkError` | Connection or transport failure. | — |
| `BlockedError` | Target returned an error page instead of a challenge. | `.status: int` |
| `ChallengedError` | `solve_turnstile` hit a full challenge page (clear it first). | `.status: int` |
| `NotChallengedError` | `clear` / `clear_fetched` found no challenge page. | — |
| `RejectedError` | Cloudflare rejected the challenge submission. | `.stage: str` |
| `SinkError` | Python `sink.artifact(...)` raised an exception. | — |
| `UnsupportedError` | Unrecognized challenge build or missing widget. | — |

---

## Development & Testing

```bash
# Rust checks & unit tests
cargo fmt --check
cargo check --workspace
cargo check --lib --no-default-features
cargo clippy --lib --tests
cargo test --lib

# Python binding Rust tests, lint, & typecheck
cargo test --lib --manifest-path bindings/python/Cargo.toml
uvx ruff check bindings/python
uvx pyright --pythonpath bindings/python/.venv/bin/python bindings/python

# Build release wheel
cd bindings/python && uvx maturin build --release

# Run Python test suite (offline by default; set CFSOLVE_LIVE_TESTS=1 for live test)
pytest bindings/python/tests/test_cfsolve.py -v
```

---

## License & Credits

- **License**: MIT (`Copyright (c) 2026 Christopher Tarry`). See [`LICENSE`](LICENSE).
- **Upstream**: [`chris124567/cfsolve`](https://github.com/chris124567/cfsolve).
- **Vendored dependencies**: Patched crates in [`vendor/`](vendor/) (`btls-sys`, `wreq`, `http2`) retain their respective upstream licenses.
