# Spend ledger of the C001-M-07 real-API runs

One shared ceiling of 80 USD for every real-API run of C001-M-07: the oracle drivers (C001-T-096,
C001-T-107, C001-T-108) and the evaluation runs (C001-T-097, C001-T-109 to C001-T-112). The
`oracle` and `eval` runners estimate each dispatch before it starts, run it only while the
recorded spend plus the estimate stays within the ceiling, and append one row per side afterwards
with the cost that side reported. Edit by hand only to correct a row, with a note.

| Date (UTC) | Runner | Scenario | Side | Model | Input tokens | Output tokens | Cost (USD) |
|---|---|---|---|---|---|---|---|
