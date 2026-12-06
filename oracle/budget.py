"""Cost estimate, shared spend ledger and the $80 ceiling (C001-T-096; SW-C-02, CR-81).

Every C001-M-07 real-API run (the oracle drivers of C001-T-096, C001-T-107 and C001-T-108, and the
evaluation runs of C001-T-097 and C001-T-109 to C001-T-112) bills one API key under one shared
ceiling of 80 USD (Q-oraclebudget-01, Q-oracleceiling-01; trigger of C001-RISK-015).

- **Estimate** of one dispatch: for each side, the driver's expected input and output tokens at
  the pinned model's prices in the model table (USD per million tokens), summed over the sides.
- **Ceiling check**: a dispatch runs only while the recorded spend plus its estimate stays within
  the ceiling.
- **Ledger** (``oracle/spend-ledger.md``): one table row per dispatch side, with the cost that side
  reported, appended after the dispatch. The ``eval`` runner reads and appends the same file.
"""

from __future__ import annotations

import datetime as _dt
import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
MODEL_TABLE = ROOT / "crates" / "oxigent-model" / "data" / "model-table.json"
LEDGER = ROOT / "oracle" / "spend-ledger.md"
CEILING_USD = 80.0
#: The seeded expected tokens of a new driver, per side (CR-81): deliberately high, so the
#: estimate errs towards stopping until a first dispatch measures them.
DEFAULT_TOKENS = {"input": 100_000, "output": 8_000}

LEDGER_HEADER = """# Spend ledger of the C001-M-07 real-API runs

One shared ceiling of 80 USD for every real-API run of C001-M-07: the oracle drivers (C001-T-096,
C001-T-107, C001-T-108) and the evaluation runs (C001-T-097, C001-T-109 to C001-T-112). The
`oracle` and `eval` runners estimate each dispatch before it starts, run it only while the
recorded spend plus the estimate stays within the ceiling, and append one row per side afterwards
with the cost that side reported. Edit by hand only to correct a row, with a note.

| Date (UTC) | Runner | Scenario | Side | Model | Input tokens | Output tokens | Cost (USD) |
|---|---|---|---|---|---|---|---|
"""


@dataclass(frozen=True)
class Prices:
    """USD per million tokens."""

    input: float
    output: float


def model_prices(model: str, table: Path = MODEL_TABLE) -> Prices:
    """The prices of `model` (an ID or an alias of the model table)."""
    data = json.loads(table.read_text(encoding="utf-8"))
    model = data.get("aliases", {}).get(model, model)
    entry = data["models"].get(model)
    if not entry or "prices" not in entry:
        raise KeyError(f"model {model!r} has no prices in {table}")
    return Prices(float(entry["prices"]["input"]), float(entry["prices"]["output"]))


def cost(prices: Prices, input_tokens: int, output_tokens: int) -> float:
    return (input_tokens * prices.input + output_tokens * prices.output) / 1_000_000


def estimate(driver: dict[str, Any], sides: list[str], table: Path = MODEL_TABLE) -> float:
    """The estimated cost of one dispatch of `driver` on `sides`."""
    prices = model_prices(driver["model"], table)
    total = 0.0
    for side in sides:
        tokens = driver.get("expected_tokens", {}).get(side, DEFAULT_TOKENS)
        total += cost(prices, int(tokens["input"]), int(tokens["output"]))
    return total


def ensure_ledger(ledger: Path = LEDGER) -> None:
    if not ledger.exists():
        ledger.write_text(LEDGER_HEADER, encoding="utf-8")


def spent(ledger: Path = LEDGER) -> float:
    """The recorded spend: the sum of the cost column of every row."""
    if not ledger.exists():
        return 0.0
    total = 0.0
    for line in ledger.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) == 8:
            try:
                total += float(cells[7])
            except ValueError:
                continue  # the header and separator rows
    return total


@dataclass(frozen=True)
class Decision:
    allowed: bool
    spent: float
    estimate: float
    ceiling: float

    def line(self) -> str:
        verdict = "within" if self.allowed else "over"
        return (
            f"spent {self.spent:.4f} + estimate {self.estimate:.4f} = "
            f"{self.spent + self.estimate:.4f} USD, {verdict} the ceiling of {self.ceiling:.2f} USD"
        )


def check(estimate_usd: float, ledger: Path = LEDGER, ceiling: float = CEILING_USD) -> Decision:
    already = spent(ledger)
    return Decision(already + estimate_usd <= ceiling, already, estimate_usd, ceiling)


def append(
    runner: str,
    scenario: str,
    side: str,
    model: str,
    input_tokens: int,
    output_tokens: int,
    cost_usd: float,
    ledger: Path = LEDGER,
) -> None:
    ensure_ledger(ledger)
    date = _dt.datetime.now(_dt.timezone.utc).strftime("%Y-%m-%d %H:%M")
    row = (
        f"| {date} | {runner} | {scenario} | {side} | {model} | {input_tokens} | "
        f"{output_tokens} | {cost_usd:.4f} |\n"
    )
    with ledger.open("a", encoding="utf-8") as f:
        f.write(row)
