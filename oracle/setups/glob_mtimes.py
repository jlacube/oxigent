"""Setup hook of C001-TS-0474 (C001-T-107; SW-C-09): a copy resets modification times, so this
sets them on the fresh copy and checks them before the invocation.

Usage: python glob_mtimes.py <side> <copy>

"a.rs" at 10:00, "b.rs" at 12:00 and "c.rs" at 11:00 on 2026-12-01 (UTC).
"""

import datetime
import os
import pathlib
import sys

TIMES = {"a.rs": 10, "b.rs": 12, "c.rs": 11}


def main() -> int:
    copy = pathlib.Path(sys.argv[2])
    for name, hour in TIMES.items():
        stamp = datetime.datetime(2026, 12, 1, hour, 0, tzinfo=datetime.timezone.utc).timestamp()
        os.utime(copy / name, (stamp, stamp))
    for name, hour in TIMES.items():
        got = datetime.datetime.fromtimestamp((copy / name).stat().st_mtime, datetime.timezone.utc)
        if (got.hour, got.minute) != (hour, 0):
            print(f"error: {name} has modification time {got.isoformat()}", file=sys.stderr)
            return 1
    print(f"{sys.argv[1]}: a.rs 10:00, b.rs 12:00, c.rs 11:00 (UTC) set and checked")
    return 0


if __name__ == "__main__":
    sys.exit(main())
