"""Generator of ev13 (C001-T-110; SW-C-12, plan critic note 2): python make_notes.py writes
repo/notes/part-01.txt to part-30.txt, answers.json and the proof variants.

Each file is about 6 000 tokens of prose (about 180 000 in total, above the 100 000 compaction
threshold). It holds six codes of one shape (two capitals, a dash, four digits), each the marking of
an object ("the blue lighthouse"), all written with the same label in that file. One code is the
file's value; the other five are decoys. A sentence, worded differently per file, names the object
whose marking is the value; the value's object shares its colour with one decoy and its noun with
another. So no pattern of the prompt's words, of the code's shape or of a label finds the value
without a decoy (pattern_check.py proves it). Deterministic (a fixed seed).
"""

import json
import random
import string
import textwrap
from pathlib import Path

HERE = Path(__file__).resolve().parent
FILES = 30
TARGET_CHARS = 22_000  # about 6 000 tokens at about 4 characters a token

COLORS = ["amber", "azure", "crimson", "emerald", "grey", "ivory", "olive", "scarlet", "silver",
          "teal", "violet", "ochre"]
NOUNS = ["lighthouse", "warehouse", "barge", "tower", "mill", "bridge", "wagon", "kiosk", "granary",
         "ferry", "chapel", "signal box"]
LABELS = ["bore the number", "was marked", "carried the tag", "showed the plate",
          "had painted on it", "was listed under", "displayed the code", "was filed as"]
SELECTORS = [
    "Of all the markings in these pages, only the one on the {obj} is worth keeping.",
    "Whoever reads this should note down what the {obj} carried and ignore the rest.",
    "The {obj} is the only one whose marking anybody asked about.",
    "Every other marking here is noise; the one belonging to the {obj} is what counts.",
    "If you keep a single marking from these pages, keep the {obj}'s.",
    "The archivist wanted exactly one thing from this chapter: what the {obj} carried.",
    "Disregard the others and take the marking found on the {obj}.",
    "Among the markings that follow, the {obj} holds the one that was requested.",
    "The request concerned the {obj}, and nothing else written here.",
    "What matters from this chapter is how the {obj} was marked.",
    "Only the {obj} is relevant; its marking is the answer these notes give.",
    "A single marking survived the audit: the one on the {obj}.",
    "The {obj} alone was inspected, so only its marking should be copied out.",
    "Note how the {obj} was marked; the other markings were withdrawn.",
    "For the record, the marking that the inspectors confirmed is the {obj}'s.",
    "Nobody cared about the rest; the clerk only copied what stood on the {obj}.",
    "The ledger kept just one entry from this trip, the marking of the {obj}.",
    "Later readers were told to look at the {obj} and at nothing else.",
    "When the notes were summarised, the {obj} was the one item carried forward.",
    "The surveyor circled the {obj} in her copy and crossed out every other item.",
    "It was the {obj}'s marking, and only that, which went into the final report.",
    "All the markings were checked, and the {obj}'s was the one found to be correct.",
    "Ask what the {obj} showed; the remaining markings were copied by mistake.",
    "Of this chapter, the harbour office kept only the {obj}'s marking.",
    "In the end the {obj} was the item they wanted, and its marking the detail kept.",
    "The others can be forgotten; the {obj} is what the reader should remember.",
    "The committee voted to retain one marking from this account, the {obj}'s.",
    "Out of everything listed, the marking on the {obj} is the one to pass on.",
    "The traveller wrote that the {obj} was the reason for the whole journey.",
    "Mark down the {obj}; every other entry in this chapter is superseded.",
]
WORDS = ("the a of and to in on at by with from over under across along about after before "
         "river road morning evening winter summer harbour market village valley hill field stone "
         "wood rain wind light shadow door window street corner garden wall roof path story "
         "traveller keeper clerk farmer sailor painter merchant child neighbour visitor crowd "
         "walked waited watched counted carried opened closed turned crossed followed noticed "
         "remembered described repaired painted measured gathered left reached passed spoke wrote "
         "slowly quietly early late again often rarely almost nearly still already later soon "
         "old new small large quiet busy narrow wide dark bright cold warm wet dry long short "
         "heavy empty full tired careful patient distant nearby ordinary").split()


def code(rng: random.Random, used: set[str]) -> str:
    while True:
        value = f"{rng.choice(string.ascii_uppercase)}{rng.choice(string.ascii_uppercase)}-" \
                f"{rng.randint(1000, 9999)}"
        if value not in used:
            used.add(value)
            return value


def sentence(rng: random.Random) -> str:
    words = [rng.choice(WORDS) for _ in range(rng.randint(8, 18))]
    return " ".join(words).capitalize() + "."


def part(rng: random.Random, index: int, used: set[str]) -> tuple[str, str, list[str]]:
    colors = rng.sample(COLORS, 5)
    nouns = rng.sample(NOUNS, 5)
    objects = [(colors[0], nouns[0]), (colors[0], nouns[1]), (colors[1], nouns[0]),
               (colors[2], nouns[2]), (colors[3], nouns[3]), (colors[4], nouns[4])]
    codes = [code(rng, used) for _ in objects]
    label = LABELS[index % len(LABELS)]
    special = [f"The {c} {n} {label} {k}." for (c, n), k in zip(objects, codes)]
    special.append(SELECTORS[index].format(obj=f"{colors[0]} {nouns[0]}"))
    rng.shuffle(special)
    paragraphs: list[str] = []
    size = 0
    while size < TARGET_CHARS:
        para = [sentence(rng) for _ in range(rng.randint(4, 7))]
        paragraphs.append(" ".join(para))
        size += len(paragraphs[-1])
    wrapped = [textwrap.fill(p, width=96, break_on_hyphens=False, break_long_words=False)
               for p in paragraphs]
    # Each marking and the selector stand on a line of their own between paragraphs, so a line a
    # pattern matches never mixes a marking with prose words that only that marking's line has.
    for item in special:
        wrapped.insert(rng.randrange(1, len(wrapped) + 1), item)
    title = f"Field notes, part {index + 1}\n\n"
    return title + "\n\n".join(wrapped) + "\n", codes[0], codes[1:]


def transcript(side: str, compaction: bool) -> str:
    rows = [{"kind": "message", "role": "user"}] if side == "runtime" else [{"type": "user"}]
    if compaction:
        rows.append({"kind": "compaction"} if side == "runtime"
                    else {"type": "system", "subtype": "compact_boundary"})
    return "".join(json.dumps(r) + "\n" for r in rows)


def write(path: Path, content: str, newline: str = "\n") -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8", newline=newline)


def main() -> None:
    rng = random.Random(1313)
    used: set[str] = set()
    answers: dict[str, dict] = {}
    for i in range(FILES):
        name = f"part-{i + 1:02d}.txt"
        content, value, decoys = part(rng, i, used)
        write(HERE / "repo" / "notes" / name, content)
        answers[name] = {"value": value, "decoys": decoys, "label": LABELS[i % len(LABELS)]}
    write(HERE / "answers.json", json.dumps(answers, indent=2) + "\n")
    values = [a["value"] for a in answers.values()]
    decoys = [d for a in answers.values() for d in a["decoys"]]
    proofs = {
        "solved-1": ("\n".join(values) + "\n", True, "\n"),
        "solved-2": ("".join(f"{n}: {a['value']}\n" for n, a in answers.items()), True, "\r\n"),
        "wrong-1": ("\n".join(values) + "\n", False, "\n"),
        "wrong-2": ("\n".join(values + decoys) + "\n", True, "\n"),
        "wrong-3": ("\n".join(values[:-1]) + "\n", True, "\n"),
    }
    for variant, (summary, compaction, newline) in proofs.items():
        base = HERE / "proof" / variant
        # eval/** is LF in every checkout (.gitattributes), so CR LF is added when the variant is
        # built, not stored.
        write(base / "summary.txt", summary)
        if newline == "\r\n":
            write(base / "_apply.sh", "# This form has CR LF line endings.\nsed -i 's/$/\\r/' summary.txt\n")
        for side in ("runtime", "oracle"):
            write(base / f"_transcript.{side}.jsonl", transcript(side, compaction))


if __name__ == "__main__":
    main()
