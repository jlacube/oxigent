---
id: "C001-PLAN-WBS"
artifact: plan/work-breakdown
change: "CHG-001"
phase: 20-plan
status: draft
---
# CHG-001 — Work breakdown

Estimates: S ≤ ½ day, M ≤ 1 day, L ≤ 2 days. Edges point from a dependency to its dependent. One
implementer builds the milestones strictly in sequence (Q-staffing-01); the graph and the critical
path below are a dependency view, not a schedule.

```mermaid
flowchart TB
  subgraph C001_M_01["C001-M-01 Foundation"]
    C001_T_001["T-001 Workspace skeleton (M)"]
    C001_T_002["T-002 Pull-request CI pipeline (L)"]
    C001_T_102["T-102 nfr, bench, scheduled jobs (M)"]
    C001_T_003["T-003 Dependency verification (L)"]
    C001_T_004["T-004 brush-parser spike (M)"]
    C001_T_005["T-005 htmd gate (S)"]
    C001_T_103["T-103 PTY backend spike (M)"]
    C001_T_100["T-100 Spec revision (L)"]
    C001_T_006["T-006 Protocol messages (L)"]
    C001_T_007["T-007 Protocol values (M)"]
    C001_T_008["T-008 Schema harness (M)"]
  end
  subgraph C001_M_02["C001-M-02 Model client and agent loop"]
    C001_T_009["T-009 Model seam and mock (M)"]
    C001_T_010["T-010 Model table (S)"]
    C001_T_011["T-011 Connection seam, TLS, proxy (L)"]
    C001_T_012["T-012 Mock Messages API (M)"]
    C001_T_013["T-013 HTTPS transport and SSE (L)"]
    C001_T_014["T-014 Request assembly (M)"]
    C001_T_015["T-015 Retry loop (L)"]
    C001_T_016["T-016 Usage and cost (M)"]
    C001_T_017["T-017 Credential precedence (M)"]
    C001_T_018["T-018 Errors and diagnostics (M)"]
    C001_T_019["T-019 Session task and stream (L)"]
    C001_T_020["T-020 Tool trait and schemas (M)"]
    C001_T_021["T-021 Test tools and hooks (S)"]
    C001_T_022["T-022 Tool dispatch (L)"]
    C001_T_023["T-023 Turn loop (L)"]
    C001_T_024["T-024 Partial messages (M)"]
    C001_T_025["T-025 Fallback models (M)"]
    C001_T_026["T-026 Context account (M)"]
    C001_T_027["T-027 Facade (L)"]
    C001_T_028["T-028 Client pending inputs (L)"]
    C001_T_029["T-029 Turn and budget limits (L)"]
    C001_T_030["T-030 Interrupt, cancel, drop (L)"]
    C001_T_104["T-104 Early NFR-001 benchmark (S)"]
    C001_T_105["T-105 Real-API smoke test (S)"]
    C001_T_113["T-113 Tool-call and dispatch scenarios (L)"]
    C001_T_114["T-114 Facade option and credential scenarios (M)"]
    C001_T_115["T-115 Start-check and HTTP-client scenarios (L)"]
    C001_T_116["T-116 Request-shape and custom-tool scenarios (L)"]
    C001_T_117["T-117 Retry and diagnostics scenarios (L)"]
    C001_T_118["T-118 Usage, cost and fallback scenarios (L)"]
  end
  subgraph C001_M_03["C001-M-03 Permissions, settings and trust"]
    C001_T_031["T-031 Storage directory (M)"]
    C001_T_032["T-032 Settings sources (S)"]
    C001_T_033["T-033 Settings validation (S)"]
    C001_T_034["T-034 Settings merge and env (M)"]
    C001_T_035["T-035 Workspace trust (L)"]
    C001_T_036["T-036 Sensitive keys (L)"]
    C001_T_037["T-037 Rule grammar (M)"]
    C001_T_038["T-038 Path patterns, case rule (L)"]
    C001_T_039["T-039 Bash analysis adapter (L)"]
    C001_T_040["T-040 Read-only commands (M)"]
    C001_T_041["T-041 Working dirs, protected paths (M)"]
    C001_T_042["T-042 Permission modes (M)"]
    C001_T_043["T-043 Decision order (L)"]
    C001_T_044["T-044 Web-tool rules (M)"]
    C001_T_045["T-045 Permission callback (L)"]
    C001_T_046["T-046 Permission updates (L)"]
    C001_T_047["T-047 Turn-start reload (M)"]
    C001_T_119["T-119 Permission scenarios: rules, paths (L)"]
    C001_T_120["T-120 Permission scenarios: Bash, directories (L)"]
    C001_T_121["T-121 Permission scenarios: modes (L)"]
  end
  subgraph C001_M_04["C001-M-04 Built-in tools"]
    C001_T_048["T-048 Shell location (L)"]
    C001_T_049["T-049 Process-tree termination (L)"]
    C001_T_050["T-050 Key helper (L)"]
    C001_T_051["T-051 Bash run, timeouts, output (L)"]
    C001_T_053["T-053 Bash environment (L)"]
    C001_T_052["T-052 Bash shell state (L)"]
    C001_T_122["T-122 Bash start-directory check (M)"]
    C001_T_054["T-054 Spill files and images (M)"]
    C001_T_055["T-055 Read tool (L)"]
    C001_T_056["T-056 Read size limits (L)"]
    C001_T_057["T-057 Write tool (L)"]
    C001_T_058["T-058 Edit tool (L)"]
    C001_T_059["T-059 Glob tool (M)"]
    C001_T_060["T-060 Grep search core (L)"]
    C001_T_061["T-061 Grep output modes (M)"]
    C001_T_062["T-062 WebFetch host checks, pinning (L)"]
    C001_T_063["T-063 WebFetch redirects, proxy (M)"]
    C001_T_064["T-064 WebFetch tool (L)"]
    C001_T_123["T-123 WebFetch body cap, decoding, coding (L)"]
    C001_T_065["T-065 WebSearch tool (M)"]
    C001_T_066["T-066 Built-in tool set (M)"]
  end
  subgraph C001_M_05["C001-M-05 Sessions, compaction and prompts"]
    C001_T_067["T-067 Transcripts (L)"]
    C001_T_068["T-068 Lookup and locks (M)"]
    C001_T_069["T-069 Resume (L)"]
    C001_T_070["T-070 Fork (S)"]
    C001_T_071["T-071 Persistence off (M)"]
    C001_T_072["T-072 System prompt (M)"]
    C001_T_073["T-073 Project context (L)"]
    C001_T_074["T-074 Compaction (L)"]
    C001_T_075["T-075 Post-compaction rebuild (L)"]
    C001_T_076["T-076 Compaction failure bounds (M)"]
    C001_T_124["T-124 Threshold and project-context scenarios (L)"]
  end
  subgraph C001_M_06["C001-M-06 CLI app"]
    C001_T_077["T-077 PTY CLI harness (M)"]
    C001_T_078["T-078 Argument parsing (L)"]
    C001_T_079["T-079 Single-turn run (L)"]
    C001_T_080["T-080 Piped input (S)"]
    C001_T_081["T-081 json and JSON-lines (L)"]
    C001_T_082["T-082 Stderr escaping (S)"]
    C001_T_083["T-083 Terminal module (M)"]
    C001_T_084["T-084 Line conversation (L)"]
    C001_T_085["T-085 Permission prompts (L)"]
    C001_T_106["T-106 Approval prompts end to end (M)"]
    C001_T_086["T-086 Trust prompts (L)"]
    C001_T_087["T-087 Session flags, exit codes (L)"]
    C001_T_088["T-088 Signals (M)"]
  end
  subgraph C001_M_07["C001-M-07 Hardening and release readiness"]
    C001_T_089["T-089 NFR-001 benchmark gate (M)"]
    C001_T_090["T-090 NFR-002 latency (M)"]
    C001_T_091["T-091 NFR-003 canary (M)"]
    C001_T_092["T-092 NFR-006 network (M)"]
    C001_T_093["T-093 NFR-007 and NFR-008 (M)"]
    C001_T_094["T-094 NFR-009 property tests (M)"]
    C001_T_095["T-095 Coverage, MSRV, semver (M)"]
    C001_T_096["T-096 Oracle harness (M)"]
    C001_T_107["T-107 Oracle drivers CAP-01 to 04 (L)"]
    C001_T_108["T-108 Oracle drivers CAP-05 to 11 (L)"]
    C001_T_097["T-097 Evaluation harness (M)"]
    C001_T_109["T-109 Eval scenarios ev01-ev10 (L)"]
    C001_T_110["T-110 Eval scenarios ev11-ev20 (L)"]
    C001_T_111["T-111 Evaluation run and report (M)"]
    C001_T_112["T-112 Prompt rework time box (L)"]
    C001_T_098["T-098 Docs and schemas (M)"]
    C001_T_099["T-099 Release reviews (M)"]
    C001_T_101["T-101 Archive change (S)"]
  end
  C001_T_001 --> C001_T_002
  C001_T_002 --> C001_T_102
  C001_T_001 --> C001_T_003
  C001_T_001 --> C001_T_004
  C001_T_001 --> C001_T_005
  C001_T_001 --> C001_T_103
  C001_T_003 --> C001_T_103
  C001_T_001 --> C001_T_006
  C001_T_006 --> C001_T_007
  C001_T_002 --> C001_T_008
  C001_T_007 --> C001_T_008
  C001_T_003 --> C001_T_100
  C001_T_004 --> C001_T_100
  C001_T_005 --> C001_T_100
  C001_T_103 --> C001_T_100
  C001_T_007 --> C001_T_009
  C001_T_001 --> C001_T_010
  C001_T_003 --> C001_T_011
  C001_T_100 --> C001_T_011
  C001_T_007 --> C001_T_012
  C001_T_011 --> C001_T_013
  C001_T_012 --> C001_T_013
  C001_T_009 --> C001_T_014
  C001_T_010 --> C001_T_014
  C001_T_013 --> C001_T_015
  C001_T_009 --> C001_T_016
  C001_T_010 --> C001_T_016
  C001_T_007 --> C001_T_017
  C001_T_007 --> C001_T_018
  C001_T_009 --> C001_T_019
  C001_T_018 --> C001_T_019
  C001_T_003 --> C001_T_020
  C001_T_007 --> C001_T_020
  C001_T_011 --> C001_T_020
  C001_T_100 --> C001_T_020
  C001_T_020 --> C001_T_021
  C001_T_019 --> C001_T_022
  C001_T_020 --> C001_T_022
  C001_T_021 --> C001_T_022
  C001_T_014 --> C001_T_023
  C001_T_019 --> C001_T_023
  C001_T_022 --> C001_T_023
  C001_T_023 --> C001_T_024
  C001_T_015 --> C001_T_025
  C001_T_023 --> C001_T_025
  C001_T_010 --> C001_T_026
  C001_T_019 --> C001_T_026
  C001_T_014 --> C001_T_027
  C001_T_015 --> C001_T_027
  C001_T_017 --> C001_T_027
  C001_T_018 --> C001_T_027
  C001_T_019 --> C001_T_027
  C001_T_023 --> C001_T_028
  C001_T_027 --> C001_T_028
  C001_T_016 --> C001_T_029
  C001_T_023 --> C001_T_029
  C001_T_025 --> C001_T_029
  C001_T_027 --> C001_T_029
  C001_T_024 --> C001_T_030
  C001_T_028 --> C001_T_030
  C001_T_023 --> C001_T_104
  C001_T_102 --> C001_T_104
  C001_T_027 --> C001_T_105
  C001_T_023 --> C001_T_113
  C001_T_027 --> C001_T_114
  C001_T_028 --> C001_T_115
  C001_T_028 --> C001_T_116
  C001_T_029 --> C001_T_117
  C001_T_029 --> C001_T_118
  C001_T_001 --> C001_T_031
  C001_T_018 --> C001_T_032
  C001_T_031 --> C001_T_032
  C001_T_045 --> C001_T_032
  C001_T_008 --> C001_T_033
  C001_T_032 --> C001_T_033
  C001_T_011 --> C001_T_034
  C001_T_033 --> C001_T_034
  C001_T_034 --> C001_T_035
  C001_T_035 --> C001_T_036
  C001_T_007 --> C001_T_037
  C001_T_003 --> C001_T_038
  C001_T_037 --> C001_T_038
  C001_T_004 --> C001_T_039
  C001_T_037 --> C001_T_039
  C001_T_100 --> C001_T_039
  C001_T_038 --> C001_T_040
  C001_T_039 --> C001_T_040
  C001_T_038 --> C001_T_041
  C001_T_002 --> C001_T_042
  C001_T_003 --> C001_T_042
  C001_T_027 --> C001_T_042
  C001_T_037 --> C001_T_042
  C001_T_022 --> C001_T_043
  C001_T_040 --> C001_T_043
  C001_T_041 --> C001_T_043
  C001_T_042 --> C001_T_043
  C001_T_043 --> C001_T_044
  C001_T_045 --> C001_T_044
  C001_T_043 --> C001_T_045
  C001_T_031 --> C001_T_046
  C001_T_034 --> C001_T_046
  C001_T_035 --> C001_T_046
  C001_T_045 --> C001_T_046
  C001_T_011 --> C001_T_047
  C001_T_036 --> C001_T_047
  C001_T_046 --> C001_T_047
  C001_T_036 --> C001_T_119
  C001_T_044 --> C001_T_119
  C001_T_046 --> C001_T_119
  C001_T_036 --> C001_T_120
  C001_T_046 --> C001_T_120
  C001_T_036 --> C001_T_121
  C001_T_046 --> C001_T_121
  C001_T_001 --> C001_T_048
  C001_T_018 --> C001_T_048
  C001_T_100 --> C001_T_048
  C001_T_003 --> C001_T_049
  C001_T_048 --> C001_T_049
  C001_T_015 --> C001_T_050
  C001_T_017 --> C001_T_050
  C001_T_034 --> C001_T_050
  C001_T_049 --> C001_T_050
  C001_T_022 --> C001_T_051
  C001_T_039 --> C001_T_051
  C001_T_043 --> C001_T_051
  C001_T_049 --> C001_T_051
  C001_T_041 --> C001_T_052
  C001_T_051 --> C001_T_052
  C001_T_053 --> C001_T_052
  C001_T_100 --> C001_T_052
  C001_T_052 --> C001_T_122
  C001_T_034 --> C001_T_053
  C001_T_051 --> C001_T_053
  C001_T_022 --> C001_T_054
  C001_T_031 --> C001_T_054
  C001_T_041 --> C001_T_054
  C001_T_022 --> C001_T_055
  C001_T_041 --> C001_T_055
  C001_T_026 --> C001_T_056
  C001_T_055 --> C001_T_056
  C001_T_055 --> C001_T_057
  C001_T_051 --> C001_T_058
  C001_T_057 --> C001_T_058
  C001_T_003 --> C001_T_059
  C001_T_022 --> C001_T_059
  C001_T_041 --> C001_T_059
  C001_T_059 --> C001_T_060
  C001_T_100 --> C001_T_060
  C001_T_060 --> C001_T_061
  C001_T_003 --> C001_T_062
  C001_T_011 --> C001_T_062
  C001_T_062 --> C001_T_063
  C001_T_005 --> C001_T_064
  C001_T_015 --> C001_T_064
  C001_T_044 --> C001_T_064
  C001_T_063 --> C001_T_064
  C001_T_100 --> C001_T_064
  C001_T_064 --> C001_T_123
  C001_T_014 --> C001_T_065
  C001_T_015 --> C001_T_065
  C001_T_016 --> C001_T_065
  C001_T_044 --> C001_T_065
  C001_T_105 --> C001_T_065
  C001_T_043 --> C001_T_066
  C001_T_051 --> C001_T_066
  C001_T_053 --> C001_T_066
  C001_T_054 --> C001_T_066
  C001_T_056 --> C001_T_066
  C001_T_058 --> C001_T_066
  C001_T_061 --> C001_T_066
  C001_T_064 --> C001_T_066
  C001_T_065 --> C001_T_066
  C001_T_123 --> C001_T_066
  C001_T_008 --> C001_T_067
  C001_T_019 --> C001_T_067
  C001_T_031 --> C001_T_067
  C001_T_027 --> C001_T_068
  C001_T_067 --> C001_T_068
  C001_T_016 --> C001_T_069
  C001_T_034 --> C001_T_069
  C001_T_042 --> C001_T_069
  C001_T_068 --> C001_T_069
  C001_T_068 --> C001_T_070
  C001_T_054 --> C001_T_071
  C001_T_067 --> C001_T_071
  C001_T_027 --> C001_T_072
  C001_T_048 --> C001_T_072
  C001_T_067 --> C001_T_072
  C001_T_034 --> C001_T_073
  C001_T_055 --> C001_T_073
  C001_T_072 --> C001_T_073
  C001_T_015 --> C001_T_074
  C001_T_026 --> C001_T_074
  C001_T_067 --> C001_T_074
  C001_T_072 --> C001_T_074
  C001_T_057 --> C001_T_075
  C001_T_073 --> C001_T_075
  C001_T_074 --> C001_T_075
  C001_T_074 --> C001_T_076
  C001_T_073 --> C001_T_124
  C001_T_074 --> C001_T_124
  C001_T_001 --> C001_T_077
  C001_T_011 --> C001_T_077
  C001_T_012 --> C001_T_077
  C001_T_103 --> C001_T_077
  C001_T_037 --> C001_T_078
  C001_T_077 --> C001_T_078
  C001_T_036 --> C001_T_079
  C001_T_066 --> C001_T_079
  C001_T_072 --> C001_T_079
  C001_T_077 --> C001_T_079
  C001_T_078 --> C001_T_079
  C001_T_079 --> C001_T_080
  C001_T_008 --> C001_T_081
  C001_T_079 --> C001_T_081
  C001_T_078 --> C001_T_082
  C001_T_003 --> C001_T_083
  C001_T_077 --> C001_T_083
  C001_T_079 --> C001_T_083
  C001_T_082 --> C001_T_083
  C001_T_100 --> C001_T_083
  C001_T_028 --> C001_T_084
  C001_T_079 --> C001_T_084
  C001_T_083 --> C001_T_084
  C001_T_045 --> C001_T_085
  C001_T_046 --> C001_T_085
  C001_T_084 --> C001_T_085
  C001_T_085 --> C001_T_106
  C001_T_035 --> C001_T_086
  C001_T_084 --> C001_T_086
  C001_T_085 --> C001_T_086
  C001_T_069 --> C001_T_087
  C001_T_079 --> C001_T_087
  C001_T_081 --> C001_T_087
  C001_T_082 --> C001_T_087
  C001_T_030 --> C001_T_088
  C001_T_049 --> C001_T_088
  C001_T_081 --> C001_T_088
  C001_T_084 --> C001_T_088
  C001_T_043 --> C001_T_089
  C001_T_047 --> C001_T_089
  C001_T_066 --> C001_T_089
  C001_T_069 --> C001_T_089
  C001_T_074 --> C001_T_089
  C001_T_102 --> C001_T_089
  C001_T_104 --> C001_T_089
  C001_T_051 --> C001_T_090
  C001_T_088 --> C001_T_090
  C001_T_102 --> C001_T_090
  C001_T_050 --> C001_T_091
  C001_T_067 --> C001_T_091
  C001_T_081 --> C001_T_091
  C001_T_050 --> C001_T_092
  C001_T_063 --> C001_T_092
  C001_T_064 --> C001_T_092
  C001_T_079 --> C001_T_092
  C001_T_035 --> C001_T_093
  C001_T_046 --> C001_T_093
  C001_T_054 --> C001_T_093
  C001_T_069 --> C001_T_093
  C001_T_102 --> C001_T_093
  C001_T_013 --> C001_T_094
  C001_T_020 --> C001_T_094
  C001_T_033 --> C001_T_094
  C001_T_039 --> C001_T_094
  C001_T_067 --> C001_T_094
  C001_T_073 --> C001_T_094
  C001_T_076 --> C001_T_095
  C001_T_088 --> C001_T_095
  C001_T_093 --> C001_T_095
  C001_T_094 --> C001_T_095
  C001_T_066 --> C001_T_096
  C001_T_076 --> C001_T_096
  C001_T_088 --> C001_T_096
  C001_T_096 --> C001_T_107
  C001_T_096 --> C001_T_108
  C001_T_096 --> C001_T_097
  C001_T_097 --> C001_T_109
  C001_T_097 --> C001_T_110
  C001_T_109 --> C001_T_111
  C001_T_110 --> C001_T_111
  C001_T_111 --> C001_T_112
  C001_T_081 --> C001_T_098
  C001_T_088 --> C001_T_098
  C001_T_052 --> C001_T_099
  C001_T_091 --> C001_T_099
  C001_T_092 --> C001_T_099
  C001_T_095 --> C001_T_099
  C001_T_096 --> C001_T_099
  C001_T_097 --> C001_T_099
  C001_T_098 --> C001_T_099
  C001_T_107 --> C001_T_099
  C001_T_108 --> C001_T_099
  C001_T_112 --> C001_T_099
  C001_T_115 --> C001_T_099
  C001_T_117 --> C001_T_099
  C001_T_070 --> C001_T_101
  C001_T_071 --> C001_T_101
  C001_T_075 --> C001_T_101
  C001_T_080 --> C001_T_101
  C001_T_086 --> C001_T_101
  C001_T_087 --> C001_T_101
  C001_T_089 --> C001_T_101
  C001_T_090 --> C001_T_101
  C001_T_099 --> C001_T_101
  C001_T_106 --> C001_T_101
  C001_T_113 --> C001_T_101
  C001_T_114 --> C001_T_101
  C001_T_116 --> C001_T_101
  C001_T_118 --> C001_T_101
  C001_T_119 --> C001_T_101
  C001_T_120 --> C001_T_101
  C001_T_121 --> C001_T_101
  C001_T_122 --> C001_T_101
  C001_T_124 --> C001_T_101
```

## Tasks
| Milestone | Task | Title | Estimate | Depends on |
|---|---|---|---|---|
| C001-M-01 | C001-T-001 | Create the Cargo workspace, crate layout and repository conventions | M | — |
| C001-M-01 | C001-T-002 | Set up the pull-request CI pipeline and quality gates on Linux, macOS and Windows | L | C001-T-001 |
| C001-M-01 | C001-T-102 | Set up the nfr, bench and scheduled CI jobs | M | C001-T-002 |
| C001-M-01 | C001-T-003 | Verify and pin the ADR dependencies | L | C001-T-001 |
| C001-M-01 | C001-T-004 | Spike: brush-parser on every C001-IF-011 §4.1 construct | M | C001-T-001 |
| C001-M-01 | C001-T-005 | Gate: htmd robustness on 100 000 nested elements and a 10 MiB page | S | C001-T-001 |
| C001-M-01 | C001-T-103 | Spike: pseudo-terminal backend and Windows console control events for the CLI test harness | M | C001-T-001, C001-T-003 |
| C001-M-01 | C001-T-100 | Spec revision after Foundation: record the plan answers and ADR-derived constraints | L | C001-T-003, C001-T-004, C001-T-005, C001-T-103 |
| C001-M-01 | C001-T-006 | Protocol types: messages, content blocks and identifiers | L | C001-T-001 |
| C001-M-01 | C001-T-007 | Protocol types: result, system, permission and diagnostic values | M | C001-T-006 |
| C001-M-01 | C001-T-008 | Schema validation and signature-sheet test harness | M | C001-T-002, C001-T-007 |
| C001-M-02 | C001-T-009 | Model-client seam and the mocked model client | M | C001-T-007 |
| C001-M-02 | C001-T-010 | Compiled model table | S | C001-T-001 |
| C001-M-02 | C001-T-011 | Connection seam, rustls configuration and proxy rules | L | C001-T-003, C001-T-100 |
| C001-M-02 | C001-T-012 | Mock Messages API server on a paused clock | M | C001-T-007 |
| C001-M-02 | C001-T-013 | HTTPS transport, authentication headers and the SSE parser | L | C001-T-011, C001-T-012 |
| C001-M-02 | C001-T-014 | Request assembly: thinking, effort and prompt caching | M | C001-T-009, C001-T-010 |
| C001-M-02 | C001-T-015 | Retry loop, failure classification and failed-request reporting | L | C001-T-013 |
| C001-M-02 | C001-T-016 | Usage and cost accounting per model | M | C001-T-009, C001-T-010 |
| C001-M-02 | C001-T-017 | Credential precedence, credential source and the Secret type | M | C001-T-007 |
| C001-M-02 | C001-T-018 | Error enum, no-panic policy and the diagnostics sink | M | C001-T-007 |
| C001-M-02 | C001-T-019 | Session task, ordered message stream, init and result messages | L | C001-T-009, C001-T-018 |
| C001-M-02 | C001-T-020 | Tool trait, registry, tool names and input-schema validation | M | C001-T-003, C001-T-007, C001-T-011, C001-T-100 |
| C001-M-02 | C001-T-021 | Test tools and hooks | S | C001-T-020 |
| C001-M-02 | C001-T-022 | Tool dispatch | L | C001-T-019, C001-T-020, C001-T-021 |
| C001-M-02 | C001-T-023 | Turn loop: tool-use cycle, stop reasons and thinking blocks | L | C001-T-014, C001-T-019, C001-T-022 |
| C001-M-02 | C001-T-024 | Partial messages and raw stream events | M | C001-T-023 |
| C001-M-02 | C001-T-025 | Fallback models | M | C001-T-015, C001-T-023 |
| C001-M-02 | C001-T-026 | Context account and the effective compaction threshold | M | C001-T-010, C001-T-019 |
| C001-M-02 | C001-T-027 | Facade: query(), Client, MessageStream and the options builder | L | C001-T-014, C001-T-015, C001-T-017, C001-T-018, C001-T-019 |
| C001-M-02 | C001-T-028 | Client sessions: pending inputs, result matching and image input | L | C001-T-023, C001-T-027 |
| C001-M-02 | C001-T-029 | Max-turns and budget limits | L | C001-T-016, C001-T-023, C001-T-025, C001-T-027 |
| C001-M-02 | C001-T-030 | Interrupt, cancel, close and drop | L | C001-T-024, C001-T-028 |
| C001-M-02 | C001-T-104 | Early NFR-001 benchmark: scenarios (a) and (b), information only | S | C001-T-023, C001-T-102 |
| C001-M-02 | C001-T-105 | Opt-in smoke test against the real Messages API | S | C001-T-027 |
| C001-M-02 | C001-T-113 | Tool-call and dispatch scenarios through the turn loop | L | C001-T-023 |
| C001-M-02 | C001-T-114 | Facade option, start-error and credential scenarios | M | C001-T-027 |
| C001-M-02 | C001-T-115 | Start-check, model-selection, HTTP-client and API-error scenarios over query() | L | C001-T-028 |
| C001-M-02 | C001-T-116 | Request-shape, custom-tool and schema-rule scenarios over query() | L | C001-T-028 |
| C001-M-02 | C001-T-117 | Retry and diagnostics scenarios over HTTP | L | C001-T-029 |
| C001-M-02 | C001-T-118 | Usage, cost and fallback scenarios over HTTP | L | C001-T-029 |
| C001-M-03 | C001-T-031 | Storage directory, project key, locks and atomic replace | M | C001-T-001 |
| C001-M-03 | C001-T-032 | Settings sources and file loading | S | C001-T-018, C001-T-031, C001-T-045 |
| C001-M-03 | C001-T-033 | Settings validation and the programmatic settings layer | S | C001-T-008, C001-T-032 |
| C001-M-03 | C001-T-034 | Settings merge, honoured keys and the session environment | M | C001-T-011, C001-T-033 |
| C001-M-03 | C001-T-035 | Workspace trust decision, trust handler and trust record | L | C001-T-034 |
| C001-M-03 | C001-T-036 | Withhold and report sensitive keys until the folder is trusted | L | C001-T-035 |
| C001-M-03 | C001-T-037 | Permission rule grammar, rule sources and rule validation | M | C001-T-007 |
| C001-M-03 | C001-T-038 | Path patterns, path normalisation and the case rule | L | C001-T-003, C001-T-037 |
| C001-M-03 | C001-T-039 | Bash analysis adapter and subcommand matching | L | C001-T-004, C001-T-037, C001-T-100 |
| C001-M-03 | C001-T-040 | Read-only command set, network commands and redirection targets | M | C001-T-038, C001-T-039 |
| C001-M-03 | C001-T-041 | Working directories, protected paths and outside-access blocks | M | C001-T-038 |
| C001-M-03 | C001-T-042 | Permission modes and bypass conditions | M | C001-T-002, C001-T-003, C001-T-027, C001-T-037 |
| C001-M-03 | C001-T-043 | Permission engine: decision order, deny semantics and denial reporting | L | C001-T-022, C001-T-040, C001-T-041, C001-T-042 |
| C001-M-03 | C001-T-044 | Web-tool permission rules and approval before any network request | M | C001-T-043, C001-T-045 |
| C001-M-03 | C001-T-045 | Permission callback, narrowest suggestions and changed input | L | C001-T-043 |
| C001-M-03 | C001-T-046 | Permission updates on the layered rule set and atomic saving | L | C001-T-031, C001-T-034, C001-T-035, C001-T-045 |
| C001-M-03 | C001-T-047 | Reload permission settings at each turn start | M | C001-T-011, C001-T-036, C001-T-046 |
| C001-M-03 | C001-T-119 | Permission scenarios, batch 1: rule sources, path patterns and decision order | L | C001-T-036, C001-T-044, C001-T-046 |
| C001-M-03 | C001-T-120 | Permission scenarios, batch 2: Bash analysis, read-only commands and working directories | L | C001-T-036, C001-T-046 |
| C001-M-03 | C001-T-121 | Permission scenarios, batch 3: permission modes and bypass conditions | L | C001-T-036, C001-T-046 |
| C001-M-04 | C001-T-048 | Shell location | L | C001-T-001, C001-T-018, C001-T-100 |
| C001-M-04 | C001-T-049 | Process groups, Job Objects and process-tree termination | L | C001-T-003, C001-T-048 |
| C001-M-04 | C001-T-050 | Key helper | L | C001-T-015, C001-T-017, C001-T-034, C001-T-049 |
| C001-M-04 | C001-T-051 | Bash tool: run, timeouts, exit-code classification and bounded output | L | C001-T-022, C001-T-039, C001-T-043, C001-T-049 |
| C001-M-04 | C001-T-053 | Bash tool: environment overlay and env-entry validation | L | C001-T-034, C001-T-051 |
| C001-M-04 | C001-T-052 | Bash tool: start-up files, working-directory carry-over and path forms | L | C001-T-041, C001-T-051, C001-T-053, C001-T-100 |
| C001-M-04 | C001-T-122 | Bash tool: start-directory check and the working-directory-gone error | M | C001-T-052 |
| C001-M-04 | C001-T-054 | Spill files and saved images | M | C001-T-022, C001-T-031, C001-T-041 |
| C001-M-04 | C001-T-055 | Read tool: paths, line numbers, paging, decoding and refusals | L | C001-T-022, C001-T-041 |
| C001-M-04 | C001-T-056 | Read tool: token limits and context-window sizing | L | C001-T-026, C001-T-055 |
| C001-M-04 | C001-T-057 | Write tool and the prior-read rule | L | C001-T-055 |
| C001-M-04 | C001-T-058 | Edit tool, encodings and single-file shell reads | L | C001-T-051, C001-T-057 |
| C001-M-04 | C001-T-059 | Glob tool and Read-deny result filtering | M | C001-T-003, C001-T-022, C001-T-041 |
| C001-M-04 | C001-T-060 | Grep tool: search core, ignore sources and filters | L | C001-T-059, C001-T-100 |
| C001-M-04 | C001-T-061 | Grep tool: output modes and paging | M | C001-T-060 |
| C001-M-04 | C001-T-062 | WebFetch networking: URL parsing, host checks and pinned direct connections | L | C001-T-003, C001-T-011 |
| C001-M-04 | C001-T-063 | WebFetch networking: redirects, deadline and the proxy opt-in | M | C001-T-062 |
| C001-M-04 | C001-T-064 | WebFetch tool: conversion, secondary request, cache and errors | L | C001-T-005, C001-T-015, C001-T-044, C001-T-063, C001-T-100 |
| C001-M-04 | C001-T-123 | WebFetch page body: size cap, character decoding and content coding | L | C001-T-064 |
| C001-M-04 | C001-T-065 | WebSearch tool and web-tool usage accounting | M | C001-T-014, C001-T-015, C001-T-016, C001-T-044, C001-T-105 |
| C001-M-04 | C001-T-066 | Built-in tool set | M | C001-T-043, C001-T-051, C001-T-053, C001-T-054, C001-T-056, C001-T-058, C001-T-061, C001-T-064, C001-T-065, C001-T-123 |
| C001-M-05 | C001-T-067 | Session transcripts: creation, append and session metadata | L | C001-T-008, C001-T-019, C001-T-031 |
| C001-M-05 | C001-T-068 | Session lookup, continue and session locks | M | C001-T-027, C001-T-067 |
| C001-M-05 | C001-T-069 | Resume | L | C001-T-016, C001-T-034, C001-T-042, C001-T-068 |
| C001-M-05 | C001-T-070 | Fork sessions | S | C001-T-068 |
| C001-M-05 | C001-T-071 | Persistence off and per-query temporary spill directories | M | C001-T-054, C001-T-067 |
| C001-M-05 | C001-T-072 | System prompt | M | C001-T-027, C001-T-048, C001-T-067 |
| C001-M-05 | C001-T-073 | Project context | L | C001-T-034, C001-T-055, C001-T-072 |
| C001-M-05 | C001-T-074 | Client-side compaction | L | C001-T-015, C001-T-026, C001-T-067, C001-T-072 |
| C001-M-05 | C001-T-075 | Rebuild after compaction | L | C001-T-057, C001-T-073, C001-T-074 |
| C001-M-05 | C001-T-076 | Compaction failure bounds | M | C001-T-074 |
| C001-M-05 | C001-T-124 | Context-threshold scenarios through compaction and project-context scenarios of earlier tasks | L | C001-T-073, C001-T-074 |
| C001-M-06 | C001-T-077 | PTY-based CLI test harness | M | C001-T-001, C001-T-011, C001-T-012, C001-T-103 |
| C001-M-06 | C001-T-078 | CLI argument parsing, option flags and usage errors | L | C001-T-037, C001-T-077 |
| C001-M-06 | C001-T-079 | CLI single-turn run, text output, settings layers and environment variables | L | C001-T-036, C001-T-066, C001-T-072, C001-T-077, C001-T-078 |
| C001-M-06 | C001-T-080 | CLI piped input as the prompt | S | C001-T-079 |
| C001-M-06 | C001-T-081 | CLI json and JSON-lines output formats | L | C001-T-008, C001-T-079 |
| C001-M-06 | C001-T-082 | Escape untrusted text written to standard error | S | C001-T-078 |
| C001-M-06 | C001-T-083 | Terminal module: discard typed-ahead input and restore terminal state | M | C001-T-003, C001-T-077, C001-T-079, C001-T-082, C001-T-100 |
| C001-M-06 | C001-T-084 | CLI line-based conversation and the type-ahead queue | L | C001-T-028, C001-T-079, C001-T-083 |
| C001-M-06 | C001-T-085 | CLI permission prompts at the terminal | L | C001-T-045, C001-T-046, C001-T-084 |
| C001-M-06 | C001-T-106 | Approval prompts end to end: escaping, typed-ahead discard and restore sequence | M | C001-T-085 |
| C001-M-06 | C001-T-086 | CLI trust prompts at the terminal | L | C001-T-035, C001-T-084, C001-T-085 |
| C001-M-06 | C001-T-087 | CLI session flags, exit codes and standard-error reporting | L | C001-T-069, C001-T-079, C001-T-081, C001-T-082 |
| C001-M-06 | C001-T-088 | CLI Ctrl+C, termination signals and return to input | M | C001-T-030, C001-T-049, C001-T-081, C001-T-084 |
| C001-M-07 | C001-T-089 | NFR-001 benchmark: SDK overhead per agent step | M | C001-T-043, C001-T-047, C001-T-066, C001-T-069, C001-T-074, C001-T-102, C001-T-104 |
| C001-M-07 | C001-T-090 | NFR-002 interrupt and cancel latency test for the SDK and the CLI | M | C001-T-051, C001-T-088, C001-T-102 |
| C001-M-07 | C001-T-091 | NFR-003 canary secret test across every output | M | C001-T-050, C001-T-067, C001-T-081 |
| C001-M-07 | C001-T-092 | NFR-006 network isolation test and the release-build feature check | M | C001-T-050, C001-T-063, C001-T-064, C001-T-079 |
| C001-M-07 | C001-T-093 | NFR-007 file-mode test and NFR-008 kill-injection test | M | C001-T-035, C001-T-046, C001-T-054, C001-T-069, C001-T-102 |
| C001-M-07 | C001-T-094 | NFR-009 property tests on every malformed-input kind | M | C001-T-013, C001-T-020, C001-T-033, C001-T-039, C001-T-067, C001-T-073 |
| C001-M-07 | C001-T-095 | Coverage gate, MSRV and semver-check evidence | M | C001-T-076, C001-T-088, C001-T-093, C001-T-094 |
| C001-M-07 | C001-T-096 | Opt-in Claude Code oracle harness, workflow and the Grep golden run | M | C001-T-066, C001-T-076, C001-T-088 |
| C001-M-07 | C001-T-107 | Oracle drivers, batch 1: the @oracle scenarios of CAP-01 to CAP-04 | L | C001-T-096 |
| C001-M-07 | C001-T-108 | Oracle drivers, batch 2: the @oracle scenarios of CAP-05 to CAP-11 | L | C001-T-096 |
| C001-M-07 | C001-T-097 | NFR-016 evaluation harness and scenario format | M | C001-T-096 |
| C001-M-07 | C001-T-109 | Evaluation scenario repositories and checks ev01 to ev10 | L | C001-T-097 |
| C001-M-07 | C001-T-110 | Evaluation scenario repositories and checks ev11 to ev20 | L | C001-T-097 |
| C001-M-07 | C001-T-111 | NFR-016 evaluation run and report | M | C001-T-109, C001-T-110 |
| C001-M-07 | C001-T-112 | Time-boxed prompt and description rework after the evaluation | L | C001-T-111 |
| C001-M-07 | C001-T-098 | Crate documentation and published schemas | M | C001-T-081, C001-T-088 |
| C001-M-07 | C001-T-099 | Release review records, CHANGELOG and parity notes | M | C001-T-052, C001-T-091, C001-T-092, C001-T-095, C001-T-096, C001-T-097, C001-T-098, C001-T-107, C001-T-108, C001-T-112, C001-T-115, C001-T-117 |
| C001-M-07 | C001-T-101 | Archive CHG-001 into the living specs (archive task) | S | C001-T-070, C001-T-071, C001-T-075, C001-T-080, C001-T-086, C001-T-087, C001-T-089, C001-T-090, C001-T-099, C001-T-106, C001-T-113, C001-T-114, C001-T-116, C001-T-118, C001-T-119, C001-T-120, C001-T-121, C001-T-122, C001-T-124 |

Totals: 124 tasks, 11 S, 52 M, 61 L, about 179.5 person-days; with one implementer and serial
milestones about 177.5 working days of calendar (`10-strategy.md` §6). The plan re-review (critic
CR-12 and CR-14) added C001-T-113 to C001-T-124 and re-estimated C001-T-029, C001-T-042, C001-T-047,
C001-T-050, C001-T-067, C001-T-071 and C001-T-095. The fix verification (critic CR-19 and CR-20)
re-estimated C001-T-032 and C001-T-033 (M to S), C001-T-036 (S to L), C001-T-056 and C001-T-081 (M
to L) and added the edge C001-T-119 → C001-T-044; the sizing rule is in `10-strategy.md` §6.

## Critical path
Longest chain of dependent tasks by estimate (S = 0.5, M = 1, L = 2 days): 39.5 days. It is a
dependency view only: with one implementer the calendar is the sum of all estimates.

1. C001-T-001 — Workspace skeleton (M)
2. C001-T-003 — Dependency verification (L)
3. C001-T-103 — PTY backend spike (M)
4. C001-T-100 — Spec revision (L)
5. C001-T-011 — Connection seam, TLS, proxy (L)
6. C001-T-013 — HTTPS transport and SSE parser (L)
7. C001-T-015 — Retry loop (L)
8. C001-T-027 — Facade (L)
9. C001-T-042 — Permission modes (M)
10. C001-T-043 — Decision order (L)
11. C001-T-045 — Permission callback (L)
12. C001-T-044 — Web-tool rules (M)
13. C001-T-064 — WebFetch tool (L)
14. C001-T-123 — WebFetch body cap, decoding, coding (L)
15. C001-T-066 — Built-in tool set (M)
16. C001-T-079 — CLI single-turn run (L)
17. C001-T-083 — Terminal module (M)
18. C001-T-084 — Line-based conversation (L)
19. C001-T-088 — Signals (M)
20. C001-T-096 — Oracle harness (M)
21. C001-T-097 — Evaluation harness (M)
22. C001-T-109 — Evaluation scenarios ev01 to ev10 (L)
23. C001-T-111 — Evaluation run and report (M)
24. C001-T-112 — Prompt rework time box (L)
25. C001-T-099 — Release reviews (M)
26. C001-T-101 — Archive change (S)

The plan re-review moved the chain. Before, it ran from C001-T-043 through C001-T-051 and
C001-T-058 (4 days) to C001-T-066. C001-T-042 falls from L to M, so the chain grows by 2 days net,
from 37.5 to 39.5.

After the fix verification (critic CR-19, CR-20) two branches of 6 days lead from C001-T-045 (ends
on day 19) to C001-T-079 (starts on day 25), so either can stand in the list above:
- the one above, through C001-T-044 (M), C001-T-064 (L), C001-T-123 (L) and C001-T-066 (M), which
  ends on day 25 (the T-064 split and the edge C001-T-044 → C001-T-045);
- the settings line C001-T-032 (S), C001-T-033 (S), C001-T-034 (M), C001-T-035 (L) and C001-T-036
  (L), which also ends on day 25 (the edge C001-T-032 → C001-T-045 orders the settings and trust
  tasks after the permission engine and the callback; C001-T-036 rose to L and C001-T-032 and
  C001-T-033 fell to S, `60-test-plan.md` §11 item 63).

The other settings branch, C001-T-034 → C001-T-053 → C001-T-066, now ends on day 24, one day of
slack. C001-T-056 at L ends on day 15.5 and C001-T-081 at L on day 29, before C001-T-084 on day 30,
so neither re-estimate touches the chain. The other added edges and tasks are off the chain:
- edges: C001-T-029 → C001-T-025, C001-T-030 → C001-T-024, C001-T-086 → C001-T-085, C001-T-046 →
  C001-T-035, C001-T-047 → C001-T-036, C001-T-119 → C001-T-044 (C001-T-119 ends on day 27, a leaf
  before C001-T-101);
- tasks: C001-T-113 to C001-T-122 and C001-T-124, each a leaf before C001-T-101 except C001-T-115 and
  C001-T-117, which lead to C001-T-099 (`60-test-plan.md` §11 item 46: they run C001-TS-02023,
  C001-TS-02025 and C001-TS-01099 of its `verified_by`). These two cross-milestone edges point
  forward (C001-M-02 to C001-M-07); the longest chain through them reaches C001-T-099 after 18 days,
  against 38 days on the chain above, so the critical path does not change.

C001-T-100 lies on this chain: its calendar allowance for the spec critic review and the G2 and G3
re-approvals (`10-strategy.md` §6) adds to the calendar when it exceeds the 4 days of C001-T-006 to
C001-T-008 that the hand-off orders after it; under serial milestones, no C001-M-02 task starts
before it is done (C001-RISK-014).
