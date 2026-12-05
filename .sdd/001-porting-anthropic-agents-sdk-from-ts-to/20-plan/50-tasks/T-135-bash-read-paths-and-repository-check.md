---
id: "C001-T-135"
title: "Read-only Bash paths: hidden inputs, directory changes, option spellings, repository check and Windows names"
change: "CHG-001"
phase: 20-plan
artifact: plan/task
milestone: "C001-M-05"
status: done
depends_on: [C001-T-134]
implements: [C001-REQ-0730, C001-REQ-0734, C001-REQ-0735, C001-REQ-0736, C001-REQ-0738, C001-REQ-0740, C001-REQ-0742, C001-REQ-0749]
satisfies_ac: [C001-AC-0730.1, C001-AC-0734.1, C001-AC-0735.1, C001-AC-0738.1, C001-AC-0742.1]
verified_by: [C001-TS-07521, C001-TS-07528, C001-TS-07529, C001-TS-07530, C001-TS-07531, C001-TS-07532, C001-TS-07533, C001-TS-07536, C001-TS-0756, C001-TC-114, C001-TC-115, C001-TC-116, C001-TC-039]
components: [C001-COMP-005, C001-COMP-012]
risk_refs: [C001-RISK-006, C001-RISK-029, C001-RISK-031]
estimate: L
report: { commit: 377c966, completed_at: 2026-12-05, notes: "Done (377c966; CI green on the three platforms). Test-first on the code as built (Windows): TS-07521 rows 1-6 failed (asked, not denied), rows 7-8 already passed; TS-07528 rows 1-5, 7-10, 13-15 ran silently and rows 16-17 got suggestions (rows 6, 11, 12 already asked); TS-07529 all 5 rows already passed; TS-07530 rows 1, 2, 4 had no suggestion and row 3 lacked Edit(/src/out.txt); TS-07531 rows 1-4 and 6-12 ran silently, row 5 (sort -T /tmp) already asked since /tmp was read as an outside operand, rows 13-15 passed; TS-07532 rows 4-12 ran without the callback (rows 1-3 passed), but the red result of row 9 is invalid: the test removed GIT_DIR with env_unset, which applies after the env option (fixed before the fix ran); TS-07533: W/marker APPEARED and the callback was never asked (git -C x status ran silently); TS-07536 rows 1, 2, 4, 5 failed (row 1 created .claude), rows 3 and 6 passed; TS-0756 D-034 rows failed. The T-134 matcher module test now expects the Kind::FileTests entry of a plain [[ -f x ]] (still no construct). The repository check reads the file system only; the recording proxy saw no request in any TS-07532 row." }
---

# C001-T-135 — Read-only Bash paths: hidden inputs, directory changes, option spellings, repository check and Windows names

## Intent

Close the defects that C001-IF-011 §11 gives to the read-path task (Q-readonlypaths-01, 10-spec
questions-log Round 34; Q-bashgapsfix-01 and Q-gitconfig-01, Round 35): D-026, D-029, D-033,
D-034 and D-035. After this task a command is read-only only when the check sees every file it
reads: no bare `xargs`, file-naming options as path operands, relative paths resolved against
every directory the shell can be in, options recognised in every spelling, git only in a normal
repository; on Windows paths are checked as Windows opens them; and the shell start-up files
`.bash_aliases` and `.bashrc.d/` are protected.

- **Defects and spec sections (C001-IF-011 §11):** D-026 §4.3 item 2 "`xargs`", §5 table (third and fourth columns), "Implicit operand", "File tests of `[[ … ]]`", "Inputs the analysis does not see", "Directory changes", §8 first bullet; D-029 §4.3 "Spellings of wrapper options", §5 "Spellings of options", fourth column of the §5 table, `rg --files` operands; D-033 §8 "Text of the forms" (name normalisation), §6; D-034 §6; D-035 §5 "Repository check" (item 3: a `.git` directory without `HEAD` does not end the walk, critic CR-84; item 5: includes, critic CR-86), §7. Each section's code note names the as-built symbols this task changes.
- **Architecture:** the D-026 and D-035 entries of architecture §6.2 (possible directories, not one; a `cd` target must exist; a `HEAD` entry marks a repository folder; allow rules keep stripping `xargs`).
- **Tests first (C001-IF-011 §11):** the rows that D-026 and D-029 describe, rows 1 to 12 of C001-TS-07531 among them, fail on the code as built (C001-TC-114 note); they are written and run before any fix. The test-first run of C001-TS-07533 on the code as built records that `W/marker` appears (the `core.fsmonitor` program runs; C001-TC-115, critic CR-85).
- **Scenarios:** 8 new (C001-TS-07521, C001-TS-07528 to C001-TS-07533, C001-TS-07536) and the two D-034 rows of C001-TS-0756 (`/home/u/.bash_aliases`, `/home/u/.bashrc.d/10-path.sh`), in C001-TC-114 to C001-TC-116 and the C001-T-135 extension of C001-TC-039 (`60-test-plan.md` §4.3, §4.5). The re-review adds data, not scenarios (§11 item 72): rows 8 and 10 to 12 of C001-TS-07532 (a `file://` partial clone; an empty `.git/` beside `HEAD`, critic CR-84; `[includeIf …]` and `[include]` in `W/.git/config`, critic CR-86) and the `core.worktree` and `HEAD` content of C001-TS-07533 (critic CR-85).
- **Order:** after C001-T-134, which changes the same functions first (C001-IF-011 §11 "Shared code": `model.rs` › `wrapper_len`, `readonly.rs` › `read_only_operands`, `redirect.rs` › `file_accesses`, `engine.rs` › `Inner::operand_path`; the adapter, except the loop and function-body marks and the file-test operands of `[[ … ]]` added here). Row 3 of C001-TS-07530 expects the Read or Edit rule of a redirection target (C001-T-133), and the directory changes resolve operands that C001-T-134's `~` and mount rules already map.
- **Size:** L (8 scenarios and 2 rows, but a large implementation: directory tracking with a new gate input, option spellings over the whole §5 table, the repository walk and the Windows name rules; C001-RISK-031).
- **DoD:** C001-DOD-007.

## Targets

| Kind | Target | Change |
|---|---|---|
| modify | `crates/oxigent-core/src/permission/gate.rs` › `GateRequest` | Carries the Bash tool's start directory with each Bash permission check (D-026) |
| modify | `crates/oxigent-core/src/tools/dispatch.rs` › `ToolHandler` | A method with a default that returns no directory, which the gate reads for `GateRequest`; the Bash tool's handler answers it from `ShellState` (D-026, critic CR-41). The public `Tool` trait (`crates/oxigent/src/tool.rs`) does not change |
| modify | `crates/oxigent-tools/src/bash/shell_state.rs` › `ShellState` (C001-COMP-012) | Gives the session's current directory to the Bash tool's `ToolHandler` method above, for the gate request (D-026) |
| modify | `crates/oxigent-core/src/permission/bash/adapter.rs` › `Walker::compound`, `test_expr` | Marks each subcommand that stands in a loop or function body; the file-test operands of `[[ … ]]` as path operands (D-026) |
| modify | `crates/oxigent-core/src/permission/bash/model.rs` › `wrapper_len` | Every wrapper option spelling of §4.3 (D-029); a mark on a subcommand from which a bare `xargs` was stripped, which is never read-only and whose `tee` operands cannot be resolved (D-026) |
| modify | `crates/oxigent-core/src/permission/bash/readonly.rs` › `read_only_operands`, `without`, `after_pattern`, `find`, `git` | Options of the third and fourth columns of §5, the implicit operand `.`, the file tests of `test` and `[` (D-026); grouped one-letter options, attached values, unique long-option prefixes; the exclusions `rg --hostname-bin`, `tree -R`, `file -C`, `sort -T`, git `--bare`; `rg --files` operands as paths (D-029) |
| modify | `crates/oxigent-core/src/permission/bash/redirect.rs` › `file_accesses` | A `tee` run by a bare `xargs` has a target that cannot be resolved; relative targets resolved against the possible directories (D-026; C001-IF-011 §4.6 "`tee` run by `xargs`", "Relative targets") |
| modify | `crates/oxigent-core/src/permission/engine.rs` › `Inner::operand_path`, `Inner::operand_inside` | Relative paths resolved against the start directory and every directory change before them; an unresolvable change (`cd -`, a stack entry, two operands, a non-literal or missing target, a relative target under a session `CDPATH`, after another change, or in a loop or function body) makes later relative paths unresolvable (D-026) |
| add | `crates/oxigent-core/src/permission/engine.rs` › repository check | Items 1 to 7 of §5 "Repository check" for each `git` subcommand the words leave read-only, from every start directory and with the session environment (C001-IF-001 §11), on the blocking pool; no git process. The walk tests `.git` before the directory itself, and a `.git` directory without `HEAD` does not end it: the directory that holds it is then tested for `HEAD` (item 3, critic CR-84). The partial-clone test of item 5 also finds `[include` in `config` or `config.worktree`, without regard to case, so `[includeIf …]` and `[include]` sections make the subcommand not read-only (critic CR-86) (D-035) |
| modify | `crates/oxigent-core/src/permission/path.rs` › `lexical`, `resolved` | On Windows, stream suffixes and trailing dots and spaces removed from each component, in both forms (D-033) |
| modify | `crates/oxigent-core/src/permission/protected.rs` › protected names, `is_protected_text` | `.bash_aliases` and `.bashrc.d/` added (D-034); names compared after the D-033 normalisation |
| add | `crates/oxigent-core/src/permission/**` › `#[cfg(test)]` modules | Module-level checks: a test per wrapper and spelling, per added exclusion and per §5 option row; possible-directory sets per directory-change form; the repository walk per folder layout, an empty `.git/` beside `HEAD` among them (CR-84); the include test per spelling (`[include]`, `[includeIf "…"]`, other case) in `config` and `config.worktree` (CR-86); each Windows name form; each new protected name |
| add | `crates/oxigent-core/tests/bash_read_paths.rs` | C001-TC-114: C001-TS-07521, C001-TS-07528 to C001-TS-07531 |
| add | `crates/oxigent-it/tests/git_repo_check.rs` | C001-TC-115: C001-TS-07532 (rows 1 to 12, the `file://` partial clone of row 8, the empty `.git/` of row 10 and the includes of rows 11 and 12 included) and C001-TS-07533 (`x/config` with `core.worktree` naming `W/x` and `core.fsmonitor` naming the marker script, `x/HEAD` holding `ref: refs/heads/main`) with the real `git` and the `net` recording proxy |
| add | `crates/oxigent-tools/tests/write_windows_names.rs` (`#[cfg(windows)]`) | C001-TC-116: C001-TS-07536 with the real Write tool |
| modify | `crates/oxigent-core/tests/working_dirs.rs` | The two D-034 rows of C001-TS-0756 under the `workspace` home (the C001-T-135 extension of C001-TC-039) |

## Preconditions

- C001-T-134 done; through it C001-T-133 is done.
- C001-M-04 exit met: C001-T-048, C001-T-052 and C001-T-122 are done (the shell location, the Bash tool's shell state and its start-directory check, which this task reads; critic CR-42).
- The spec revision for D-012, D-013 and D-019 to D-037 is approved (G2 and G3), as for C001-T-133.
- `git` on `PATH` of every runner; Git for Windows' `sh` on `win-gb` for the fsmonitor script of C001-TS-07533.

## Step outline (no production code)

1. **Tests first.** Write C001-TS-07521, C001-TS-07528 to C001-TS-07533, C001-TS-07536, the two C001-TS-0756 rows and the module-level checks with the data of `60-test-plan.md` §4.3 and §4.5; run them and record the rows that fail on the code as built (rows 1 to 12 of C001-TS-07531 among them). For C001-TS-07533, record in the task report that on the code as built `W/marker` appears (git runs the `core.fsmonitor` program of the folder that `core.worktree` ties to `W/x`); if it does not appear, record what ran instead and raise a defect against the scenario before step 6, rather than changing its data.
2. **Start directory in the check:** pass the Bash tool's session directory (C001-COMP-012, `ShellState`) with each Bash permission check through `GateRequest`, as the D-026 code note of C001-IF-011 §5 states: the gate asks the tool's `ToolHandler` for it through a method whose default returns no directory, which only the Bash tool's handler answers; the public `Tool` trait stays as it is. Where the spec does not say which directory applies, raise a defect; do not pick one in code.
3. **D-029:** recognise every option spelling of §4.3 and §5 in `wrapper_len` and in the read-only table checks; add the new exclusions and the `rg --files` operands.
4. **D-026, inputs not seen:** mark the `xargs` subcommands; add the third- and fourth-column options, the implicit operand and the file tests of `test`, `[` and `[[ … ]]` (the last through the adapter).
5. **D-026, directory changes:** have the adapter mark loop and function bodies; compute the possible directories over the subcommands in text order and resolve each relative operand against all of them; apply the unresolvable cases of §5 "Directory changes", `CDPATH` taken from the session environment.
6. **D-035:** run the repository check for each read-only `git` subcommand from each start directory, in the order of §5 "Repository check":
   - no `GIT_DIR` or `GIT_COMMON_DIR` in the session environment (item 1); start directories with the `-C` options applied (item 2);
   - the walk (item 3): at each directory, first the `.git` test (the directory is a `.git` holding `HEAD`, or holds a `.git` file, link, or directory holding `HEAD`), then the directory itself (`HEAD` in it: not read-only), then the parent. A `.git` directory without `HEAD` does not end the walk; the directory that holds it is tested next, so an empty `x/.git/` beside a written `x/HEAD` makes `git -C x status` not read-only (critic CR-84, row 10 of C001-TS-07532). Names compare under the case rule of §6, on Windows after the D-033 normalisation of step 7;
   - the git and common directory below a `.git` component in one of their two forms (item 4);
   - item 5: no `promisor`, `partialclone` or `[include` in `config` or `config.worktree`, compared without regard to case, so `[includeIf "gitdir:…"]` and `[include]` both count (critic CR-86, rows 11 and 12), and no `*.promisor` file in `objects/pack/`; an unreadable file makes the subcommand not read-only;
   - no redirection or `tee` target named `HEAD` in the same command (item 6); `--bare` excluded; one walk per check, off the session task (item 7).
   After this step C001-TS-07533 passes: `x` holds `HEAD`, so `git -C x status` is not read-only and reaches the callback before git runs, and `W/marker` does not exist when the callback is asked.
7. **D-033 and D-034:** normalise Windows names in both forms before rules, protected paths and working-directory membership; add the two protected names.
8. Run the regression suites of the Verification list. C001-TS-0743 to C001-TS-0747, C001-TS-0752 to C001-TS-0761 and the scenarios of C001-T-133 and C001-T-134 still pass; a failure there is a defect in this change, not a reason to change those scenarios.

## Verification

- `cargo test -p oxigent-core --test bash_read_paths`
- `cargo test -p oxigent-it --test git_repo_check`
- `cargo test -p oxigent-tools --test write_windows_names` (Windows legs)
- `cargo test -p oxigent-core --test working_dirs`
- `cargo test -p oxigent-core --lib permission`
- `cargo test -p oxigent-tools --lib bash`
- `cargo test -p oxigent-core --test bash_rules --test bash_readonly --test bash_matching --test bash_nesting --test bash_readonly_eval --test bash_redirect_targets --test callback` (regression)
- `cargo test -p oxigent-it --test bash_shell_paths` (regression of C001-T-134's shell paths; on `win-gb` with the `gitbash_` tests, critic CR-41)

## Done when

- [ ] The task report records the rows that failed on the code as built, and that `W/marker` appeared in the test-first run of C001-TS-07533
- [ ] C001-TS-07521, C001-TS-07528 to C001-TS-07533 and C001-TS-07536 pass on their platforms (C001-TS-07536 on Windows, the junction row of C001-TS-07532 on `win-gb`), with the proxy's request count 0 after each C001-TS-07532 row, rows 10 to 12 included (C001-DOD-007)
- [ ] The module-level checks of the walk (an empty `.git/` beside `HEAD`, CR-84) and of the include test (`[include]`, `[includeIf …]`, CR-86) pass
- [ ] The two D-034 rows of C001-TS-0756 pass, and the rest of C001-TC-039 still passes
- [ ] The scenarios of C001-T-120, C001-T-133 and C001-T-134 still pass
- [ ] The repository check starts no git process and makes no network request
- [ ] The task is reported `done` with the commit, so that the conductor can close D-026, D-029, D-033, D-034 and D-035
- [ ] Progress reported
