"""A stand-in for the app: it records each request and gives the reply from samples.json."""

import json
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

import pytest

SAMPLES = json.loads((Path(__file__).parent / "samples.json").read_text())
KEY = "a1" * 32


class FakeFluster:
    def __init__(self):
        self.requests = []
        self.replies = {action: (200, sample["reply"]) for action, sample in SAMPLES.items()}
        app = self

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                action = self.path.removeprefix("/v1/")
                if self.headers["Authorization"] != f"Bearer {KEY}":
                    status, reply = 401, {"code": "wrong_key", "message": "That key is out of date."}
                else:
                    app.requests.append((action, body))
                    status, reply = app.replies[action]
                data = json.dumps(reply).encode()
                self.send_response(status)
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)

            def log_message(self, *args):
                pass

        self.server = HTTPServer(("127.0.0.1", 0), Handler)
        self.code = f"{self.server.server_port}-{KEY}"
        threading.Thread(target=self.server.serve_forever, args=(0.01,), daemon=True).start()

    def fail(self, action, status, code, message="No."):
        self.replies[action] = (status, {"code": code, "message": message})


@pytest.fixture(autouse=True)
def home(tmp_path, monkeypatch):
    """Keeps the tests away from the real setup code."""
    monkeypatch.setenv("HOME", str(tmp_path))
    monkeypatch.delenv("FLUSTER_SETUP_CODE", raising=False)
    return tmp_path


@pytest.fixture
def app(monkeypatch):
    app = FakeFluster()
    monkeypatch.setenv("FLUSTER_SETUP_CODE", app.code)
    yield app
    app.server.shutdown()
    app.server.server_close()
