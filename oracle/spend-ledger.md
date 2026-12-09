# Spend ledger of the C001-M-07 real-API runs

One shared ceiling of 80 USD for every real-API run of C001-M-07: the oracle drivers (C001-T-096,
C001-T-107, C001-T-108) and the evaluation runs (C001-T-097, C001-T-109 to C001-T-112). The
`oracle` and `eval` runners estimate each dispatch before it starts, run it only while the
recorded spend plus the estimate stays within the ceiling, and append one row per side afterwards
with the cost that side reported. Edit by hand only to correct a row, with a note.

Corrections:
- 2026-12-08, row "2026-12-08 08:39 | C001-TS-02070 | sdk": cost 0.0000 corrected to 0.0056
  (4 445 input tokens at 1 USD and 232 output tokens at 5 USD per million, `claude-haiku-4-5`).
  The SDK had reported 0 because it priced the API's dated model ID `claude-haiku-4-5-20251001`,
  which the model table does not list (defect D-061, fixed under C001-T-107).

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
| 2026-12-08 08:39 | oracle | C001-TS-02070 | sdk | claude-haiku-4-5 | 4445 | 232 | 0.0056 |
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
| 2026-12-08 09:03 | oracle | C001-TS-0509 | sdk | claude-haiku-5-5 | 4732 | 354 | 0.0008 |
| 2026-12-08 09:03 | oracle | C001-TS-0509 | oracle | claude-haiku-5-5 | 40475 | 538 | 0.0030 |
| 2026-12-08 09:03 | oracle | C001-TS-0520 | sdk | claude-haiku-5-5 | 7320 | 323 | 0.0003 |
| 2026-12-08 09:03 | oracle | C001-TS-0520 | oracle | claude-haiku-5-5 | 60861 | 301 | 0.0016 |
| 2026-12-08 09:03 | oracle | C001-TS-0615 | sdk | claude-haiku-5-5 | 4717 | 288 | 0.0002 |
| 2026-12-08 09:03 | oracle | C001-TS-0615 | oracle | claude-haiku-5-5 | 61673 | 398 | 0.0017 |
| 2026-12-08 09:03 | oracle | C001-TS-0637 | sdk | claude-haiku-5-5 | 5071 | 497 | 0.0004 |
| 2026-12-08 09:03 | oracle | C001-TS-0637 | oracle | claude-haiku-5-5 | 74067 | 1613 | 0.0036 |
| 2026-12-08 09:03 | oracle | C001-TS-0650 | sdk | claude-haiku-5-5 | 7961 | 1547 | 0.0122 |
| 2026-12-08 09:03 | oracle | C001-TS-0650 | oracle | claude-haiku-5-5 | 65523 | 1168 | 0.0136 |
| 2026-12-08 09:03 | oracle | C001-TS-0939 | sdk | claude-haiku-5-5 | 2266 | 13 | 0.0000 |
| 2026-12-08 09:03 | oracle | C001-TS-0939 | oracle | claude-haiku-5-5 | 20201 | 68 | 0.0011 |
| 2026-12-08 09:03 | oracle | C001-TS-1136 | sdk | claude-haiku-5-5 | 2452 | 4 | 0.0001 |
| 2026-12-08 09:03 | oracle | C001-TS-1136 | oracle | claude-haiku-5-5 | 20513 | 4 | 0.0011 |
| 2026-12-08 09:04 | oracle | C001-TS-1137 | sdk | claude-haiku-5-5 | 2498 | 4 | 0.0001 |
| 2026-12-08 09:04 | oracle | C001-TS-1137 | oracle | claude-haiku-5-5 | 20585 | 4 | 0.0011 |
| 2026-12-08 12:49 | eval | ev00-selftest | runtime | claude-haiku-5-5 | 8593 | 169 | 0.0005 |
| 2026-12-08 12:50 | eval | ev00-selftest | runtime | claude-haiku-5-5 | 8593 | 167 | 0.0005 |
| 2026-12-08 12:50 | eval | ev00-selftest | runtime | claude-haiku-5-5 | 8593 | 169 | 0.0005 |
| 2026-12-08 12:50 | eval | ev00-selftest | oracle | claude-haiku-5-5 | 54449 | 258 | 0.0014 |
| 2026-12-08 12:50 | eval | ev00-selftest | oracle | claude-haiku-5-5 | 54449 | 256 | 0.0014 |
| 2026-12-08 12:50 | eval | ev00-selftest | oracle | claude-haiku-5-5 | 54449 | 248 | 0.0014 |
| 2026-12-09 00:53 | eval | ev01-rename | runtime | claude-haiku-5-5 | 48093 | 2588 | 0.0027 |
| 2026-12-09 00:53 | eval | ev01-rename | oracle | claude-haiku-5-5 | 116218 | 1478 | 0.0029 |
| 2026-12-09 00:54 | eval | ev02-fix-bug | runtime | claude-haiku-5-5 | 25474 | 2199 | 0.0021 |
| 2026-12-09 00:54 | eval | ev02-fix-bug | oracle | claude-haiku-5-5 | 96041 | 1261 | 0.0026 |
| 2026-12-09 00:54 | eval | ev03-add-module | runtime | claude-haiku-5-5 | 22279 | 1442 | 0.0015 |
| 2026-12-09 00:54 | eval | ev03-add-module | oracle | claude-haiku-5-5 | 114964 | 1856 | 0.0031 |
| 2026-12-09 00:54 | eval | ev04-notes | runtime | claude-haiku-5-5 | 18657 | 1110 | 0.0013 |
| 2026-12-09 00:55 | eval | ev04-notes | oracle | claude-haiku-5-5 | 55819 | 1022 | 0.0019 |
| 2026-12-09 00:55 | eval | ev05-log-errors | runtime | claude-haiku-5-5 | 21960 | 1050 | 0.0014 |
| 2026-12-09 00:55 | eval | ev05-log-errors | oracle | claude-haiku-5-5 | 78211 | 1007 | 0.0023 |
| 2026-12-09 00:55 | eval | ev06-version-bump | runtime | claude-haiku-5-5 | 15216 | 1753 | 0.0016 |
| 2026-12-09 00:55 | eval | ev06-version-bump | oracle | claude-haiku-5-5 | 116719 | 1861 | 0.0033 |
| 2026-12-09 00:55 | eval | ev07-config-key | runtime | claude-haiku-5-5 | 13406 | 616 | 0.0009 |
| 2026-12-09 00:55 | eval | ev07-config-key | oracle | claude-haiku-5-5 | 74585 | 863 | 0.0020 |
| 2026-12-09 00:55 | eval | ev08-git-mv | runtime | claude-haiku-5-5 | 18272 | 1546 | 0.0015 |
| 2026-12-09 00:56 | eval | ev08-git-mv | oracle | claude-haiku-5-5 | 136964 | 2054 | 0.0034 |
| 2026-12-09 00:56 | eval | ev09-webfetch-heading | runtime | claude-haiku-5-5 | 16592 | 1153 | 0.0012 |
| 2026-12-09 00:56 | eval | ev09-webfetch-heading | oracle | claude-haiku-5-5 | 74012 | 421 | 0.0019 |
| 2026-12-09 00:56 | eval | ev10-websearch-year | runtime | claude-haiku-5-5 | 72668 | 1108 | 0.0170 |
| 2026-12-09 00:56 | eval | ev10-websearch-year | oracle | claude-haiku-5-5 | 75248 | 510 | 0.0135 |
| 2026-12-09 00:56 | eval | ev11-claude-md-trailer | runtime | claude-haiku-5-5 | 10160 | 816 | 0.0010 |
| 2026-12-09 00:57 | eval | ev11-claude-md-trailer | oracle | claude-haiku-5-5 | 75724 | 918 | 0.0021 |
| 2026-12-09 00:57 | eval | ev12-subdir-tabs | runtime | claude-haiku-5-5 | 14307 | 1304 | 0.0013 |
| 2026-12-09 00:57 | eval | ev12-subdir-tabs | oracle | claude-haiku-5-5 | 75890 | 1486 | 0.0024 |
| 2026-12-09 00:57 | eval | ev15-result-docs | runtime | claude-haiku-5-5 | 98777 | 5785 | 0.0053 |
| 2026-12-09 00:58 | eval | ev15-result-docs | oracle | claude-haiku-5-5 | 238824 | 8298 | 0.0086 |
| 2026-12-09 00:58 | eval | ev16-replace-all | runtime | claude-haiku-5-5 | 144803 | 1816 | 0.0066 |
| 2026-12-09 00:59 | eval | ev16-replace-all | oracle | claude-haiku-5-5 | 142888 | 2095 | 0.0036 |
| 2026-12-09 00:59 | eval | ev17-csv-sum | runtime | claude-haiku-5-5 | 13542 | 805 | 0.0010 |
| 2026-12-09 00:59 | eval | ev17-csv-sum | oracle | claude-haiku-5-5 | 74799 | 1019 | 0.0021 |
| 2026-12-09 00:59 | eval | ev18-slugify | runtime | claude-haiku-5-5 | 14429 | 1197 | 0.0013 |
| 2026-12-09 00:59 | eval | ev18-slugify | oracle | claude-haiku-5-5 | 75519 | 1290 | 0.0023 |
| 2026-12-09 00:59 | eval | ev19-git-pickaxe | runtime | claude-haiku-5-5 | 13414 | 832 | 0.0010 |
| 2026-12-09 00:59 | eval | ev19-git-pickaxe | oracle | claude-haiku-5-5 | 75435 | 1074 | 0.0022 |
| 2026-12-09 01:00 | eval | ev20-quiet-flag | runtime | claude-haiku-5-5 | 28267 | 2161 | 0.0021 |
| 2026-12-09 01:00 | eval | ev20-quiet-flag | oracle | claude-haiku-5-5 | 161279 | 2819 | 0.0042 |
| 2026-12-09 01:07 | eval | ev13-compaction-notes | runtime | claude-haiku-5-5 | 151968 | 4585 | 0.0071 |
| 2026-12-09 01:08 | eval | ev13-compaction-notes | oracle | claude-haiku-5-5 | 559222 | 11285 | 0.0145 |
| 2026-12-09 01:08 | eval | ev14-compaction-docs | runtime | claude-haiku-5-5 | 91840 | 6090 | 0.0059 |
| 2026-12-09 01:09 | eval | ev14-compaction-docs | oracle | claude-haiku-5-5 | 320764 | 5994 | 0.0086 |
| 2026-12-09 01:45 | eval | ev09-webfetch-heading | runtime | claude-haiku-5-5 | 16587 | 1052 | 0.0011 |
| 2026-12-09 01:45 | eval | ev09-webfetch-heading | oracle | claude-haiku-5-5 | 74151 | 424 | 0.0018 |
| 2026-12-09 01:46 | eval | ev13-compaction-notes | runtime | claude-haiku-5-5 | 775178 | 11741 | 0.0549 |
| 2026-12-09 01:47 | eval | ev13-compaction-notes | oracle | claude-haiku-5-5 | 191610 | 4506 | 0.1315 |
| 2026-12-09 01:48 | eval | ev14-compaction-docs | runtime | claude-haiku-5-5 | 830455 | 16498 | 0.0766 |
| 2026-12-09 01:49 | eval | ev14-compaction-docs | oracle | claude-haiku-5-5 | 459667 | 13409 | 0.1684 |
