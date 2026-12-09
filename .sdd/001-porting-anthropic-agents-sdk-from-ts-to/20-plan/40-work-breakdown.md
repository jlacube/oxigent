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
    C001_T_125["T-125 Protocol JSON rows as built (S)"]
    C001_T_126["T-126 Model table tiers, thinking, reviewed (S)"]
    C001_T_127["T-127 Disabled-thinking rule (S)"]
    C001_T_128["T-128 Price tiers per request (S)"]
    C001_T_129["T-129 Rule grammar revised rows (S)"]
    C001_T_130["T-130 Suggestions for both path forms (M)"]
    C001_T_131["T-131 Ratified web and tool-set rows (L)"]
    C001_T_132["T-132 Error scope and protocol conversions (S)"]
  end
  subgraph C001_M_05["C001-M-05 Sessions, compaction and prompts"]
    C001_T_067["T-067 Transcripts (L)"]
    C001_T_068["T-068 Lookup and locks (M)"]
    C001_T_069["T-069 Resume (L)"]
    C001_T_070["T-070 Fork (M)"]
    C001_T_071["T-071 Persistence off (M)"]
    C001_T_072["T-072 System prompt (L)"]
    C001_T_073["T-073 Project context (L)"]
    C001_T_074["T-074 Compaction (L)"]
    C001_T_075["T-075 Post-compaction rebuild (L)"]
    C001_T_076["T-076 Compaction failure bounds (M)"]
    C001_T_124["T-124 Threshold and project-context scenarios (L)"]
    C001_T_133["T-133 Bash suggestions: redirects, assignments (M)"]
    C001_T_134["T-134 Bash path resolution and matching (L)"]
    C001_T_135["T-135 Read-only Bash paths, repository check (L)"]
  end
  subgraph C001_M_06["C001-M-06 CLI app"]
    C001_T_077["T-077 PTY CLI harness (M)"]
    C001_T_078["T-078 Argument parsing (M)"]
    C001_T_079["T-079 Single-turn run (L)"]
    C001_T_080["T-080 Piped input (S)"]
    C001_T_081["T-081 json and JSON-lines (L)"]
    C001_T_082["T-082 Stderr escaping (S)"]
    C001_T_083["T-083 Terminal module (M)"]
    C001_T_084["T-084 Line conversation (L)"]
    C001_T_085["T-085 Permission prompts (L)"]
    C001_T_106["T-106 Approval prompts end to end (M)"]
    C001_T_087["T-087 Session flags, exit codes (L)"]
    C001_T_086["T-086 Trust prompts (L)"]
    C001_T_088["T-088 Signals (M)"]
    C001_T_136["T-136 Reload proxy merge on Windows (S)"]
    C001_T_137["T-137 CLI harness rules, revised scenarios (M)"]
    C001_T_138["T-138 slow-tests skips real-API tests (S)"]
  end
  subgraph C001_M_07["C001-M-07 Hardening and release readiness"]
    C001_T_089["T-089 NFR-001 benchmark gate (M)"]
    C001_T_090["T-090 NFR-002 latency (M)"]
    C001_T_091["T-091 NFR-003 canary (M)"]
    C001_T_092["T-092 NFR-006 network (M)"]
    C001_T_093["T-093 NFR-007 and NFR-008 (M)"]
    C001_T_094["T-094 NFR-009 property tests (M)"]
    C001_T_140["T-140 SDK session reading (L)"]
    C001_T_141["T-141 Session reading guarantees, start checks (M)"]
    C001_T_142["T-142 CLI --list-sessions (L)"]
    C001_T_143["T-143 CLI resume display (L)"]
    C001_T_144["T-144 CLI session line (M)"]
    C001_T_145["T-145 Key helper interrupt and cancel, D-057 (M)"]
    C001_T_146["T-146 Windows starts off the runtime console, D-057 (L)"]
    C001_T_139["T-139 Windows CLI test hangs, D-052 (L)"]
    C001_T_095["T-095 Coverage, MSRV, semver (M)"]
    C001_T_096["T-096 Oracle harness (L)"]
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
  C001_T_006 --> C001_T_125
  C001_T_008 --> C001_T_125
  C001_T_008 --> C001_T_126
  C001_T_010 --> C001_T_126
  C001_T_116 --> C001_T_127
  C001_T_126 --> C001_T_127
  C001_T_065 --> C001_T_128
  C001_T_118 --> C001_T_128
  C001_T_126 --> C001_T_128
  C001_T_119 --> C001_T_129
  C001_T_046 --> C001_T_130
  C001_T_066 --> C001_T_131
  C001_T_018 --> C001_T_132
  C001_T_027 --> C001_T_132
  C001_T_030 --> C001_T_132
  C001_T_037 --> C001_T_132
  C001_T_130 --> C001_T_133
  C001_T_133 --> C001_T_134
  C001_T_134 --> C001_T_135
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
  C001_T_029 --> C001_T_079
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
  C001_T_081 --> C001_T_084
  C001_T_083 --> C001_T_084
  C001_T_045 --> C001_T_085
  C001_T_046 --> C001_T_085
  C001_T_084 --> C001_T_085
  C001_T_133 --> C001_T_085
  C001_T_134 --> C001_T_085
  C001_T_135 --> C001_T_085
  C001_T_085 --> C001_T_106
  C001_T_035 --> C001_T_086
  C001_T_084 --> C001_T_086
  C001_T_085 --> C001_T_086
  C001_T_087 --> C001_T_086
  C001_T_069 --> C001_T_087
  C001_T_073 --> C001_T_087
  C001_T_079 --> C001_T_087
  C001_T_081 --> C001_T_087
  C001_T_082 --> C001_T_087
  C001_T_085 --> C001_T_087
  C001_T_030 --> C001_T_088
  C001_T_049 --> C001_T_088
  C001_T_081 --> C001_T_088
  C001_T_084 --> C001_T_088
  C001_T_034 --> C001_T_136
  C001_T_047 --> C001_T_136
  C001_T_085 --> C001_T_137
  C001_T_086 --> C001_T_137
  C001_T_087 --> C001_T_137
  C001_T_106 --> C001_T_137
  C001_T_069 --> C001_T_138
  C001_T_102 --> C001_T_138
  C001_T_105 --> C001_T_138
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
  C001_T_139 --> C001_T_099
  C001_T_140 --> C001_T_099
  C001_T_141 --> C001_T_099
  C001_T_142 --> C001_T_099
  C001_T_143 --> C001_T_099
  C001_T_144 --> C001_T_099
  C001_T_140 --> C001_T_098
  C001_T_141 --> C001_T_098
  C001_T_142 --> C001_T_098
  C001_T_143 --> C001_T_098
  C001_T_144 --> C001_T_098
  C001_T_077 --> C001_T_139
  C001_T_085 --> C001_T_139
  C001_T_086 --> C001_T_139
  C001_T_088 --> C001_T_139
  C001_T_137 --> C001_T_139
  C001_T_144 --> C001_T_139
  C001_T_146 --> C001_T_139
  C001_T_030 --> C001_T_145
  C001_T_049 --> C001_T_145
  C001_T_050 --> C001_T_145
  C001_T_048 --> C001_T_146
  C001_T_049 --> C001_T_146
  C001_T_050 --> C001_T_146
  C001_T_090 --> C001_T_146
  C001_T_134 --> C001_T_146
  C001_T_145 --> C001_T_146
  C001_T_007 --> C001_T_140
  C001_T_018 --> C001_T_140
  C001_T_027 --> C001_T_140
  C001_T_067 --> C001_T_140
  C001_T_068 --> C001_T_140
  C001_T_069 --> C001_T_140
  C001_T_070 --> C001_T_140
  C001_T_140 --> C001_T_141
  C001_T_078 --> C001_T_142
  C001_T_081 --> C001_T_142
  C001_T_082 --> C001_T_142
  C001_T_084 --> C001_T_142
  C001_T_086 --> C001_T_142
  C001_T_087 --> C001_T_142
  C001_T_137 --> C001_T_142
  C001_T_140 --> C001_T_142
  C001_T_141 --> C001_T_142
  C001_T_082 --> C001_T_143
  C001_T_083 --> C001_T_143
  C001_T_084 --> C001_T_143
  C001_T_086 --> C001_T_143
  C001_T_087 --> C001_T_143
  C001_T_137 --> C001_T_143
  C001_T_140 --> C001_T_143
  C001_T_141 --> C001_T_143
  C001_T_081 --> C001_T_144
  C001_T_083 --> C001_T_144
  C001_T_084 --> C001_T_144
  C001_T_087 --> C001_T_144
  C001_T_088 --> C001_T_144
  C001_T_137 --> C001_T_144
  C001_T_140 --> C001_T_144
  C001_T_142 --> C001_T_144
  C001_T_143 --> C001_T_144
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
  C001_T_125 --> C001_T_101
  C001_T_127 --> C001_T_101
  C001_T_128 --> C001_T_101
  C001_T_129 --> C001_T_101
  C001_T_130 --> C001_T_101
  C001_T_131 --> C001_T_101
  C001_T_132 --> C001_T_101
  C001_T_136 --> C001_T_101
  C001_T_137 --> C001_T_101
  C001_T_138 --> C001_T_101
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
| C001-M-04 | C001-T-125 | Protocol JSON scenarios recorded as built: unknown fields, null fields and unknown tool-result items | S | C001-T-006, C001-T-008 |
| C001-M-04 | C001-T-126 | Model table: price tiers, disabled-thinking rule and review date | S | C001-T-008, C001-T-010 |
| C001-M-04 | C001-T-127 | Leave out disabled thinking by the model table's rule | S | C001-T-116, C001-T-126 |
| C001-M-04 | C001-T-128 | Price each request at its prompt-length tier | S | C001-T-065, C001-T-118, C001-T-126 |
| C001-M-04 | C001-T-129 | Rule grammar scenarios after the revision: balanced parentheses and the allow-star check | S | C001-T-119 |
| C001-M-04 | C001-T-130 | Suggested Read and Edit rules for both forms of a path | M | C001-T-046 |
| C001-M-04 | C001-T-131 | Web-tool failure kinds, secondary usage per turn and the init tool list, as ratified | L | C001-T-066 |
| C001-M-04 | C001-T-132 | Scope of the one error enum over the facade and the conversion of protocol errors | S | C001-T-018, C001-T-027, C001-T-030, C001-T-037 |
| C001-M-05 | C001-T-067 | Session transcripts: creation, append and session metadata | L | C001-T-008, C001-T-019, C001-T-031 |
| C001-M-05 | C001-T-068 | Session lookup, continue and session locks | M | C001-T-027, C001-T-067 |
| C001-M-05 | C001-T-069 | Resume | L | C001-T-016, C001-T-034, C001-T-042, C001-T-068 |
| C001-M-05 | C001-T-070 | Fork sessions | M | C001-T-068 |
| C001-M-05 | C001-T-071 | Persistence off and per-query temporary spill directories | M | C001-T-054, C001-T-067 |
| C001-M-05 | C001-T-072 | System prompt | L | C001-T-027, C001-T-048, C001-T-067 |
| C001-M-05 | C001-T-073 | Project context | L | C001-T-034, C001-T-055, C001-T-072 |
| C001-M-05 | C001-T-074 | Client-side compaction | L | C001-T-015, C001-T-026, C001-T-067, C001-T-072 |
| C001-M-05 | C001-T-075 | Rebuild after compaction | L | C001-T-057, C001-T-073, C001-T-074 |
| C001-M-05 | C001-T-076 | Compaction failure bounds | M | C001-T-074 |
| C001-M-05 | C001-T-124 | Context-threshold scenarios through compaction and project-context scenarios of earlier tasks | L | C001-T-073, C001-T-074 |
| C001-M-05 | C001-T-133 | Approving suggestions for Bash calls with redirection or tee targets and leading assignments | M | C001-T-130 |
| C001-M-05 | C001-T-134 | Bash path resolution and matching: redirections, evaluating parts, nesting bound, Git Bash mounts and HOME | L | C001-T-133 |
| C001-M-05 | C001-T-135 | Read-only Bash paths: hidden inputs, directory changes, option spellings, repository check and Windows names | L | C001-T-134 |
| C001-M-06 | C001-T-077 | PTY-based CLI test harness | M | C001-T-001, C001-T-011, C001-T-012, C001-T-103 |
| C001-M-06 | C001-T-078 | CLI argument parsing, option flags and usage errors | M | C001-T-037, C001-T-077 |
| C001-M-06 | C001-T-079 | CLI single-turn run, text output, settings layers and environment variables | L | C001-T-029, C001-T-036, C001-T-066, C001-T-072, C001-T-077, C001-T-078 |
| C001-M-06 | C001-T-080 | CLI piped input as the prompt | S | C001-T-079 |
| C001-M-06 | C001-T-081 | CLI json and JSON-lines output formats | L | C001-T-008, C001-T-079 |
| C001-M-06 | C001-T-082 | Escape untrusted text written to standard error | S | C001-T-078 |
| C001-M-06 | C001-T-083 | Terminal module: discard typed-ahead input and restore terminal state | M | C001-T-003, C001-T-077, C001-T-079, C001-T-082, C001-T-100 |
| C001-M-06 | C001-T-084 | CLI line-based conversation and the type-ahead queue | L | C001-T-028, C001-T-079, C001-T-081, C001-T-083 |
| C001-M-06 | C001-T-085 | CLI permission prompts at the terminal | L | C001-T-045, C001-T-046, C001-T-084, C001-T-133, C001-T-134, C001-T-135 |
| C001-M-06 | C001-T-106 | Approval prompts end to end: escaping, typed-ahead discard and restore sequence | M | C001-T-085 |
| C001-M-06 | C001-T-087 | CLI session flags, exit codes and standard-error reporting | L | C001-T-069, C001-T-073, C001-T-079, C001-T-081, C001-T-082, C001-T-085 |
| C001-M-06 | C001-T-086 | CLI trust prompts at the terminal | L | C001-T-035, C001-T-084, C001-T-085, C001-T-087 |
| C001-M-06 | C001-T-088 | CLI Ctrl+C, termination signals and return to input | M | C001-T-030, C001-T-049, C001-T-081, C001-T-084 |
| C001-M-06 | C001-T-136 | Turn-start proxy merge compares variable names without regard to case on Windows | S | C001-T-034, C001-T-047 |
| C001-M-06 | C001-T-137 | CLI test harness rules of the revised CAP-12 setup and the done CLI tests brought to the revised scenarios | M | C001-T-085, C001-T-086, C001-T-087, C001-T-106 |
| C001-M-06 | C001-T-138 | The slow-tests job skips the real-API tests | S | C001-T-069, C001-T-102, C001-T-105 |
| C001-M-07 | C001-T-089 | NFR-001 benchmark: SDK overhead per agent step | M | C001-T-043, C001-T-047, C001-T-066, C001-T-069, C001-T-074, C001-T-102, C001-T-104 |
| C001-M-07 | C001-T-090 | NFR-002 interrupt and cancel latency test for the SDK and the CLI | M | C001-T-051, C001-T-088, C001-T-102 |
| C001-M-07 | C001-T-091 | NFR-003 canary secret test across every output | M | C001-T-050, C001-T-067, C001-T-081 |
| C001-M-07 | C001-T-092 | NFR-006 network isolation test and the release-build feature check | M | C001-T-050, C001-T-063, C001-T-064, C001-T-079 |
| C001-M-07 | C001-T-093 | NFR-007 file-mode test and NFR-008 kill-injection test | M | C001-T-035, C001-T-046, C001-T-054, C001-T-069, C001-T-102 |
| C001-M-07 | C001-T-094 | NFR-009 property tests on every malformed-input kind | M | C001-T-013, C001-T-020, C001-T-033, C001-T-039, C001-T-067, C001-T-073 |
| C001-M-07 | C001-T-140 | SDK session reading: list_sessions, recent_exchanges and the exchanges of a transcript | L | C001-T-007, C001-T-018, C001-T-027, C001-T-067, C001-T-068, C001-T-069, C001-T-070 |
| C001-M-07 | C001-T-141 | SDK session reading: the reads-only guarantees and the start checks of list_sessions and recent_exchanges | M | C001-T-140 |
| C001-M-07 | C001-T-142 | CLI --list-sessions: the session list of a folder in text and JSON, without side effects | L | C001-T-078, C001-T-081, C001-T-082, C001-T-084, C001-T-086, C001-T-087, C001-T-137, C001-T-140, C001-T-141 |
| C001-M-07 | C001-T-143 | CLI resume display: the resumed session's ID and its last three exchanges | L | C001-T-082, C001-T-083, C001-T-084, C001-T-086, C001-T-087, C001-T-137, C001-T-140, C001-T-141 |
| C001-M-07 | C001-T-144 | CLI session line: the ID of the session a conversation leaves, at every end | M | C001-T-081, C001-T-083, C001-T-084, C001-T-087, C001-T-088, C001-T-137, C001-T-140, C001-T-142, C001-T-143 |
| C001-M-07 | C001-T-145 | Key helper: an interrupt or cancel ends the run and its process tree (D-057, Q-helperinterrupt-01) | M | C001-T-030, C001-T-049, C001-T-050 |
| C001-M-07 | C001-T-146 | Windows: start Bash commands, key-helper runs and the session query off the runtime's console (D-057) | L | C001-T-048, C001-T-049, C001-T-050, C001-T-090, C001-T-134, C001-T-145 |
| C001-M-07 | C001-T-139 | Windows CLI terminal tests that hang: diagnose, fix and stop a hang from hiding other test binaries (D-052) | L | C001-T-077, C001-T-085, C001-T-086, C001-T-088, C001-T-137, C001-T-144, C001-T-146 |
| C001-M-07 | C001-T-095 | Coverage gate, MSRV and semver-check evidence | M | C001-T-076, C001-T-088, C001-T-093, C001-T-094 |
| C001-M-07 | C001-T-096 | Opt-in Claude Code oracle harness, workflow and the Grep golden run | L | C001-T-066, C001-T-076, C001-T-088 |
| C001-M-07 | C001-T-107 | Oracle drivers, batch 1: the @oracle scenarios of CAP-01 to CAP-04 | L | C001-T-096 |
| C001-M-07 | C001-T-108 | Oracle drivers, batch 2: the @oracle scenarios of CAP-05 to CAP-11 | L | C001-T-096 |
| C001-M-07 | C001-T-097 | NFR-016 evaluation harness and scenario format | M | C001-T-096 |
| C001-M-07 | C001-T-109 | Evaluation scenario repositories and checks ev01 to ev10 | L | C001-T-097 |
| C001-M-07 | C001-T-110 | Evaluation scenario repositories and checks ev11 to ev20 | L | C001-T-097 |
| C001-M-07 | C001-T-111 | NFR-016 evaluation run and report | M | C001-T-109, C001-T-110 |
| C001-M-07 | C001-T-112 | Time-boxed prompt and description rework after the evaluation | L | C001-T-111 |
| C001-M-07 | C001-T-098 | Crate documentation and published schemas | M | C001-T-081, C001-T-088, C001-T-140, C001-T-141, C001-T-142, C001-T-143, C001-T-144 |
| C001-M-07 | C001-T-099 | Release review records, CHANGELOG and parity notes | M | C001-T-052, C001-T-091, C001-T-092, C001-T-095, C001-T-096, C001-T-097, C001-T-098, C001-T-107, C001-T-108, C001-T-112, C001-T-115, C001-T-117, C001-T-139, C001-T-140, C001-T-141, C001-T-142, C001-T-143, C001-T-144 |
| C001-M-07 | C001-T-101 | Archive CHG-001 into the living specs (archive task) | S | C001-T-070, C001-T-071, C001-T-075, C001-T-080, C001-T-086, C001-T-087, C001-T-089, C001-T-090, C001-T-099, C001-T-106, C001-T-113, C001-T-114, C001-T-116, C001-T-118, C001-T-119, C001-T-120, C001-T-121, C001-T-122, C001-T-124, C001-T-125, C001-T-127, C001-T-128, C001-T-129, C001-T-130, C001-T-131, C001-T-132, C001-T-136, C001-T-137, C001-T-138 |

Totals: 146 tasks, 18 S, 58 M, 70 L, about 207 person-days; with one implementer and serial
milestones about 208 working days of calendar, the time boxes of C001-T-139 of 2026-12-08
included (`10-strategy.md` §4.10 and §6). The plan update of 2026-12-09 for D-065, D-066 and the
observations O1 and O2 (`10-strategy.md` §4.12) adds no task and no edge and raises C001-T-072
from M to L (+1) for the D-066 follow-up. The plan update of 2026-12-08 changes no estimate, no
edge and no task count. The D-057 fix (10-spec
questions-log Rounds 53 and 54, 20-plan questions-log Round 30; `10-strategy.md` §4.9) adds
C001-T-145 at M and C001-T-146 at L (+3), with the edges C001-T-030, C001-T-049 and C001-T-050 →
C001-T-145; C001-T-048, C001-T-049, C001-T-050, C001-T-090, C001-T-134 and C001-T-145 →
C001-T-146; and C001-T-146 → C001-T-139. Rounds 28 and 29 of the
20-plan questions-log (Q-d052order-01, Q-d052blocking-01; plan critic CR-103 to CR-109;
`10-strategy.md` §4.8) change no estimate and no edge. The D-052 recurrence
(Q-d052recur-01, Q-d052windows-01, 20-plan questions-log Rounds 26 and 27; `10-strategy.md` §4.8)
raises C001-T-139 from M to L (+1) and changes no edge. The D-055 reorder
(Q-d055-01, 20-plan questions-log Round 24; `10-strategy.md` §4.7) adds no task and changes no
estimate: it removes the edges C001-T-139 → C001-T-142, C001-T-139 → C001-T-143 and C001-T-139 →
C001-T-144 and adds the edge C001-T-144 → C001-T-139 (the counted runs of C001-T-139 run on its
restoring commit, made after C001-T-144 is reported done, or on the head after a reset; since
Round 27, `10-strategy.md` §4.8). The plan update for the CLI
session additions and defects D-052 to D-054 (10-spec questions-log Rounds 48 to 51; 20-plan
questions-log Round 21) added six C001-M-07 tasks (+9): C001-T-139 at M for D-052, with the edges
C001-T-077, C001-T-085, C001-T-086, C001-T-088 and C001-T-137 → C001-T-139 and C001-T-139 →
C001-T-099, C001-T-142, C001-T-143, C001-T-144; C001-T-140 at L and C001-T-141 at M for the SDK
functions (the edges from C001-T-007, C001-T-018, C001-T-027 and C001-T-067 to C001-T-070 into
C001-T-140, then C001-T-140 → C001-T-141); C001-T-142 at L, C001-T-143 at L and C001-T-144 at M
for the CLI, each after C001-T-139, C001-T-140 and C001-T-141 (C001-T-144 through C001-T-142) and
the CLI tasks of C001-M-06 whose parts their scenarios use; and C001-T-140 to C001-T-144 →
C001-T-098 and → C001-T-099, which document and review them. The spec critic fixes of 10-spec
questions-log Round 52 add the edges C001-T-140 → C001-T-144 and C001-T-143 → C001-T-144, with no
estimate change (critical path paragraphs). C001-T-093 (D-053) and C001-T-096
(D-054) gain Targets and steps with no estimate or edge change. The plan update for D-051
(Q-d051-01 and Q-slownfr-01, 20-plan questions-log Rounds 19 and 20) added C001-T-138 at S (+0.5)
with the edges C001-T-069 → C001-T-138 (the C001-TS-0906 loop it renames; plan critic CR-86),
C001-T-102 → C001-T-138, C001-T-105 → C001-T-138 and C001-T-138 → C001-T-101; C001-T-090 and
C001-T-093 gain the `handoff.md` rule "NFR loop test names (Q-slownfr-01)" with no estimate or edge
change. The plan critic's re-review
of the sweep revision (CR-74; Q-sweepcli-01, 20-plan questions-log Round 18) added C001-T-137 at M
(+1) with the edges C001-T-085 → C001-T-137, C001-T-086 → C001-T-137, C001-T-087 → C001-T-137,
C001-T-106 → C001-T-137 and C001-T-137 → C001-T-101. The scenario sweep of
2026-12-06 raised C001-T-096 from M to L (+1) and added C001-T-136 at S (+0.5) with the edges
C001-T-034 → C001-T-136, C001-T-047 → C001-T-136 and C001-T-136 → C001-T-101. The critic's re-review of
that revision (10-spec Rounds 36 to 38: D-037, the rows moved from C001-T-133 to C001-T-134, the
repository-check rows of C001-T-135) changes no estimate and no edge (`10-strategy.md` §6). The
revision for defects D-012, D-013 and D-019 to D-036 (10-spec questions-log Rounds 29 to 35) narrowed C001-T-133 to
D-012, D-013, D-020 and the parenthesis drop (still M) and added C001-T-134 (path-resolution task,
Q-t133split-01) and C001-T-135 (read-path task, Q-readonlypaths-01) to C001-M-05 at L each (+4),
with the edges C001-T-133 → C001-T-134 → C001-T-135 and C001-T-134 → C001-T-085, C001-T-135 →
C001-T-085. The D-016 to D-018 revision
(10-spec Rounds 27 and 28) raised C001-T-070 from S to M (+0.5) and added no edge: the new
session's lock is taken in C001-T-067 with the lock of C001-T-031, which it already depends on.
Q-redirfix-01 (20-plan
questions-log Round 7, plan critic CR-23) added C001-T-133 to C001-M-05 at M (+1), with the edges
C001-T-130 → C001-T-133 and C001-T-133 → C001-T-085. Plan critic CR-25 added the edge C001-T-030 →
C001-T-132. The Round 23 follow-up
(`10-strategy.md` §4.4) moved the flag scenarios of C001-T-078 that need a real run to C001-T-079,
C001-T-081 and C001-T-087, lowered C001-T-078 from L to M (−1) and added the edges C001-T-029 →
C001-T-079 and C001-T-073 → C001-T-087; C001-T-130 keeps M with the ask-rule change. The spec revision of
2026-12-02 (`10-strategy.md` §4.4) added C001-T-125 to C001-T-132 to C001-M-04 (5 person-days);
its Rounds 21 and 22 and critic CR-43 to CR-51 raised C001-T-131 from M to L (+1: the WebSearch
error-block change of Q-websearcherr-01 and C001-TS-0692, C001-TS-0693) and added the edge
C001-T-085 → C001-T-087 (C001-TS-1253, C001-TS-1257 and C001-TS-1335 moved from C001-T-078 to
C001-T-087). The plan re-review (critic
CR-12 and CR-14) added C001-T-113 to C001-T-124 and re-estimated C001-T-029, C001-T-042, C001-T-047,
C001-T-050, C001-T-067, C001-T-071 and C001-T-095. The fix verification (critic CR-19 and CR-20)
re-estimated C001-T-032 and C001-T-033 (M to S), C001-T-036 (S to L), C001-T-056 and C001-T-081 (M
to L) and added the edge C001-T-119 → C001-T-044; the sizing rule is in `10-strategy.md` §6.

## Critical path
Longest chain of dependent tasks by estimate (S = 0.5, M = 1, L = 2 days): 44.5 days since
C001-T-139 rose to L for the D-052 recurrence, unchanged by the D-057 fix (C001-T-145, C001-T-146;
the two paragraphs before the C001-T-100 note); 43.5
days from the D-055 reorder until then; 44.5 days from the plan update for the
CLI session additions and D-052 until then, unchanged by the spec critic fixes of 10-spec
questions-log Round 52; 41.5 days
from the scenario sweep of 2026-12-06, which raised C001-T-096 to L, until then; 40.5 days from
the D-043 edge C001-T-081 → C001-T-084 until the sweep (39.5 before), unchanged by D-046,
C001-T-137 and C001-T-138 (see the D-043, D-046, sweep, C001-T-137 and C001-T-138 paragraphs of
this section). It is a dependency view only: with one implementer the calendar is the sum of all
estimates.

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
17. C001-T-081 — json and JSON-lines output (L)
18. C001-T-084 — Line-based conversation (L)
19. C001-T-085 — Permission prompts (L)
20. C001-T-087 — Session flags, exit codes (L)
21. C001-T-086 — Trust prompts (L)
22. C001-T-137 — CLI harness rules, revised scenarios (M)
23. C001-T-142 — CLI --list-sessions (L)
24. C001-T-144 — CLI session line (M)
25. C001-T-139 — Windows CLI test hangs, D-052 (L)
26. C001-T-099 — Release reviews (M)
27. C001-T-101 — Archive change (S)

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
slack. C001-T-056 at L ends on day 15.5, so its re-estimate does not touch the chain. C001-T-081 at
L ends on day 29 and was off the chain until D-043 put it before C001-T-084 (last paragraph). The other added edges and tasks are off the chain:
- edges: C001-T-029 → C001-T-025, C001-T-030 → C001-T-024, C001-T-086 → C001-T-085, C001-T-046 →
  C001-T-035, C001-T-047 → C001-T-036, C001-T-119 → C001-T-044 (C001-T-119 ends on day 27, a leaf
  before C001-T-101);
- tasks: C001-T-113 to C001-T-122 and C001-T-124, each a leaf before C001-T-101 except C001-T-115 and
  C001-T-117, which lead to C001-T-099 (`60-test-plan.md` §11 item 46: they run C001-TS-02023,
  C001-TS-02025 and C001-TS-01099 of its `verified_by`). These two cross-milestone edges point
  forward (C001-M-02 to C001-M-07); the longest chain through them reaches C001-T-099 after 18 days,
  against 38 days on the chain above, so the critical path does not change.

The spec revision of 2026-12-02 does not move the chain. Its tasks are leaves before C001-T-101;
on the same day count the latest ends on day 27.5 (C001-T-129 after C001-T-119), then C001-T-131
on day 27 (after C001-T-066, at L since Rounds 21 and 22), C001-T-130 on day 26 (after
C001-T-046), C001-T-128 on day 21.5 (after C001-T-065), C001-T-132 on day 18.5 (after C001-T-030,
which ends on day 18; plan critic CR-25), C001-T-127 on day 18.5, and C001-T-125 and C001-T-126
earlier, against 39 days before C001-T-101 on the chain above. The resumed tasks keep their estimates; C001-T-046 gains a comment-only step
(critic CR-48). Under serial milestones the calendar still grows by their 6 days, because they
run before C001-M-05.

The edge C001-T-085 → C001-T-087 (Q-clistarrule-01: the unattended CLI runs) is off the chain:
C001-T-085 ends on day 32 (after C001-T-084 on day 30), so C001-T-087 starts on day 32 instead of
day 29 and ends on day 34, a leaf before C001-T-101 (day 39). C001-T-085 comes before C001-T-087
in the hand-off list already.

The Round 23 follow-up does not move the chain either. C001-T-029 ends on day 16.5 and C001-T-073 on
day 23, so the edge C001-T-029 → C001-T-079 (C001-T-079 starts on day 25) and the edge C001-T-073 →
C001-T-087 (C001-T-087 starts on day 32) add no wait. C001-T-078 at M ends on day 10 instead of 11,
before C001-T-079 starts. Both new dependencies lie in earlier milestones and come earlier in the
hand-off list.

C001-T-133 (Q-redirfix-01) does not move the chain. It starts after C001-T-130 on day 26 and ends
on day 27. C001-T-085 waits for C001-T-084 until day 30, so the edge C001-T-133 → C001-T-085 adds no
wait. In the hand-off list C001-T-133 follows C001-T-076 and comes before C001-T-134,
C001-T-135 and C001-T-077. Under serial milestones its 1 day adds to the calendar. A wait for the re-approval of
its spec revision past the end of C001-T-076 also adds to the calendar (C001-RISK-029).

C001-T-134 and C001-T-135 (Q-t133split-01, Q-readonlypaths-01) do not move the chain either.
C001-T-134 (L) starts after C001-T-133 on day 27 and ends on day 29; C001-T-135 (L) ends on day 31.
C001-T-085 now starts on day 31 instead of day 30 and ends on day 33, so C001-T-086 and C001-T-087
end on day 35 and C001-T-106 on day 34, all before C001-T-101 starts on day 39. The order
C001-T-134 before C001-T-135 follows the shared code of C001-IF-011 §11. In the hand-off list both
follow C001-T-133 and come before C001-T-077. Under serial milestones their 4 days add to the
calendar; an overrun of either adds too (C001-RISK-031). The re-review (D-037 and the moved rows)
keeps both at L and C001-T-133 at M, so these days and the critical path of 39.5 days stand.

The D-016 to D-018 revision does not move the chain. C001-T-070 at M ends half a day later.
Its only dependant is C001-T-101, which starts on day 39, and C001-T-070 ends long before:
C001-T-068, its only dependency, follows C001-T-027 (day 14) and C001-T-067. The scenario moves
change no edge. C001-T-069, C001-T-074 and C001-T-067 keep their estimates.

The D-043 revision (Q-t081placement-01, 20-plan questions-log Round 11) adds the edge C001-T-081 →
C001-T-084: C001-TS-1216 needs the `json` renderer of C001-T-081 and the conversation loop of
C001-T-084. C001-T-081 (L) ends on day 29, after C001-T-083 (M), which ends on day 28, so it
replaces C001-T-083 on the chain above and the chain grows by 1 day, from 39.5 to 40.5. From
C001-T-084 on, every task of the chain ends one day later than the day numbers of the paragraphs
above: C001-T-084 on day 31, C001-T-088 on day 32, C001-T-099 on day 40 and C001-T-101 on day 40.5.
Off the chain, C001-T-085 still starts on day 31 (C001-T-135 and C001-T-084 both end then), so
C001-T-086, C001-T-087 and C001-T-106 keep their days, now with one more day of slack before
C001-T-101. The comparisons of the earlier paragraphs keep their margins. The calendar, which is
the sum of the estimates, does not change, and C001-T-081 is already built (e48a65e). C001-T-083
stays a dependency of C001-T-084 with one day of slack. The D-044 follow-ups (20-plan
questions-log Round 12 included) add no edge and change no estimate.

The D-046 revision (20-plan questions-log Rounds 13 to 15) adds one edge, C001-T-087 → C001-T-086
(C001-T-086 depends on C001-T-087 for the warning sink; Q-t086edge-01), and changes no estimate.
C001-T-087 still ends on day 35. C001-T-086 now starts there and ends on day 37 instead of day 35,
with C001-T-101 as its only dependant, which starts on day 40; so it stays off the chain with three
days of slack, and the critical path stays at 40.5 days. With 130 for C001-TS-1289 (D-047) no edge
C001-T-087 → C001-T-088 is added, so C001-T-088 keeps day 32. The scenario moves to C001-T-085,
C001-T-086 and C001-T-106 add no edge: each of them already has C001-T-084 in its closure.

The plan update for the scenario sweep of 2026-12-06 (`10-strategy.md` §6) changes the chain in
one place. C001-T-096 rises from M to L: the gateway, the approval probe, the shared $80 ceiling
with its spend ledger and the isolated oracle setup (SW-C-02, SW-C-03, SW-C-05). It lies on the
chain, so every later task of the chain ends one day later: C001-T-096 on day 34, C001-T-099 on
day 41 and C001-T-101 on day 41.5. The chain grows from 40.5 to 41.5 days; the calendar grows by
the same day. C001-T-107 and C001-T-108 (L each, after C001-T-096) end on day 36, against day 40
for C001-T-112, so they stay off the chain. The new C001-T-136 (S) follows C001-T-034 and
C001-T-047, which end before day 25, and has C001-T-101 as its only dependant, so it is off the
chain with many days of slack. The scenario drops of C001-T-089 to C001-T-093 and the other sweep
rows add no edge.

C001-T-137 (M; plan critic CR-74, Q-sweepcli-01) is off the chain, and the critical path stays at
41.5 days. Of its four dependencies, C001-T-086 ends last, on day 37 (D-046 paragraph); C001-T-106
ends on day 34, C001-T-085 on day 33 and C001-T-087 on day 35. So C001-T-137 runs on days 37 to 38.
Its only dependant, C001-T-101, starts on day 41 after C001-T-099, which leaves 3 days of slack.
The calendar, the sum of the estimates, grows by its 1 day. D-050 (Q-d050-01, "Accept as built")
changes no edge and no estimate.

C001-T-138 (S; D-051, Q-d051-01, Q-slownfr-01) is off the chain, and the critical path stays at
41.5 days. Its dependencies end early: C001-T-102 on day 4, C001-T-105 on day 14.5, after
C001-T-027 on day 14, and C001-T-069 (L) on day 23, after C001-T-034 on day 21 (the settings line
above). So in the dependency view C001-T-138 ends on day 23.5, and its only dependant, C001-T-101,
starts on day 41. The edge C001-T-069 → C001-T-138 (plan critic CR-86) moves no chain task:
C001-T-069 is done and already precedes C001-T-101 through C001-T-087. Under serial milestones
C001-T-138 runs after C001-T-137 and after rollout steps 2 and 3 of C001-M-06 (0fcc8bc), before
the step 1 check, the merge of #11 and the tag (step 4; `75-rollout.md`, "C001-M-06 pre-release";
`handoff.md`, rule "Real-API test names (D-051)"). The calendar grows by its half day.

The plan update for the CLI session additions and D-052 (10-spec questions-log Rounds 48 to 51;
20-plan questions-log Round 21; `10-strategy.md` §6) moves the chain. The new chain leaves the old
one after C001-T-084 (ends on day 31) and runs through the CLI prompt tasks: C001-T-085 ends on day
33, C001-T-087 on day 35, C001-T-086 on day 37 and C001-T-137 on day 38 (their days of the D-046
and C001-T-137 paragraphs above). C001-T-139 (M) depends on C001-T-137 and ends on day 39.
C001-T-142 (L) waits for C001-T-139 and ends on day 41, C001-T-144 (M) after it on day 42,
C001-T-098 (M), which now documents both, on day 43, C001-T-099 on day 44 and C001-T-101 on day
44.5. The chain grows from 41.5 to 44.5 days. The other new tasks are off it:
- C001-T-140 (L) follows C001-T-069, which ends on day 23, and ends on day 25; C001-T-141 (M) ends
  on day 26, long before C001-T-142 starts on day 39;
- C001-T-143 (L) ends on day 41, like C001-T-142, one day before C001-T-098 starts;
- the old chain through C001-T-088 (day 32), C001-T-096 (day 34), the evaluation and C001-T-112
  (day 40) now reaches C001-T-099 three days before C001-T-098 is done, so it has 3 days of slack.

Without the edge C001-T-139 → C001-T-142 the chain would be one day shorter (43.5 days); the edge
stayed because the listing's Windows scenarios run in the harness whose hangs C001-T-139 removes
(D-052), until the D-055 reorder removed it (last paragraph before the C001-T-100 note). The calendar, the sum of the estimates, grows by the 9 days of the six tasks, from 191 to
200 working days. Under serial milestones and the order of `handoff.md` at that time, C001-T-139
ran after C001-T-093 and C001-T-094 and the five feature tasks after C001-T-096, so their days add
to the calendar of C001-M-07 whatever the dependency view says.

The plan update for the spec critic fixes CR-127 to CR-139 (10-spec questions-log Round 52:
Q-cliexitid-03, Q-d054-02; 20-plan questions-log Round 22: Q-cievidence-01; `60-test-plan.md`
§11 item 86) changes no estimate and adds two edges into C001-T-144, both off the chain:
- C001-T-140 → C001-T-144: the read-back check of a new session calls `recent_exchanges`
  (Q-cliexitid-03). C001-T-140 ends on day 25 and was already in the closure through C001-T-142;
- C001-T-143 → C001-T-144: C001-T-143 builds the `pty` mixed modes and the `mock-api` hold step
  that C001-T-144's scenarios use (`60-test-plan.md` §2 `pty` row). C001-T-143 ends on day 41,
  like C001-T-142, so C001-T-144 still starts on day 41 and ends on day 42.

C001-T-144 keeps M at 9 scenarios (C001-TS-1381 and C001-TS-1383 added), C001-T-142 keeps L at 24
(C001-TS-1382), C001-T-141 keeps M at 7 (C001-TS-0977), C001-T-143 keeps L with the harness
extensions, and C001-T-096 keeps L with the thinking removal; C001-T-139 keeps its 10 clean runs.
The critical path stays at 44.5 days and the calendar at about 200 working days.

The D-055 reorder (Q-d055-01, 20-plan questions-log Round 24; `10-strategy.md` §4.7) moves the
chain. The edges C001-T-139 → C001-T-142, C001-T-139 → C001-T-143 and C001-T-139 → C001-T-144 are
removed, and the edge C001-T-144 → C001-T-139 is added, with no estimate change:
- C001-T-142 (L) and C001-T-143 (L) now start after C001-T-137, which ends on day 38, and both end
  on day 40; C001-T-144 (M) ends on day 41;
- C001-T-098 (M) ends on day 42, C001-T-099 (M) on day 43 and C001-T-101 (S) on day 43.5, so the
  chain falls from 44.5 to 43.5 days, as the paragraph on the edge C001-T-139 → C001-T-142 above
  foresaw;
- C001-T-139 (M) now follows C001-T-144 and ends on day 42, like C001-T-098, before C001-T-099,
  which depends on both. The chain C001-T-144 → C001-T-139 → C001-T-099 is as long as the chain
  through C001-T-098 listed above, so either can stand in the list;
- C001-T-140 (day 25) and C001-T-141 (day 26) keep their days, and the evaluation chain still
  reaches C001-T-099 on day 40, now with 2 days of slack.

The calendar, the sum of the estimates, stays at about 200 working days. In the schedule, the 10
counted runs of C001-T-139 step 4 run one after another with no commit on the branch (C001-T-139,
"Counted runs"), so their CI time adds to the calendar of C001-M-07 whatever the dependency view
says.

The D-052 recurrence (Q-d052recur-01, Q-d052windows-01, 20-plan questions-log Rounds 26 and 27;
`10-strategy.md` §4.8) raises C001-T-139 from M to L and changes no edge:
- C001-T-139 (L) still follows C001-T-144, which ends on day 41, and now ends on day 43. C001-T-098
  (M) ends on day 42. C001-T-099 (M) depends on both, so it runs on days 43 to 44, and C001-T-101
  (S) ends on day 44.5;
- the chain C001-T-144 → C001-T-139 → C001-T-099 → C001-T-101 is now the longest, at 44.5 days,
  and replaces C001-T-098 in the list above; the chain through C001-T-098 has 1 day of slack, and
  the evaluation chain (C001-T-099 reachable on day 40) has 3;
- in the schedule, C001-T-139's first commit (the Windows CLI job) and its steps 2 and 3 run before
  C001-T-140, and only step 4 (the restoring commit and the counted runs) runs after C001-T-144.
  The dependency view keeps the whole task after C001-T-144 because the edge binds its `done`
  report.

The calendar, the sum of the estimates, grows by 1 day to about 201 working days.

The D-057 fix (`10-strategy.md` §4.9) does not move the chain, which stays at 44.5 days:
- C001-T-145 (M) follows C001-T-050, which ends on day 23 after C001-T-034 (day 21), and ends on
  day 24; C001-T-030 (day 18) and C001-T-049 end earlier;
- C001-T-146 (L) follows C001-T-090, which ends on day 33 after C001-T-088 (day 32), and ends on
  day 35; C001-T-134 (day 29) and C001-T-145 (day 24) end earlier;
- C001-T-139 still starts after C001-T-144 on day 41, so the new edge C001-T-146 → C001-T-139 has
  6 days of slack.

In the schedule, C001-T-145 and C001-T-146 run after C001-T-144 (the order of `handoff.md`), and
C001-T-139's closing count of 100 Windows jobs runs after them, before its restoring commit:
their 3 days and the CI time of the count (each job the full Windows test step under load since
Q-d057count-01, 20-plan questions-log Round 31: about one working day) add to the calendar of
C001-M-07 whatever the dependency view says. The calendar grows by 3 days to about 204 working days.

The plan update of 2026-12-08 (`10-strategy.md` §4.10: the Windows reader of C001-T-139 step 3,
C001-ADR-015) does not move the chain, which stays at 44.5 days by estimate: C001-T-139 keeps L
and no edge changes. In the schedule, its 8 h step-2 box (Q-d052stop-02) and its 2-day step-3 box
(Q-d052fix-01) run before its closing count and add about 3 working days to the calendar of
C001-M-07 outside the estimates. The calendar grows to about 207 working days.

The plan update of 2026-12-09 (`10-strategy.md` §4.12: D-065, D-066, O1 and O2) does not move
the chain, which stays at 44.5 days. It adds no edge, and the one estimate change, C001-T-072 from
M to L for the D-066 follow-up, lies off the chain:
- C001-T-072 starts on day 14, after C001-T-027 (C001-T-048 ends on day 8 and C001-T-067 on day
  9), and now ends on day 16 instead of 15;
- C001-T-074 (L) then ends on day 18 instead of 17, C001-T-076 (M) on day 19; C001-T-073 still
  starts on day 21 after C001-T-034 and ends on day 23, and C001-T-079 still starts on day 25, so
  no task of the chain moves;
- C001-T-096 waits for C001-T-088 (day 32), long after C001-T-076.

The calendar, the sum of the estimates, grows by 1 day to about 208 working days. The follow-up
rows of C001-T-018 and C001-T-091 and the re-review of C001-T-099 change no estimate.
C001-T-112's 2 days were not used (no rework needed), which the dependency view does not show.

C001-T-100 lies on this chain: its calendar allowance for the spec critic review and the G2 and G3
re-approvals (`10-strategy.md` §6) adds to the calendar when it exceeds the 4 days of C001-T-006 to
C001-T-008 that the hand-off orders after it; under serial milestones, no C001-M-02 task starts
before it is done (C001-RISK-014).
