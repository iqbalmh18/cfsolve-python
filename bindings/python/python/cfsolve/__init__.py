from typing import Protocol

from ._native import (
    BlockedError,
    Browser,
    CfSolveError,
    ChallengedError,
    Clearance,
    ConfigError,
    Cookie,
    FetchedPage,
    NetworkError,
    NotChallengedError,
    Options,
    Outcome,
    PageDocument,
    RejectedError,
    SinkError,
    UnsupportedError,
    Widget,
)


class SinkProtocol(Protocol):
    def artifact(self, name: str, contents: bytes) -> None: ...
    def progress(self, message: str) -> None: ...


__all__ = [
    "BlockedError",
    "Browser",
    "CfSolveError",
    "ChallengedError",
    "Clearance",
    "ConfigError",
    "Cookie",
    "FetchedPage",
    "NetworkError",
    "NotChallengedError",
    "Options",
    "Outcome",
    "PageDocument",
    "RejectedError",
    "SinkError",
    "SinkProtocol",
    "UnsupportedError",
    "Widget",
]
