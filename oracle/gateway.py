"""Forwarding recording gateway of the opt-in oracle (C001-T-096; SW-C-05, SW-C-06).

Each side of an oracle run reaches the Messages API through one local gateway. The gateway
records every request and response as one JSON line in its record file:

- header names are recorded, header values never are: every value is replaced by "<redacted>",
  and a credential header (``x-api-key``, ``authorization``, ``proxy-authorization``) is
  recorded as a short fingerprint, ``sha256:<first 12 hex digits>``, so a driver can tell which
  credential a side sent without the secret entering a file (C001-NFR-003);
- request bodies are recorded as sent (JSON when they parse); response bodies as received.

Two modes:

- ``forward``: the request goes to the upstream API (``https://api.anthropic.com`` by default)
  with its headers unchanged, and the response streams back chunk by chunk.
- ``canned``: the gateway answers from a script, a JSON list of responses, without forwarding,
  for a driver that runs with a dummy key and for the Grep golden run. Each response is
  ``{"status": 200, "sse": [[event, data], ...]}`` or ``{"status": 4xx, "json": {...}}``. A
  request past the end of the script gets status 500 with an "end of script" error.

Run as a module: ``python oracle/gateway.py --mode canned --script s.json --record r.jsonl``;
it prints ``LISTENING <port>`` once ready.
"""

from __future__ import annotations

import argparse
import hashlib
import http.client
import json
import sys
import threading
import urllib.parse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any

CREDENTIAL_HEADERS = {"x-api-key", "authorization", "proxy-authorization"}
HOP_BY_HOP = {
    "connection",
    "keep-alive",
    "proxy-connection",
    "transfer-encoding",
    "te",
    "trailer",
    "upgrade",
    "host",
    "content-length",
    "accept-encoding",
}


def fingerprint(value: str) -> str:
    """A short, one-way fingerprint of a credential value."""
    return "sha256:" + hashlib.sha256(value.encode("utf-8")).hexdigest()[:12]


def recorded_headers(headers: Any) -> dict[str, str]:
    """Header names with their values redacted; credential headers as fingerprints."""
    out: dict[str, str] = {}
    for name, value in headers.items():
        lower = name.lower()
        out[lower] = fingerprint(value) if lower in CREDENTIAL_HEADERS else "<redacted>"
    return out


def parsed(body: bytes) -> Any:
    try:
        return json.loads(body.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError):
        return body.decode("utf-8", errors="replace")


def sse_bytes(events: list[list[Any]]) -> bytes:
    return b"".join(
        f"event: {event}\ndata: {json.dumps(data)}\n\n".encode("utf-8") for event, data in events
    )


class Gateway:
    """A running gateway; ``port`` is set once it listens."""

    def __init__(
        self,
        record: Path,
        mode: str = "forward",
        upstream: str = "https://api.anthropic.com",
        script: list[dict[str, Any]] | None = None,
    ) -> None:
        if mode not in ("forward", "canned"):
            raise ValueError(f"unknown gateway mode {mode!r}")
        self.record = record
        self.mode = mode
        self.upstream = urllib.parse.urlsplit(upstream)
        self.script = list(script or [])
        self.lock = threading.Lock()
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), self._handler())
        self.port = self.server.server_address[1]
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)

    @property
    def base_url(self) -> str:
        return f"http://127.0.0.1:{self.port}"

    def start(self) -> "Gateway":
        self.record.parent.mkdir(parents=True, exist_ok=True)
        self.thread.start()
        return self

    def stop(self) -> None:
        self.server.shutdown()
        self.server.server_close()

    def __enter__(self) -> "Gateway":
        return self.start()

    def __exit__(self, *_: object) -> None:
        self.stop()

    def write(self, entry: dict[str, Any]) -> None:
        line = json.dumps(entry, ensure_ascii=False)
        with self.lock, self.record.open("a", encoding="utf-8") as f:
            f.write(line + "\n")

    def next_canned(self) -> dict[str, Any]:
        with self.lock:
            if self.script:
                return self.script.pop(0)
        return {"status": 500, "json": {"type": "error", "error": {
            "type": "api_error", "message": "oracle gateway: end of script"}}}

    def records(self) -> list[dict[str, Any]]:
        if not self.record.exists():
            return []
        return [json.loads(l) for l in self.record.read_text(encoding="utf-8").splitlines() if l]

    def _handler(self) -> type[BaseHTTPRequestHandler]:
        gateway = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, *_: object) -> None:  # quiet
                pass

            def do_POST(self) -> None:  # noqa: N802
                self.handle_any("POST")

            def do_GET(self) -> None:  # noqa: N802
                self.handle_any("GET")

            def handle_any(self, method: str) -> None:
                length = int(self.headers.get("content-length") or 0)
                body = self.rfile.read(length) if length else b""
                entry: dict[str, Any] = {
                    "method": method,
                    "path": self.path,
                    "request_headers": recorded_headers(self.headers),
                    "request_body": parsed(body),
                }
                if gateway.mode == "canned":
                    status, headers, chunks = self.canned()
                else:
                    status, headers, chunks = self.forward(method, body)
                self.send_response(status)
                for name, value in headers:
                    self.send_header(name, value)
                self.send_header("transfer-encoding", "chunked")
                self.end_headers()
                received = bytearray()
                for chunk in chunks:
                    received.extend(chunk)
                    self.wfile.write(f"{len(chunk):x}\r\n".encode() + chunk + b"\r\n")
                    self.wfile.flush()
                self.wfile.write(b"0\r\n\r\n")
                entry["status"] = status
                entry["response_headers"] = {name.lower(): "<redacted>" for name, _ in headers}
                entry["response_body"] = parsed(bytes(received))
                gateway.write(entry)

            def canned(self) -> tuple[int, list[tuple[str, str]], list[bytes]]:
                answer = gateway.next_canned()
                status = int(answer.get("status", 200))
                if "sse" in answer:
                    return status, [("content-type", "text/event-stream")], [sse_bytes(answer["sse"])]
                body = json.dumps(answer.get("json", {})).encode("utf-8")
                return status, [("content-type", "application/json")], [body]

            def forward(self, method: str, body: bytes):
                up = gateway.upstream
                conn_type = http.client.HTTPSConnection if up.scheme == "https" else http.client.HTTPConnection
                conn = conn_type(up.hostname, up.port, timeout=600)
                headers = {k: v for k, v in self.headers.items() if k.lower() not in HOP_BY_HOP}
                headers["host"] = up.netloc
                conn.request(method, self.path, body=body or None, headers=headers)
                response = conn.getresponse()
                keep = [(k, v) for k, v in response.getheaders() if k.lower() not in HOP_BY_HOP]

                def chunks():
                    try:
                        while True:
                            chunk = response.read1(65536) if hasattr(response, "read1") else response.read(65536)
                            if not chunk:
                                break
                            yield chunk
                    finally:
                        conn.close()

                return response.status, keep, chunks()

        return Handler


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--mode", choices=["forward", "canned"], default="forward")
    parser.add_argument("--record", type=Path, required=True)
    parser.add_argument("--script", type=Path)
    parser.add_argument("--upstream", default="https://api.anthropic.com")
    args = parser.parse_args()
    script = json.loads(args.script.read_text(encoding="utf-8")) if args.script else None
    gateway = Gateway(args.record, args.mode, args.upstream, script).start()
    print(f"LISTENING {gateway.port}", flush=True)
    try:
        gateway.thread.join()
    except KeyboardInterrupt:
        gateway.stop()
    return 0


if __name__ == "__main__":
    sys.exit(main())
