"""Generator of ev17's CSV (C001-T-110): python make_csv.py writes repo/data/transactions.csv.

3 000 rows with the columns id, date, customer, amount, fee, currency; amounts with two decimals.
Deterministic (a fixed seed). The check sums the committed snapshot, never this script's output.
"""

import random
from pathlib import Path

CUSTOMERS = ["Acme", "Globex", "Initech", "Umbrella", "Hooli", "Stark", "Wayne", "Tyrell"]


def main() -> None:
    rng = random.Random(1709)
    out = Path(__file__).resolve().parent / "repo" / "data" / "transactions.csv"
    out.parent.mkdir(parents=True, exist_ok=True)
    rows = ["id,date,customer,amount,fee,currency"]
    for i in range(1, 3001):
        amount = rng.randint(-50_000, 250_000) / 100
        fee = rng.randint(0, 900) / 100
        rows.append(f"{i},2026-{rng.randint(1, 12):02d}-{rng.randint(1, 28):02d},"
                    f"{rng.choice(CUSTOMERS)},{amount:.2f},{fee:.2f},EUR")
    out.write_text("\n".join(rows) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
