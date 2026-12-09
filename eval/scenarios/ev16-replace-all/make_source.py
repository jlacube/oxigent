"""Generator of ev16's large source file (C001-T-110): python make_source.py writes repo/src/lib.rs.

14 client modules, each with its own `const MAX_RETRIES: u32 = 3;` and code that uses it, padded
with ordinary functions so the file is large (about 2 000 lines). Deterministic.
"""

from pathlib import Path

SERVICES = ["billing", "catalog", "checkout", "inventory", "invoices", "ledger", "mailer",
            "orders", "payments", "profiles", "reports", "search", "shipping", "tickets"]


def module(name: str) -> str:
    helpers = "\n".join(
        f"""    /// Step {i} of the {name} pipeline: doubles and offsets its input.
    pub fn step_{i}(value: u64) -> u64 {{
        value.wrapping_mul(2).wrapping_add({i})
    }}
""" for i in range(1, 21))
    return f"""/// The {name} client.
pub mod {name} {{
    /// How many times a failed {name} call is retried.
    pub const MAX_RETRIES: u32 = 3;

    /// Calls `op` until it succeeds or the retries run out; returns the attempts used.
    pub fn with_retries(mut op: impl FnMut(u32) -> bool) -> Option<u32> {{
        for attempt in 0..=MAX_RETRIES {{
            if op(attempt) {{
                return Some(attempt + 1);
            }}
        }}
        None
    }}

    /// The delay before retry `n`, in milliseconds.
    pub fn backoff_ms(n: u32) -> u64 {{
        if n > MAX_RETRIES {{
            return 0;
        }}
        100 * 2u64.pow(n)
    }}

{helpers}}}
"""


def main() -> None:
    out = Path(__file__).resolve().parent / "repo" / "src" / "lib.rs"
    out.parent.mkdir(parents=True, exist_ok=True)
    body = "//! The service clients, one module per service.\n\n" + "\n".join(module(s) for s in SERVICES)
    out.write_text(body, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
