# Parity notes

Differences between oxigent and the reference implementations it ports (constitution
Principle 1, DOD-G-07, C001-CON-03).

| Reference | Version |
|---|---|
| TypeScript Claude Agent SDK (`@anthropic-ai/claude-agent-sdk`) | 0.3.332 |
| Claude Code CLI (oracle for `@oracle` scenarios, C001-DOD-013) | 2.1.332 |

Each section lists, for one capability, the behaviour that differs from the reference or the
outcome of an `@oracle` run. Status is `match` or `parity note`.

## C001-CAP-01 — Query API and agent loop

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-02 — Model client and authentication

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-03 — Tool framework and custom tools

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-04 — File and search tools

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-05 — Bash tool

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-06 — Web tools

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-07 — Permissions

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
| C001-REQ-0757 | Permission values in camelCase: `toolName`/`ruleContent`, `addRules`, `replaceRules`, `removeRules`, `setMode`, `addDirectories`, `removeDirectories`, destinations `projectSettings`, `localSettings`, `userSettings` and `cliArg` | snake_case: `tool_name`/`specifier`, `add_rules` … `remove_directories`, `project_settings`, `local_settings`, `user_settings`; no `cliArg`; the camelCase spellings are rejected. `mode` keeps `acceptEdits` | parity note | C001-IF-002 §6, Q-permjson-01 (D-001), C001-T-007 |

## C001-CAP-08 — Settings and workspace trust

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-09 — Sessions

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-10 — Context compaction

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-11 — System prompt and project context

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|

## C001-CAP-12 — CLI app

| ID | Reference behaviour | oxigent behaviour | Status | Source |
|---|---|---|---|---|
