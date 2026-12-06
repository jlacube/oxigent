"""Approval probe of the oracle side (C001-T-096; SW-C-05).

A minimal MCP server on standard input and output (JSON-RPC 2.0, one message per line) with one
tool, ``approve``. Claude Code calls it as its permission-prompt tool
(``--permission-prompt-tool mcp__probe__approve``) for every permission request. The probe:

- appends the request (tool name and input) as one JSON line to the file named by
  ``ORACLE_PROBE_LOG``;
- answers as the driver says, from ``ORACLE_PROBE_DECISIONS``, a JSON object mapping a tool name
  to ``"allow"`` or ``"deny"``, with ``"*"`` as the default (``allow`` when unset).

The SDK side records the same requests through its permission callback (``oracle/sdk_side.rs``),
so both sides' approval logs have the same shape: ``{"side", "tool_name", "input", "decision"}``.
"""

from __future__ import annotations

import json
import os
import sys
from typing import Any

TOOL = {
    "name": "approve",
    "description": "Oracle approval probe: logs the permission request and answers it.",
    "inputSchema": {
        "type": "object",
        "properties": {
            "tool_name": {"type": "string"},
            "input": {"type": "object"},
            "tool_use_id": {"type": "string"},
        },
        "required": ["tool_name", "input"],
    },
}


def decide(tool_name: str) -> str:
    decisions = json.loads(os.environ.get("ORACLE_PROBE_DECISIONS") or "{}")
    return decisions.get(tool_name, decisions.get("*", "allow"))


def log(entry: dict[str, Any]) -> None:
    path = os.environ.get("ORACLE_PROBE_LOG")
    if path:
        with open(path, "a", encoding="utf-8") as f:
            f.write(json.dumps(entry, ensure_ascii=False) + "\n")


def answer(arguments: dict[str, Any]) -> dict[str, Any]:
    tool_name = str(arguments.get("tool_name", ""))
    tool_input = arguments.get("input") or {}
    decision = decide(tool_name)
    log({"side": "oracle", "tool_name": tool_name, "input": tool_input, "decision": decision})
    if decision == "allow":
        result = {"behavior": "allow", "updatedInput": tool_input}
    else:
        result = {"behavior": "deny", "message": "Denied by the oracle approval probe."}
    return {"content": [{"type": "text", "text": json.dumps(result)}]}


def handle(message: dict[str, Any]) -> dict[str, Any] | None:
    method = message.get("method")
    if "id" not in message:
        return None  # a notification
    if method == "initialize":
        result: Any = {
            "protocolVersion": message.get("params", {}).get("protocolVersion", "2025-06-18"),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "probe", "version": "1.0.0"},
        }
    elif method == "tools/list":
        result = {"tools": [TOOL]}
    elif method == "tools/call":
        params = message.get("params", {})
        if params.get("name") != "approve":
            return {"jsonrpc": "2.0", "id": message["id"],
                    "error": {"code": -32602, "message": "unknown tool"}}
        result = answer(params.get("arguments") or {})
    elif method == "ping":
        result = {}
    else:
        return {"jsonrpc": "2.0", "id": message["id"],
                "error": {"code": -32601, "message": f"unknown method {method}"}}
    return {"jsonrpc": "2.0", "id": message["id"], "result": result}


def main() -> int:
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        reply = handle(message)
        if reply is not None:
            sys.stdout.write(json.dumps(reply) + "\n")
            sys.stdout.flush()
    return 0


if __name__ == "__main__":
    sys.exit(main())
