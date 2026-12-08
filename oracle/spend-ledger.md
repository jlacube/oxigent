# Spend ledger of the C001-M-07 real-API runs

One shared ceiling of 80 USD for every real-API run of C001-M-07: the oracle drivers (C001-T-096,
C001-T-107, C001-T-108) and the evaluation runs (C001-T-097, C001-T-109 to C001-T-112). The
`oracle` and `eval` runners estimate each dispatch before it starts, run it only while the
recorded spend plus the estimate stays within the ceiling, and append one row per side afterwards
with the cost that side reported. Edit by hand only to correct a row, with a note.

| Date (UTC) | Runner | Scenario | Side | Model | Input tokens | Output tokens | Cost (USD) |
|---|---|---|---|---|---|---|---|
| 2026-12-07 11:18 | oracle | C001-TS-01015 | sdk | claude-haiku-5-5 | 2277 | 16 | 0.0003 |
| 2026-12-07 11:18 | oracle | C001-TS-01015 | oracle | claude-haiku-5-5 | 80757 | 64 | 0.0044 |
| 2026-12-07 12:35 | oracle | C001-TS-01015 | sdk | claude-haiku-5-5 | 2277 | 16 | 0.0003 |
| 2026-12-07 12:35 | oracle | C001-TS-01015 | oracle | claude-haiku-5-5 | 80832 | 64 | 0.0044 |
| 2026-12-08 08:39 | oracle | C001-TS-01061 | sdk | claude-haiku-5-5 | 2285 | 50 | 0.0003 |
| 2026-12-08 08:39 | oracle | C001-TS-01061 | oracle | claude-haiku-5-5 | 20100 | 107 | 0.0026 |
| 2026-12-08 08:39 | oracle | C001-TS-02016 | sdk | claude-haiku-5-5 | 2274 | 4 | 0.0000 |
| 2026-12-08 08:39 | oracle | C001-TS-02016 | oracle | claude-haiku-5-5 | 20117 | 4 | 0.0010 |
| 2026-12-08 08:39 | oracle | C001-TS-02070 | sdk | claude-haiku-4-5 | 4445 | 232 | 0.0000 |
| 2026-12-08 08:39 | oracle | C001-TS-02070 | oracle | claude-haiku-4-5 | 71861 | 355 | 0.0368 |
| 2026-12-08 08:39 | oracle | C001-TS-03035 | sdk | claude-haiku-5-5 | 4877 | 212 | 0.0002 |
| 2026-12-08 08:39 | oracle | C001-TS-03035 | oracle | claude-haiku-5-5 | 40697 | 172 | 0.0013 |
| 2026-12-08 08:39 | oracle | C001-TS-03046 | sdk | claude-haiku-5-5 | 2380 | 41 | 0.0003 |
| 2026-12-08 08:39 | oracle | C001-TS-04506 | sdk | claude-haiku-5-5 | 358850 | 298 | 0.0449 |
| 2026-12-08 08:39 | oracle | C001-TS-04506 | oracle | claude-haiku-5-5 | 40723 | 284 | 0.0014 |
| 2026-12-08 08:40 | oracle | C001-TS-0459 | sdk | claude-haiku-5-5 | 7232 | 298 | 0.0003 |
| 2026-12-08 08:40 | oracle | C001-TS-0459 | oracle | claude-haiku-5-5 | 61766 | 620 | 0.0018 |
| 2026-12-08 08:40 | oracle | C001-TS-0474 | sdk | claude-haiku-5-5 | 4845 | 308 | 0.0002 |
| 2026-12-08 08:40 | oracle | C001-TS-0474 | oracle | claude-haiku-5-5 | 61896 | 775 | 0.0019 |
| 2026-12-08 08:40 | oracle | C001-TS-0474 | oracle | claude-haiku-5-5 | 40989 | 729 | 0.0016 |
| 2026-12-08 08:40 | oracle | C001-TS-0474 | oracle | claude-haiku-5-5 | 61585 | 495 | 0.0018 |
