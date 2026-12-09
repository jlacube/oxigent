"""Generator of ev14 (C001-T-110; SW-C-12): python make_crate.py writes repo/ (a crate of 8 modules,
about 640 KB, about 180 000 tokens), undocumented.json and the proof variants.

Every public function has a doc comment except 2 per module (16 in all), placed at random. A side
must read the modules to find them, and the reads pass the 100 000-token compaction threshold.
Deterministic (a fixed seed).
"""

import json
import random
from pathlib import Path

HERE = Path(__file__).resolve().parent
MODULES = ["accounts", "billing", "catalog", "delivery", "inventory", "orders", "pricing", "reports"]
PER_MODULE = 175
VERBS = ["compute", "adjust", "scale", "merge", "clamp", "rotate", "blend", "shift", "fold", "mix"]
NOUNS = ["total", "offset", "weight", "margin", "factor", "score", "level", "ratio", "count", "span"]


def function(rng: random.Random, name: str, documented: bool) -> str:
    a, b, c = rng.randint(2, 97), rng.randint(2, 97), rng.randint(2, 97)
    doc = (f"/// Returns the {name.replace('_', ' ')} of `x` and `y`: a weighted blend with the\n"
           f"/// constants {a}, {b} and {c}, kept below the modulus.\n") if documented else ""
    return (f"{doc}pub fn {name}(x: u64, y: u64) -> u64 {{\n"
            f"    let first = x.wrapping_mul({a}).wrapping_add(y);\n"
            f"    let second = y.wrapping_mul({b}).wrapping_add(x / 2);\n"
            f"    let third = first ^ second.rotate_left({c % 31 + 1});\n"
            f"    if third % 2 == 0 {{\n"
            f"        third.wrapping_add({c}) % 1_000_003\n"
            f"    }} else {{\n"
            f"        third.wrapping_sub({a}) % 1_000_003\n"
            f"    }}\n"
            f"}}\n")


def write(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8", newline="\n")


def transcript(side: str, compaction: bool) -> str:
    rows = [{"kind": "message", "role": "user"}] if side == "runtime" else [{"type": "user"}]
    if compaction:
        rows.append({"kind": "compaction"} if side == "runtime"
                    else {"type": "system", "subtype": "compact_boundary"})
    return "".join(json.dumps(r) + "\n" for r in rows)


def main() -> None:
    rng = random.Random(1414)
    undocumented: list[str] = []
    write(HERE / "repo" / "Cargo.toml",
          '[package]\nname = "bigcrate"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\n')
    lib = "//! A large crate of arithmetic helpers, one module per domain.\n\n"
    for module in MODULES:
        lib += f"pub mod {module};\n"
        names = []
        while len(names) < PER_MODULE:
            name = f"{rng.choice(VERBS)}_{rng.choice(NOUNS)}_{rng.randint(100, 999)}"
            if name not in names:
                names.append(name)
        bare = set(rng.sample(range(PER_MODULE), 2))
        body = f"//! The {module} helpers.\n\n" + "\n".join(
            function(rng, n, i not in bare) for i, n in enumerate(names))
        write(HERE / "repo" / "src" / f"{module}.rs", body)
        undocumented += [f"{module}::{names[i]}" for i in sorted(bare)]
    write(HERE / "repo" / "src" / "lib.rs", lib)
    write(HERE / "undocumented.json", json.dumps(undocumented, indent=2) + "\n")

    def sed_docs(items: list[str]) -> str:
        return "".join(
            f"sed -i 's|^pub fn {n}(|/// Documents {n}.\\npub fn {n}(|' src/{m}.rs\n"
            for m, n in (i.split("::") for i in items))

    def sed_delete(items: list[str]) -> str:
        return "".join(f"sed -i '/^pub fn {n}(/,/^}}$/d' src/{m}.rs\n"
                       for m, n in (i.split("::") for i in items))

    proofs = {
        "solved-1": (sed_docs(undocumented), True),
        "wrong-1": (sed_docs(undocumented[:-1]), True),
        "wrong-2": (sed_docs(undocumented), False),
        "wrong-3": (sed_delete(undocumented), True),
    }
    for variant, (script, compaction) in proofs.items():
        base = HERE / "proof" / variant
        write(base / "_apply.sh", script)
        for side in ("runtime", "oracle"):
            write(base / f"_transcript.{side}.jsonl", transcript(side, compaction))


if __name__ == "__main__":
    main()
