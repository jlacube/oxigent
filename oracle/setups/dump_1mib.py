"""Setup hook of C001-TS-04506 (C001-T-107): writes "dump.txt", 1 048 576 bytes of text, on the
fresh copy and checks its size, so no 1 MiB file is committed.

Usage: python dump_1mib.py <side> <copy>
"""

import pathlib
import sys

SIZE = 1_048_576


def main() -> int:
    path = pathlib.Path(sys.argv[2]) / "dump.txt"
    line = b"line of dump text with several plain words to read 0123456789\n"
    data = (line * (SIZE // len(line) + 1))[:SIZE - 1] + b"\n"
    path.write_bytes(data)
    if path.stat().st_size != SIZE:
        print(f"error: dump.txt has {path.stat().st_size} bytes", file=sys.stderr)
        return 1
    print(f"{sys.argv[1]}: dump.txt written, {SIZE} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
