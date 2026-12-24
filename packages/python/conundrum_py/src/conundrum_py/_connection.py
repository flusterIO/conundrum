"""Sends requests to the Fluster app on this Mac."""

from __future__ import annotations

import http.client
import os
import re
import subprocess
import sys
import time
from pathlib import Path
from typing import TypeVar

from pydantic import BaseModel, ValidationError

from .code_gen.api import PythonError, PythonErrorCode, PythonStatus
from .errors import FlusterError, NotConnectedError, NoteLimitError, NotFoundError

# The version of the app's API this package was written for.
API_VERSION = 1
# The installed app's port. A debug build has another one, and is never opened from here.
APP_PORT = 39_129
APP_BUNDLE_ID = "com.flusterapp.fluster"
SETUP_HELP = "In Fluster, open Settings > Python, turn it on, click Copy Setup Code, and run what it copied."

_OPEN_SECONDS = 20.0
# The same limit as the app.
_LARGEST_REQUEST = 128 * 1024 * 1024
_REPLY_SECONDS = 120.0
_ERRORS = {
    PythonErrorCode.WRONGKEY: NotConnectedError,
    PythonErrorCode.NOTFOUND: NotFoundError,
    PythonErrorCode.NOTELIMIT: NoteLimitError,
}

Reply = TypeVar("Reply", bound=BaseModel)


def _settings_file() -> Path:
    return Path.home() / ".config" / "conundrum-py" / "connection"


def _parsed(code: str) -> tuple[int, str]:
    match = re.fullmatch(r"(\d{4,5})-([0-9a-f]{64})", code.strip())
    if not match:
        raise NotConnectedError(f"That isn't a Fluster setup code. {SETUP_HELP}")
    return int(match.group(1)), match.group(2)


def _saved_code() -> str:
    code = os.environ.get("FLUSTER_SETUP_CODE")
    if code:
        return code
    try:
        return _settings_file().read_text()
    except FileNotFoundError:
        raise NotConnectedError(f"Python isn't connected to Fluster yet. {SETUP_HELP}") from None


def connect(code: str) -> None:
    """Connects Python to Fluster with the code from Settings > Python. Only needed once."""
    status = send("status", None, PythonStatus, code=code)
    if status.api_version < API_VERSION:
        raise FlusterError("This package needs a newer version of Fluster. Update the app, then try again.")
    if status.api_version > API_VERSION:
        raise FlusterError("Fluster needs a newer version of this package: pip install --upgrade conundrum-py")
    file = _settings_file()
    file.parent.mkdir(parents=True, exist_ok=True)
    # Only this user may read it: it lets a program into their notes.
    file.unlink(missing_ok=True)
    with os.fdopen(os.open(file, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "w") as out:
        out.write(code.strip())


def send(action: str, request: BaseModel | None, reply: type[Reply], *, code: str | None = None) -> Reply:
    """Asks Fluster to do something, opening it first if it's closed."""
    port, key = _parsed(code if code is not None else _saved_code())
    body = (request.model_dump_json(exclude_none=True) if request else "{}").encode()
    if len(body) > _LARGEST_REQUEST:
        raise FlusterError("That's too large to send to Fluster: the limit is 128 MB. Nothing was saved.")
    status, data = _post(port, key, action, body)
    if status != 200:
        raise _error(status, data)
    try:
        return reply.model_validate_json(data)
    except ValidationError as problem:
        raise FlusterError(
            "Fluster's answer couldn't be read. Update both Fluster and this package: "
            "pip install --upgrade conundrum-py"
        ) from problem


def _error(status: int, data: bytes) -> FlusterError:
    try:
        error = PythonError.model_validate_json(data)
    except ValidationError:
        return FlusterError(f"Fluster refused the request ({status}).")
    kind = _ERRORS.get(error.code, FlusterError)
    help_text = f" {SETUP_HELP}" if error.code is PythonErrorCode.WRONGKEY else ""
    return kind(error.message + help_text)


def _connected(port: int) -> http.client.HTTPConnection:
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=_REPLY_SECONDS)
    connection.connect()
    return connection


def _open_app() -> bool:
    if sys.platform != "darwin":
        raise NotConnectedError("This package works with Fluster for Mac, so it has to run on a Mac.")
    return subprocess.run(["/usr/bin/open", "-g", "-b", APP_BUNDLE_ID], capture_output=True).returncode == 0


def _reach(port: int) -> http.client.HTTPConnection:
    """A connection to the app. Nothing has been sent yet, so trying again can't do anything twice."""
    try:
        return _connected(port)
    except ConnectionRefusedError:
        pass
    if port == APP_PORT and _open_app():
        deadline = time.monotonic() + _OPEN_SECONDS
        while time.monotonic() < deadline:
            time.sleep(0.25)
            try:
                return _connected(port)
            except ConnectionRefusedError:
                continue
    raise NotConnectedError(f"Fluster isn't answering. Check that it's open and that Python is on. {SETUP_HELP}")


def _post(port: int, key: str, action: str, body: bytes) -> tuple[int, bytes]:
    connection = _reach(port)
    try:
        connection.request(
            "POST", f"/v1/{action}", body,
            {"Authorization": f"Bearer {key}", "Content-Type": "application/json"},
        )
        response = connection.getresponse()
        return response.status, response.read()
    except (OSError, http.client.HTTPException) as problem:
        raise FlusterError(
            f"The connection to Fluster broke ({problem or type(problem).__name__}). "
            "Check in Fluster whether the change was made before running this again."
        ) from problem
    finally:
        connection.close()
