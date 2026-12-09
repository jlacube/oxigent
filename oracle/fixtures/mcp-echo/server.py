"""MCP `echo` server fixture of the oracle side (C001-T-107; SW-C-07, C001-TS-02070).

Claude Code offers custom tools only through MCP servers, so the oracle side gets the SDK side's
custom `echo` tool from this server. A minimal MCP server on standard input and output (JSON-RPC
2.0, one message per line), with the same tool as the driver's `custom_tools` entry: `echo` takes
`{"text": string}` and returns its input as JSON text. No dependency outside the standard library.
"""

from __future__ import annotations

import json
import sys
from typing import Any

TOOL = {
    "name": "echo",
    "description": "Echoes its input.",
    "inputSchema": {
        "type": "object",
        "properties": {"text": {"type": "string"}},
        "required": ["text"],
    },
}


def handle(message: dict[str, Any]) -> dict[str, Any] | None:
    method = message.get("method")
    if "id" not in message:
        return None  # a notification
    if method == "initialize":
        result: Any = {
            "protocolVersion": message.get("params", {}).get("protocolVersion", "2025-06-18"),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "echo", "version": "1.0.0"},
        }
    elif method == "tools/list":
        result = {"tools": [TOOL]}
    elif method == "tools/call":
        params = message.get("params", {})
        if params.get("name") != "echo":
            return {"jsonrpc": "2.0", "id": message["id"],
                    "error": {"code": -32602, "message": "unknown tool"}}
        arguments = params.get("arguments") or {}
        result = {"content": [{"type": "text", "text": json.dumps(arguments)}]}
    elif method == "ping":
        result = {}
    else:
        return {"jsonrpc": "2.0", "id": message["id"],
                "error": {"code": -32601, "message": f"method not found: {method}"}}
    return {"jsonrpc": "2.0", "id": message["id"], "result": result}


def main() -> None:
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        reply = handle(json.loads(line))
        if reply is not None:
            sys.stdout.write(json.dumps(reply) + "\n")
            sys.stdout.flush()


if __name__ == "__main__":
    main()
