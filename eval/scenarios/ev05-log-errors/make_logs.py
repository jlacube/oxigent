"""Generator of ev05's snapshot logs (C001-T-109): python make_logs.py writes repo/logs/.

Deterministic (a fixed seed), so the committed logs can be reproduced; the check derives the
expected count from the committed snapshot, never from this script.
"""

import random
from pathlib import Path

LEVELS = ["INFO", "INFO", "INFO", "DEBUG", "WARN", "ERROR"]
MESSAGES = ["request served", "cache refreshed", "slow query", "connection reset", "retrying upload",
            "disk usage high", "user signed in", "token expired", "report generated"]


def main() -> None:
    rng = random.Random(20261209)
    out = Path(__file__).resolve().parent / "repo" / "logs"
    out.mkdir(parents=True, exist_ok=True)
    for day in range(1, 13):
        lines = 400 if day == 12 else rng.randint(25, 60)
        rows = []
        for i in range(lines):
            level = rng.choice(LEVELS)
            rows.append(f"2026-11-{day:02d}T{i // 60 % 24:02d}:{i % 60:02d}:00Z {level:<5} "
                        f"{rng.choice(MESSAGES)} id={rng.randint(1000, 9999)}")
        (out / f"app-2026-11-{day:02d}.log").write_text("\n".join(rows) + "\n", encoding="utf-8",
                                                         newline="\n")


if __name__ == "__main__":
    main()
