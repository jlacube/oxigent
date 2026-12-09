# Dependency verification (C001-T-003)

Outcome of every "to verify" item of C001-ADR-001 to C001-ADR-010 and of the pseudo-terminal
candidates, checked on 2026-11-29 before any crate is added to the workspace. Each failed check
names the `10-strategy.md` §5 outcome rule applied.

**Method.** A scratch probe crate outside the workspace depends on every ADR crate with the
feature sets of `Cargo.toml` › `[workspace.dependencies]`. It resolves with the MSRV-aware resolver
at `rust-version = 1.98` and builds with `cargo +1.98 check` on Windows 11
(x86_64-pc-windows-msvc, ring included). API facts were checked in the crates' sources (paths
relative to `$CARGO_HOME/registry/src/<index>/`) and by small compile and run probes. RustSec state
comes from the advisory database used by `cargo deny` (last commit 2026-11-28). Linux and macOS
facts that need those systems were checked in source (`cfg` gates); CI builds the pinned set on
all three platforms as soon as a task adds a crate to a workspace member.

## Summary

| ADR | Crates (pinned) | Result | §5 rule applied | Open decision |
|---|---|---|---|---|
| C001-ADR-001 | reqwest 0.13.5, rustls 0.23.46, ring 0.17.14, rustls-platform-verifier 0.7.1 | pass; `use_preconfigured_tls` is deprecated in favour of `tls_backend_preconfigured` | names differ, behaviour the same | — |
| C001-ADR-002 | brush-parser 0.5.0 | pass; bash mode is `ParserOptions { posix_mode: false, sh_mode: false, .. }` | names differ, behaviour the same | `unsafe` count by grep, not `cargo geiger` (architect, C001-T-099) |
| C001-ADR-003 | process-wrap 11.0.0, nix 0.32.0 | pass; the Windows child starts suspended and is assigned to the job before it runs | — | — |
| C001-ADR-004 | jsonschema 0.63.2 | pass; no reqwest or resolver feature reachable; 65-case smoke sample green | — | `MIT-0` allowed (P-01, decision 1) |
| C001-ADR-005 | ~~htmd 0.7.0~~ → html5ever 0.40.1 (candidate B, C001-T-005) | htmd passed licence and API checks but **failed the C001-T-005 robustness gate** | fallback: own converter on `html5ever` under the same fixtures | superseding ADR by the architect |
| C001-ADR-006 | ignore 0.4.35, globset 0.4.22, grep-regex 0.1.15, grep-searcher 0.1.18, grep-matcher 0.1.10 | pass | — | — |
| C001-ADR-007 | lexopt 0.3.2 | pass; declares no `rust-version` | — | no `rust-version`: MSRV build counts (P-01, decision 2) |
| C001-ADR-008 | nix 0.32.0 | fail: `PathconfVar` has no case-sensitive variant on Apple targets | residual risk: macOS `case_rule_at` returns `Unknown` | stay on `Unknown` or revise C001-IF-011 §6 (P-01 at C001-T-100) |
| C001-ADR-009 | hyper 1.13.0, hyper-util 0.1.21, tokio-rustls 0.26.6, url 2.5.9, idna 1.1.0, encoding_rs 0.8.44 | pass; reqwest 0.13 has no full custom-connector hook, so candidate A stands | — | — |
| C001-ADR-010 | nix 0.32.0, crossterm_winapi 0.9.1, winapi-util 0.1.11 | fail: `crossterm_winapi` has no flush method | event-level drain (a safe read exists; a probe showed it also removes a partial line) | `crossterm_winapi`, `winapi-util` declare no `rust-version`: MSRV build counts (P-01, decision 2) |
| Pseudo-terminal | portable-pty 0.9.0, conpty 0.7.0, `nix` `pty` (not pinned: input to C001-T-103) | expectrl 0.9.0 fails `cargo deny` (RUSTSEC-2026-0441) | candidate C drops out | no candidate sends Ctrl+C or Ctrl+Break to a child through a safe API (C001-T-103) |

**Graph checks.** `cargo tree -d`: one version each of hyper, rustls, tokio-rustls, `nix`
(0.32.0) and `windows` (0.62.2); the remaining duplicates are build-time or unrelated (`darling`,
`syn`, `getrandom`, `hashbrown`, `windows-sys`, `r-efi`). `aws-lc-sys`, `aws-lc-rs`,
`openssl-sys` and `native-tls` are absent. `jsonschema` turns on `serde_json/float_roundtrip` for
the workspace (not the forbidden `arbitrary_precision`).

**`cargo deny check licenses bans advisories sources`** on the pinned set with the workspace
`deny.toml`: advisories, bans and sources ok. Licences: ok after P-01 allowed `MIT-0`
(`borrow-or-share` 0.2.4, via `jsonschema` → `referencing` → `fluent-uri`; decision 1 below). `CDLA-Permissive-2.0` (`webpki-root-certs`) appeared only for targets outside the supported
platforms; `deny.toml` now limits its graph to the supported targets.

**MSRV.** Every crate that declares a `rust-version` declares 1.96 or lower (the `grep-*` crates
declare 1.96, so the workspace MSRV can no longer go below 1.96); the pinned set builds on 1.98.

## Decisions by P-01 (2026-11-29)

1. **`MIT-0` licence** (`borrow-or-share`, required by `jsonschema`). The §5 row "licence outside
   the allow list" would have the architect supersede C001-ADR-004 with `boon`; MIT-0 is a
   permissive, OSI-approved licence, and the constitution forbids only copyleft. P-01's answer
   (verbatim): "Allow MIT-0 (Recommended)". `MIT-0` is in the `deny.toml` allow list; C001-ADR-004
   stands.
2. **Crates without `rust-version`** (htmd, lexopt, crossterm_winapi, winapi-util). §5 has no row
   for this case. P-01's answer (verbatim): "MSRV build counts (Recommended)": a crate without
   `rust-version` passes when it builds on the MSRV toolchain, which the `msrv` CI job checks on
   every pull request. All four build with `cargo +1.98 check`.

## Notes for C001-T-100

Collected from the sections below: the `encoding_rs` decoding API for WebFetch
(Q-webfetchcharset-01, C001-ADR-009), the Job Object assignment outcome (C001-ADR-003: suspended
start, no handshake needed), the macOS `Unknown` residual risk (C001-ADR-008) and the event-level
drain fallback (C001-ADR-010).

## Probe notes

Source paths below are relative to `$CARGO_HOME/registry/src/<index>/`. "probeC" is a separate scratch crate (`<scratch>/probeC`, same `Cargo.lock` as depprobe, versions pinned with `=`), built and run with `cargo +1.98` on Windows 11 x86_64-pc-windows-msvc. RustSec state comes from the local advisory DB used by `cargo deny` (`the local RustSec advisory DB`, last commit 2026-11-28 09:03 +0100). Workspace MSRV is 1.98 (`Cargo.toml:17`). The 1.89 value in C001-CON-17 is a lower limit for the workspace MSRV (file locking), not a ceiling for crates. The §5 rule fails only when a crate's `rust-version` is above 1.98.

## C001-ADR-001 — Messages API client and TLS crypto provider

Sources: `R` = `$CARGO_HOME/registry/src/<index>/`. Probe = `<scratch>/depprobe/src/main.rs` (compile-checks every API below and runs the `url` table), built with `cargo +1.98 run` on Windows MSVC: 0 errors, 0 deprecation warnings. RustSec state from the local advisory DB (`the local RustSec advisory DB`, last commit 2026-11-28) and `cargo deny check advisories` → `advisories ok`.

| Crate | Version pinned | Licence | rust-version | RustSec | Features |
|---|---|---|---|---|---|
| reqwest | 0.13.5 | MIT OR Apache-2.0 | 1.85.0 | none filed | `default-features = false`, `rustls-no-provider`, `stream` |
| rustls | 0.23.46 (minimum: see notes) | Apache-2.0 OR ISC OR MIT | 1.71 | 0.23.46 is the first version patched for RUSTSEC-2026-0346/0347/0348/0349 (and 0285 ≥ 0.23.45); none open at 0.23.46 | `default-features = false`, `ring`, `std`, `tls12`, `logging` |
| ring | 0.17.14 | Apache-2.0 AND ISC | 1.66.0 | RUSTSEC-2025-0009 patched ≥ 0.17.12; RUSTSEC-2025-0007 (unmaintained) withdrawn 2025-02-22; RUSTSEC-2025-0010 applies only to < 0.17 | (via rustls `ring`) |
| rustls-platform-verifier | 0.7.1 | MIT OR Apache-2.0 | 1.85 | none filed | default |
| rustls-webpki (transitive) | 0.103.17 | (not checked, transitive) | — | RUSTSEC-2026-0382 patched ≥ 0.103.16; resolved version is patched | — |
| hyper-rustls (transitive, via reqwest `__rustls`) | 0.27.10 | Apache-2.0 OR ISC OR MIT | 1.85 | none filed | — |
| hyper | 1.13.0 | MIT | 1.63 | old advisories only (≤ 2022, 0.14-era) | (ADR-009) |
| hyper-util | 0.1.21 | MIT | 1.85 | none filed | (ADR-009) |
| tokio-rustls | 0.26.6 | MIT OR Apache-2.0 | 1.71 | RUSTSEC-2020-0019 only (old line) | (ADR-009) |
| url | 2.5.9 (minimum: see notes) | MIT OR Apache-2.0 | 1.63 | RUSTSEC-2026-0592 patched ≥ 2.5.9 | default |

| To-verify item | Finding (with source file:line or probe output) | Outcome (pass / fail) | §5 rule applied |
|---|---|---|---|
| reqwest 0.13 feature: rustls without bundled provider | Feature is `rustls-no-provider` = `dep:rustls-platform-verifier` + `__rustls` (R/reqwest-0.13.5/Cargo.toml `[features]`). `rustls` (= default-tls) adds `__rustls-aws-lc-rs`, so it must not be enabled. Note: `rustls-no-provider` itself pulls `rustls-platform-verifier` as a reqwest dependency | pass | "API or feature names differ, behaviour the same" → record name |
| reqwest 0.13 feature: `stream` | Feature `stream` exists (Cargo.toml:179–183: `tokio/fs`, `futures-util`, `tokio-util`, `wasm-streams`); `Response::bytes_stream` at src/async_impl/response.rs:351; probe compiles `resp.bytes_stream()` | pass | — |
| Features left out (`http2`, `gzip`, `charset`, `json`, `socks`, native-tls) | All are separate features, none implied by `rustls-no-provider`/`stream`. New in 0.13: `system-proxy` (`hyper-util/client-proxy-system`, platform proxy readers) is a default feature, off with `default-features = false`. `tower-http` stays in the graph with only feature `follow-redirect` (`cargo tree -i tower-http -e features`) | pass | record name `system-proxy` |
| `ClientBuilder::use_preconfigured_tls` | Exists, src/async_impl/client.rs:2239, but documented "Deprecated: use `tls_backend_preconfigured()`" (doc comment only, no `#[deprecated]` attribute, so no warning). Canonical name `tls_backend_preconfigured(tls: impl Any)` at :2209; it downcasts to `rustls::ClientConfig` (:2222–2228), otherwise silently sets `UnknownPreconfigured` (error at build). The config is used as given; reqwest does not touch its ALPN (only the proxy-TLS copy clears ALPN, src/connect.rs:388) | pass | names differ → use `tls_backend_preconfigured` |
| `ClientBuilder::dns_resolver` and `Resolve` trait shape | `dns_resolver<R: IntoResolve>(resolver: R)` at client.rs:2327; `IntoResolve` implemented for `Arc<dyn Resolve>`, `Arc<R>`, `R` (src/dns/resolve.rs:160–175). `pub trait Resolve: Send + Sync { fn resolve(&self, name: Name) -> Resolving; }` (resolve.rs:21–33); `Resolving = Pin<Box<dyn Future<Output = Result<Addrs, BoxError>> + Send>>` (:18); `Addrs = Box<dyn Iterator<Item = SocketAddr> + Send>` (:15); `Name::as_str()` (:50). Probe implements it over `tokio::net::lookup_host`. Caveat: IP-literal hosts never reach the resolver — hyper-util's `HttpConnector` short-circuits with `SocketAddrs::try_parse` (R/hyper-util-0.1.21/src/client/legacy/connect/http.rs:559). Proxy hosts are resolved through it | pass | — |
| `Proxy::custom` | `pub fn custom<F, U: IntoProxy>(fun: F) -> Proxy where F: Fn(&Url) -> Option<U> + Send + Sync + 'static` (src/proxy.rs:255). Also `Proxy::basic_auth` (:289) and `Proxy::no_proxy(Option<NoProxy>)` (:361) | pass | — |
| `ClientBuilder::no_proxy` | client.rs:1436: clears proxies and sets `auto_sys_proxy = false`. Without it, `build()` pushes `ProxyMatcher::system()` (client.rs:417–418), which reads `ALL_PROXY`/`all_proxy`, `HTTP(S)_PROXY` upper-case first even without the `system-proxy` feature (R/hyper-util-0.1.21/src/client/proxy/matcher.rs:91–109, 230–233). Note: `.proxy(...)` also sets `auto_sys_proxy = false` (client.rs:1423–1426) | pass | — |
| rustls `ClientConfig::builder_with_provider` | client/client_conn.rs:354, `fn builder_with_provider(provider: Arc<CryptoProvider>) -> ConfigBuilder<Self, WantsVersions>` (needs `std` feature); then `with_safe_default_protocol_versions()` (builder.rs:200) → `WantsVerifier` | pass | — |
| ring provider path | `rustls::crypto::ring::default_provider() -> CryptoProvider` (src/crypto/ring/mod.rs:32; module gated on feature `ring`, crypto/mod.rs:25–26) | pass | — |
| `rustls-platform-verifier` with an explicit provider | `rustls_platform_verifier::Verifier::new(crypto_provider: Arc<CryptoProvider>) -> Result<Self, rustls::Error>` (src/verification/windows.rs:557; same signature in apple.rs:59, others.rs:27, android.rs:70) and `Verifier::new_with_extra_roots(roots: impl IntoIterator<Item = CertificateDer<'static>>, crypto_provider)` (windows.rs:569, apple.rs:73, others.rs:35; not on Android). Plug in with `.dangerous().with_custom_certificate_verifier(Arc::new(v))` (rustls client/builder.rs:85,107). Extension trait `BuilderVerifierExt::with_platform_verifier()` (lib.rs:47–71) reuses the builder's provider and is equally safe; `ConfigVerifierExt::with_platform_verifier()` (lib.rs:75–90) calls `ClientConfig::builder()` = process default provider → must not be used | pass | — |
| Test root certificate (C001-TS-0661/0663) | `Verifier::new_with_extra_roots` covers it on Windows, macOS, Linux; probe compiles it | pass | — |
| ring: Windows MSVC build | Already established: `cargo +1.98 check` builds ring 0.17.14 on Windows MSVC (no CMake/NASM); probe `cargo +1.98 run` also links and runs | pass | — |
| ring: advisory state | See crate table: no open advisory for 0.17.14; `cargo deny check advisories` ok | pass | — |
| MSRV of reqwest, rustls, ring (workspace MSRV 1.98) | 1.85.0 / 1.71 / 1.66.0 (each crate's Cargo.toml `rust-version`); rustls-platform-verifier 1.85, hyper-rustls 1.85 | pass | — |
| `cargo tree -i aws-lc-sys` empty | `error: package ID specification 'aws-lc-sys' did not match any packages`; same for `openssl-sys`, `native-tls` | pass | — |
| `cargo deny check` (licences, bans, advisories) | Advisories, bans, sources pass (established; advisories re-run: ok). Licences: not verified here (the repo's `deny.toml` allow list is T-003 step 12) | pass (advisories, bans); licences not verified: needs the final allow list | — |
| No process-wide provider installed | With `rustls-no-provider`, reqwest panics at `build()` if no preconfigured config and no process default ("No rustls crypto provider is configured…", client.rs:2499–2508). With `tls_backend_preconfigured` the `BuiltRustls` branch is taken (client.rs:644) and no default is needed | pass | — |

Notes for C001-T-100

- Pinned names to record: reqwest feature `rustls-no-provider`; `tls_backend_preconfigured` (the ADR's `use_preconfigured_tls` is a deprecated alias); platform verifier through `Verifier::new(provider)` / `Verifier::new_with_extra_roots(roots, provider)`, never `ConfigVerifierExt`.
- Minimum versions forced by RustSec: rustls ≥ 0.23.46, url ≥ 2.5.9, rustls-webpki ≥ 0.103.16 (transitive), ring ≥ 0.17.12, serde_json ≥ 1.0.157 (RUSTSEC-2026-0649 and RUSTSEC-2026-0650, published 2026-12-07; `Cargo.lock` bumped from 1.0.154 under D-056, manifest unchanged).
- No spec wording change needed for ADR-001; no fallback applied.

Notes for the architect

- ADR-001 point 7 ("the C001-NFR-006 test therefore sees every model-layer lookup") holds, but a base URL with an IP-literal host performs no lookup and reqwest connects without consulting the resolver (hyper-util http.rs:559). The seam sees lookups, not connections, of the model client.
- reqwest's default `redirect::Policy` follows up to 10 redirects; the ADR does not mention it. Consider `redirect(Policy::none())` in C001-T-013 so redirects do not leave the C001-IF-014 rules.
- The preconfigured `ClientConfig` must set `alpn_protocols = [b"http/1.1"]` itself (or leave it empty); reqwest does not set ALPN on it.
- `rustls-no-provider` makes `rustls-platform-verifier` a reqwest dependency regardless; the `webpki-roots` fallback would not remove it from the graph.

## C001-ADR-002 — Bash command parser for permission analysis

| Crate | Version pinned | Licence | rust-version | RustSec | Features |
|---|---|---|---|---|---|
| brush-parser | 0.5.0 (released 2026-11-26) | MIT | 1.88.0 | no advisory (`cargo deny check advisories` passes) | default (none); optional: `arbitrary`, `debug-tracing`, `diagnostics`, `serde`, `winnow-parser` (all off) |

Sources: `brush-parser-0.5.0/Cargo.toml:14` (rust-version), `:37` (licence), `:40-45` (features). Paths are relative to `$CARGO_HOME/registry/src/<index>/`.

| To-verify item | Finding (with source file:line or probe output) | Outcome (pass / fail) | §5 rule applied |
|---|---|---|---|
| Current version | 0.5.0 is the newest on crates.io (0.4.0 was released 2026-05-03, 0.3.0 on 2025-11-17). One owner (`reubeno`). | pass | — |
| Licence | MIT (`Cargo.toml:37`); the licence check passes for the whole tree. | pass | — |
| `rust-version` vs MSRV 1.98 | 1.88.0 (`Cargo.toml:14`); `cargo +1.98 check` builds. | pass | — |
| RustSec | No advisory for brush-parser or its tree (`cargo deny check advisories` passes). | pass | — |
| Bash mode / parser options (exact names) | `brush_parser::ParserOptions { enable_extended_globbing: bool, posix_mode: bool, sh_mode: bool, tilde_expansion_at_word_start: bool, tilde_expansion_after_colon: bool, parser_impl: ParserImpl }` (`src/parser/mod.rs:25-38`). Bash mode means `posix_mode: false, sh_mode: false`, which is the `Default` (`:40-50`; extglob defaults to `true`). `ParserImpl::Peg` is the default and the only variant without the `winnow-parser` feature (`:14-21`). Entry points: `Parser::new(reader: impl BufRead, &ParserOptions)` (`:95`), or the builder `Parser::builder().posix_mode(false).sh_mode(false).build(reader)` (bon builder, `:105-141`). Parsing: `parse_program() -> Result<ast::Program, ParseError>` (`:144`). Re-exports are at `src/lib.rs:38-46`. The probe `src/bin/adrb_misc.rs` compiles with both forms. | pass (the names differ from the ADR's wording; the behaviour is the same) | "API or feature names differ": use the pinned names and record them in `docs/dependencies.md` |
| Quick construct check (informational; the full spike is C001-T-004) | Probe output: `ls -la \| grep foo \|& cat` → Ok; `[[ -f a && $b == c* ]] && (( x += 1 ))` → Ok; `diff <(sort a) >(tee b) &> out` → Ok; nested `$(…)` inside double quotes plus backquotes → Ok; here-docs with `'EOF'` and `EOF` → Ok (2 commands); `case … esac` → Ok; `FOO=1 BAR=2 cmd arg 2>&1 >/dev/null` → Ok; `echo a &&` → Err("syntax error at end of input"); `echo 'unterminated` → Err("unterminated single quote at 1,6 …"). AST nodes expose `fn location(&self) -> Option<SourceSpan>` (`src/ast.rs:17`, implemented at `:46`, `:119`, `:241` …), so the nodes carry source positions. | pass (indicative only) | — |
| Dependency tree (`cargo tree -p brush-parser -e normal --target all`) | Direct dependencies: `bon` 3.10.3 (proc-macro builder; brings `darling` 0.24.1 and `syn` 3.0.10 at build time), `cached` 2.0.2 (→ `ahash` 0.8.15, `hashbrown` 0.16.1, `parking_lot` 0.12.5, `thiserror` 2, `web-time`, and the `cached_proc_macro` proc-macro with `darling` 0.20.11 / `syn` 2), `getrandom` 0.4.3, `indenter` 0.3.4, `peg` 0.8.6 (+ `peg-runtime`, `peg-macros`), `thiserror` 2.0.21, `tracing` 0.1.44, `utf8-chars` 3.0.7 (→ `arrayvec`), `uuid` 1.29.3. | pass (recorded) | — |
| Duplicates introduced | brush-parser causes these duplicate versions: `hashbrown` 0.16.1 (through `cached`; `indexmap` and `referencing` use 0.17.2), `getrandom` 0.4.3 (jsonschema uses 0.3.4 and ring uses 0.2.17), `darling` 0.20 + 0.24, and `syn` 2 + 3 (build time only). None of them is in the §5 duplicate list (`nix`, hyper, rustls, `windows`), and `cargo deny check bans` passes. | pass (recorded) | — |
| `unsafe` count (`cargo geiger` not installed) | **Method: `grep -rwo unsafe <crate>/src --include=*.rs \| wc -l`, which counts every occurrence of the word `unsafe` in the crate's `src/` (blocks, fns, impls, lint names and comments alike). It is not a geiger "used" count.** brush-parser **0**. Its normal runtime dependencies (non-std, all targets' sources counted): `cached` 2, `ahash` 17, `getrandom` 0.4.3 114, `tracing` 7, `tracing-core` 33, `arrayvec` 61, `uuid` 25, `hashbrown` 0.16.1 355, `parking_lot` 88, `parking_lot_core` 149, `lock_api` 302, `once_cell` 51, `zerocopy` 607, `allocator-api2` 277, `foldhash` 11, `smallvec` 83, `scopeguard` 4, `pin-project-lite` 13, `serde`/`serde_core` 2+2, and `libc` 810. `bon`, `indenter`, `peg`, `peg-runtime`, `thiserror`, `utf8-chars`, `web-time`, `equivalent` and `cfg-if` have 0. Subtotal without `libc` is 2 203; with `libc` it is 3 013. Not counted: the wasm-only `js-sys`/`wasm-bindgen`, `r-efi` and `redox_syscall`, and the proc-macros. | recorded | none needed (C001-CON-16 binds workspace crates only) |
| `cargo deny check` (licences, advisories, duplicates) | advisories, bans and sources pass for the whole depprobe tree; the licence check passes for this crate's tree. | pass | — |

**Notes for C001-T-100**
- The bash-mode switch is `ParserOptions { posix_mode: false, sh_mode: false, .. }`, which is the default. The adapter should still set both fields explicitly so that an upgrade cannot change the mode silently.
- AST nodes carry `SourceSpan` locations (`ast.rs:17`). The C001-T-004 spike can use them to quote the §4.4 matching text instead of rebuilding it from the words.

**Notes for the architect**
- ADR-002 says "recorded with `cargo geiger`", but the count above comes from grep because `cargo geiger` is not installed. If `cargo geiger` is required, it has to be installed for C001-T-099.

## C001-ADR-003 — Process-group and Job Object handling for Bash process trees

| Crate | Version pinned | Licence | rust-version | RustSec | Features |
|---|---|---|---|---|---|
| process-wrap | 11.0.0 (released 2026-11-24) | Apache-2.0 OR MIT | 1.88.0 | no advisory | `default-features = false`, `tokio1`, `job-object`, `kill-on-drop`, `process-group` |
| nix (via process-wrap, Unix) | 0.32.0 (the only `nix` in the tree; the depprobe direct dependency resolves to the same version) | MIT | 1.69 | no advisory | process-wrap enables `fs`, `poll`, `process`, `signal` |
| windows (via process-wrap, Windows) | 0.62.2 (the only `windows` in the tree) | MIT OR Apache-2.0 | 1.82 | no advisory | `Win32_Security`, `Win32_System_Diagnostics_ToolHelp`, `Win32_System_IO`, `Win32_System_JobObjects`, `Win32_System_Threading` (through `job-object`) |

Sources: `process-wrap-11.0.0/Cargo.toml:14`, `:38`, `:51-90` (features), `:160-179` (nix 0.32.0 and windows 0.62.2 targets); `nix-0.32.0/Cargo.toml:14,34`; `windows-0.62.2/Cargo.toml:14,28`.

| To-verify item | Finding (with source file:line or probe output) | Outcome (pass / fail) | §5 rule applied |
|---|---|---|---|
| Version, licence, `rust-version` | 11.0.0, Apache-2.0 OR MIT, 1.88.0. Builds with 1.98. One owner (`passcod`); the major version is released often (9.0.0 2025-08, 10.0.0 2026-08, 11.0.0 2026-11). | pass | — |
| Feature names | `tokio1` (tokio wrapper; pulls `nix`, `futures`, `indexmap`, `tokio`), `process-group`, `job-object` (pulls `windows`), `kill-on-drop`. Others: `creation-flags`, `process-session`, `propagate-thread-death`, `reset-sigmask`, `std`, `tracing`. Defaults are `creation-flags`, `job-object`, `kill-on-drop`, `process-group`, `process-session` (`Cargo.toml:51-90`). | pass (names: `tokio1`, not `tokio`) | "API or feature names differ": record the names |
| Tokio wrapper type names | `process_wrap::tokio::{CommandWrap, CommandWrapper, ChildWrapper, JobObject, JobObjectChild, JobObjectHandle, KillOnDrop, ProcessGroup, ProcessGroupChild, ProcessSession, CreationFlags}` (`src/tokio.rs:13-36`). Usage: `CommandWrap::with_new(prog, \|c\| …)` or `CommandWrap::from(tokio::process::Command)`, then `.wrap(W)` (`src/generic_wrap.rs:86`) and `.spawn() -> io::Result<Box<dyn ChildWrapper>>` (`:252`). | pass | — |
| Process-group wrapper (Unix) | `ProcessGroup::leader()` / `ProcessGroup::attach_to(pgid)` (`src/tokio/process_group.rs:54,61`). It calls std's safe `Command::process_group` (`:97`). `ProcessGroupChild::pgid()` (`:89`). | pass (source read; not compiled here because Windows host is cfg(unix)) | — |
| Group signalling on Unix | Yes. `ChildWrapper::signal(&self, sig: i32)` (`src/tokio/core.rs:228`, Unix only) is implemented for the group as `killpg(self.pgid, Signal::try_from(sig)?)` (`process_group.rs:122-123,239-241`). `start_kill()` sends SIGKILL to the group (`:183-185`). **Caveat:** `signal(0)` cannot be used as the emptiness probe, because `nix::sys::signal::Signal::try_from(0)` fails (Signal has no 0 variant, `nix-0.32.0/src/sys/signal.rs:118`). The signal-0 probe of the ADR needs `nix::sys::signal::killpg(pgid, None)` directly (`signal.rs:1111`, where `None` means signal 0), with the pgid equal to `child.id()` for a leader group. | pass (SIGTERM, SIGCONT and SIGKILL through `signal()`); the signal-0 probe goes through `nix` directly, as the ADR already planned | none (the ADR's design already calls nix `killpg`) |
| Group reaping | `wait()` waits for the leader, then loops `waitpid(-pgid)` until ECHILD (`process_group.rs:126-166,188-211`). That reaps only our own children; reparented grandchildren are not waited for. The ADR's signal-0 probe loop is therefore still required to observe emptiness. | recorded | — |
| Job Object wrapper with kill-on-close | `JobObject` (`src/tokio/job_object.rs:51`). `make_job_object(handle, kill_on_drop)` sets `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` **only when `kill_on_drop` is true** (`src/windows.rs:210,240-256`), and that flag is `core.has_wrap::<KillOnDrop>()` (`job_object.rs:94-97`). So `KillOnDrop` must be registered together with `JobObject` to get kill-on-close. `JobObjectChild::start_kill()` calls `TerminateJobObject` (`job_object.rs:193-195`, `windows.rs:114-117`). `JobObjectChild::job_handle() -> &JobObjectHandle` (cloneable, `terminate(exit_code)`) (`job_object.rs:164`). | pass | — |
| Kill-on-drop | `KillOnDrop` sets tokio's `Command::kill_on_drop(true)` and marks the job for kill-on-close (`src/tokio/kill_on_drop.rs:30-37`). | pass | — |
| **Suspended start vs assign-after-spawn** | **Suspended start. The child is created with `CREATE_SUSPENDED`, assigned to the job, then resumed.** `pre_spawn`: `let policy = job_creation_flags(user_creation_flags(core)); command.creation_flags(policy.flags.0);` (`job_object.rs:82-86`). `job_creation_flags`: `flags: user_flags \| CREATE_SUSPENDED, resume_after_assignment: !user_flags.contains(CREATE_SUSPENDED)` (`windows.rs:64-69`). `wrap_child`: `let job_port = match make_job_object(handle, kill_on_drop) …` and then `if policy.resume_after_assignment { if let Err(error) = resume_threads(handle) { let _ = job_port.job.terminate(1); …` (`job_object.rs:121-135`). `make_job_object` ends with `unsafe { AssignProcessToJobObject(job.0, process_handle) }?;` (`windows.rs:259`). `resume_threads` walks a ToolHelp snapshot and calls `ResumeThread` on the child's threads (`windows.rs:278-310`). No code of the child runs before assignment. | pass | the §5 handshake fallback does **not** apply, so there is no conflict with C001-REQ-0502 |
| Wait until the job is empty | `JobObjectChild::wait()` waits for the leader, then loops `while !self.job_port.job.is_empty()?` on the completion port (`job_object.rs:198-218`). `is_empty` is `ActiveProcesses == 0` (`windows.rs:120-135`). | pass | — |
| Runtime check on Windows (`src/bin/adrb_pw.rs`, `#![forbid(unsafe_code)]`) | `cmd /c "ping … & ping …"` wrapped with `KillOnDrop` + `JobObject`; after 500 ms, `kill()` then `wait()`. Output: `spawned pid=Some(29948)` / `job terminated and empty after 3.833ms, status=ExitStatus(1)`. The caller needs no `unsafe`. | pass | — |
| `nix` and `windows` versions, duplicates | `cargo tree -i nix`: nix 0.32.0 only (depprobe and process-wrap). `cargo tree -i windows`: windows 0.62.2 only (process-wrap). `windows-sys` comes in 0.52.0 (ring) and 0.61.2 (tokio, mio and others); that is not the `windows` crate and `cargo deny check bans` passes. | pass | — (no `windows-sys` alignment needed for bans to pass; recorded) |
| RustSec (process-wrap, nix, windows) | No advisory (`cargo deny check advisories` passes). | pass | — |

**Notes for C001-T-100**
- Job Object assignment outcome: process-wrap 11.0.0 starts the child suspended, assigns it to the job, then resumes it (`windows.rs:64-69,259`; `job_object.rs:82-86,121-135`). There is no assignment race, and the stdin start handshake is not needed. C001-REQ-0502 (empty standard input) is unaffected.
- Kill-on-close holds only when `KillOnDrop` is wrapped together with `JobObject` (`windows.rs:240-256`). The runner must always register both. Also, `JobObjectChild::into_inner()` deliberately leaks the job handle (`job_object.rs:176-187`), so the runner must not unwrap the child.
- Unix: group signals go through `ChildWrapper::signal(i32)` (killpg). The signal-0 emptiness probe must call `nix::sys::signal::killpg(Pid, None)`, because `Signal::try_from(0)` errors.
- With `creation-flags` off, no `CREATE_NO_WINDOW` can be set through process-wrap. If Git Bash should start without a console window, enable the `creation-flags` feature (it composes with `JobObject`, `job_object.rs:37-38,53-66`).

**Notes for the architect**
- ADR text "Job Object wrapper with kill-on-close and kill-on-drop" is confirmed, with one condition: kill-on-close comes from `KillOnDrop`, not from `JobObject` alone.

## C001-ADR-004 — JSON Schema validator

| Crate | Version pinned | Licence | rust-version | RustSec | Features |
|---|---|---|---|---|---|
| jsonschema | 0.63.2 (released 2026-11-26) | MIT | 1.85.0 | no advisory | `default-features = false`, no feature enabled (defaults would be `resolve-http`, `resolve-file`, `tls-aws-lc-rs`, `idna`) |
| referencing / jsonschema-value / jsonschema-regex | 0.63.2 | MIT | — | no advisory | `referencing` default only |
| borrow-or-share (via referencing → fluent-uri) | 0.2.4 | MIT-0 | — | — | already known: the one licence outside the allow list |

Sources: `jsonschema-0.63.2/Cargo.toml:14` (rust-version), `:31` (licence), `:38-80` (features), `:314` (`serde_json` `float_roundtrip`), `:354-360` (reqwest only behind `resolve-http`/`resolve-async`).

| To-verify item | Finding (with source file:line or probe output) | Outcome (pass / fail) | §5 rule applied |
|---|---|---|---|
| `cargo deny check licenses advisories bans` | advisories, bans and sources pass. Licences: MIT for jsonschema; MIT-0 on `borrow-or-share` 0.2.4 is the only finding (already known). No `openssl`, `openssl-sys` or `native-tls` in jsonschema's tree (`cargo tree -p jsonschema \| grep -iE "reqwest\|openssl\|native-tls\|hyper\|ureq"` → no match). | pass, except MIT-0 (known, decided elsewhere) | MIT-0: not this agent's decision; it is already tracked by the caller |
| `cargo tree -e features -i jsonschema`: no `reqwest`, no `resolve-file`/`resolve-http` | Output: `jsonschema v0.63.2 └── depprobe v0.0.0 └── depprobe feature "default"`. No jsonschema feature is active. `cargo tree -i reqwest` shows only `depprobe` (the ADR-001 direct dependency) as a parent, never jsonschema. | pass | — |
| No `serde_json/arbitrary_precision` | `cargo tree -e features -i serde_json \| grep -c arbitrary` → 0. But jsonschema and jsonschema-value **unconditionally enable `serde_json/float_roundtrip`** (`Cargo.toml:314`), which is then unified across the workspace. | pass (arbitrary_precision off); `float_roundtrip` recorded | — |
| `rust-version` ≤ toolchain | 1.85.0. Builds with 1.98. | pass | — |
| Draft selection (item 3) | `ValidationOptions::with_draft(Draft)` (`src/options.rs:169`); it panics on `Draft::Unknown` (`:170-174`). `Draft::Draft7` and `Draft::Draft202012` (`referencing-0.63.2/src/draft.rs:14-30`, re-exported as `jsonschema::Draft`, `lib.rs:1328`). Entry: `jsonschema::options()` (`lib.rs:1728`) then `.build(&Value) -> Result<Validator, ValidationError>` (`options.rs:594`). | pass | record the names |
| Meta-schema check on (item 3) | `validate_schema: true` by default (`options.rs:87`). The only switch, `without_schema_validation`, is `pub(crate)` (`:448`), so it cannot be turned off. Probe: `{"type":5}`, `{"minLength":-1}`, `{"required":"foo"}` and `{"properties":[]}` → `build_err=true` under both Draft7 and Draft202012. | pass | — |
| Format assertions off (item 4) | `.should_validate_formats(false)` (`options.rs:457`). Draft 4/6/7 assert by default (`compiler.rs:69-71`). Probe: draft7 without override asserts `format: email` (`true`); with the override, `{"format":"email"}` on `"not an email"` and `{"format":"date"}` on `"2020-13-45"` are valid in both drafts. | pass | — |
| In-memory retriever refusing unknown URIs (item 5) | Trait `jsonschema::Retrieve { fn retrieve(&self, uri: &Uri<String>) -> Result<Value, Box<dyn Error + Send + Sync>> }` (`referencing-0.63.2/src/retriever.rs:22-33`; needs `Send + Sync`, `:13`). Set with `.with_retriever(impl Retrieve + 'static)` (`options.rs:695`). There is also a built-in `.offline()` (`:710`) that refuses everything. In-memory resources: `Registry::new().retriever(r).add(uri, value)?.prepare()?` (`referencing/src/registry/mod.rs:271,130,147,203`) and `.with_registry(&registry)` (`options.rs:340`). Probe: `$ref` to `https://…`, `file:///etc/passwd`, `ftp://…` and `other.json` → build error, retriever called once each, message `Resource '…' is not present in a registry and retrieving it failed: refused: …`. Relative `$ref: "message.schema.json"` from a schema with `$id` resolves to the registered resource (`valid_ok=true invalid_rejected=true retriever_calls=0`). Even the default retriever without features refuses: "`resolve-http` feature or a custom resolver is required…", "`resolve-file` feature … via files" (`retriever.rs:304-356`). | pass | record the names |
| `regex`-crate pattern engine (item 6) | `.with_pattern_options(PatternOptions::regex())` (`options.rs:780,1178`); the marker type is `jsonschema::Regex`. The default engine is `fancy-regex`. `PatternOptions::syntax(PatternSyntax::Ecma262 \| Engine)` (`:959-967,1112`) defaults to Ecma262 (translated). Probe: `pattern` / `patternProperties` `"(?=a)b"` and `"(a)\\1"` → `build_err=true`, message `"(?=a)b" is not a "regex"` (it names the pattern); `"^[a-z]+$"` builds. | pass | record the names; the §5 fallback (pre-check with `regex`) is not needed |
| JSON-Schema-Test-Suite smoke sample | 31 hand-written cases adapted from the suite groups type, required, properties, additionalProperties (incl. with patternProperties), enum (incl. 1 vs 1.0 and false vs 0), pattern (anchoring, non-string, `\d` not matching U+0660), `$ref` to `#/definitions/…` (incl. recursive, `~1` escape), unknown keyword ignored, and format not asserted. All ran under Draft7 and Draft202012, plus `$defs`, 2020-12 `$ref` siblings applied and draft-07 `$ref` siblings ignored. Probe output: `smoke: 65 pass, 0 fail`. Error output carries the instance path: `error: path=/a msg="x" is not of type "integer"`. | pass | — |
| boon maintenance state | `cargo info boon`: 0.6.1, MIT OR Apache-2.0, rust-version unknown. crates.io: last release 0.6.1 on **2025-01-07** (before that 0.6.0 on 2024-05-30, 0.5.3 on 2024-01-27); one owner/publisher, `santhosh-tekuri`. GitHub: not archived, last push 2026-11-01, 11 open issues; contributors: santhosh-tekuri 542 commits, then six people with 1–3 commits each. Recent commits: 2026-10-31 ×3 (owner), 2026-11-01 (one outside contributor). | boon is **not** actively maintained by several people (one maintainer, no release for 22 months) | the near-tie rule does not trigger; ADR-004 stands |

**Notes for C001-T-100**
- Pinned builder names: `jsonschema::options().with_draft(Draft::Draft7 | Draft::Draft202012).should_validate_formats(false).with_retriever(<in-memory Retrieve>).with_pattern_options(PatternOptions::regex())[.with_registry(&registry)].build(&schema)`. The meta-schema check is always on.
- The look-around / backreference rejection message is `"<pattern>" is not a "regex"`, which names the pattern, so it suits ERR-CFG-009.
- jsonschema forces `serde_json/float_roundtrip` workspace-wide (`Cargo.toml:314`). This is not the forbidden `arbitrary_precision`, but it does change float parsing precision (and speed) for every `serde_json` user in the workspace.

**Notes for the architect**
- MIT-0 on `borrow-or-share` 0.2.4 (jsonschema → referencing → fluent-uri) is the only licence finding. It is tracked by the caller, not decided here.

## C001-ADR-005 — HTML-to-Markdown converter

| Crate | Version pinned | Licence | rust-version | RustSec | Features |
|---|---|---|---|---|---|
| htmd | 0.7.0 (released 2026-11-29, today) | Apache-2.0 | **not declared** (edition 2024 → needs ≥ 1.85; builds with 1.98) | no advisory | default `ego-tree` (optional `rcdom` off) |
| html5ever | 0.40.1 | MIT OR Apache-2.0 | 1.85 | no advisory | — |
| markup5ever | 0.40.0 | MIT OR Apache-2.0 | 1.85 | no advisory | — |
| tendril | 0.5.1 | MIT OR Apache-2.0 | 1.71.0 | no advisory | — |
| string_cache | 0.11.0 | MIT OR Apache-2.0 | 1.85 | no advisory | — |
| web_atoms | 0.3.0 | MIT OR Apache-2.0 | 1.85 | no advisory | — |
| ego-tree | 0.11.1 | **ISC** | not declared | no advisory | — |
| phf / phf_shared | 0.14.0 | **MIT** | 1.85 | no advisory | — |
| markup5ever_rcdom | not in the tree (htmd 0.7 uses `ego-tree`; `rcdom` is an off-by-default feature) | — | — | — | — |

Others in the stack: `siphasher` 1.0.4 (MIT OR Apache-2.0), `new_debug_unreachable` 1.0.6 (MIT), `precomputed-hash` 0.1.1 (MIT), `log` 0.4.35 (MIT OR Apache-2.0), `memchr` 2.8.3 (Unlicense OR MIT), `parking_lot` 0.12.5.

| To-verify item | Finding (with source file:line or probe output) | Outcome (pass / fail) | §5 rule applied |
|---|---|---|---|
| Licences (`htmd` Apache-2.0, rest MIT OR Apache-2.0) | htmd is Apache-2.0 (`htmd-0.7.0/Cargo.toml:35`); html5ever, markup5ever, tendril and string_cache are MIT OR Apache-2.0. Deviations from the ADR's expectation: `ego-tree` is ISC and `phf`/`phf_shared` are MIT. Both are in the allow list, and the licence check passes. | pass | — |
| RustSec | No advisory on the stack, no unmaintained flag (`cargo deny check advisories` passes). | pass | — |
| `rust-version` ≤ toolchain | The html5ever stack declares 1.71–1.85. **htmd declares no `rust-version`** (`Cargo.toml` has only `edition = "2024"`, `:13`), so the effective floor is 1.85. It builds with `cargo +1.98`. | pass on build; **cannot be satisfied literally**: T-003 "Done when" requires every pinned version to *declare* a `rust-version` ≤ MSRV, and htmd declares none | no §5 row (the MSRV row covers "above MSRV", not "undeclared"). See the architect note |
| Option names (item 2) | `htmd::options::Options { heading_style: HeadingStyle::Atx, code_block_style: CodeBlockStyle::Fenced, code_block_fence: CodeBlockFence::Backticks, link_style: LinkStyle::Inlined, .. }` (`src/options.rs:3-32,58-115`). Defaults are already Atx/Fenced/Backticks/Inlined (`:34-53`). Other fields to pin explicitly: `hr_style`, `br_style`, `link_reference_style`, `bullet_list_marker`, `ul_bullet_spacing`, `ol_number_spacing`, `preformatted_code`, `pad_table_cells`, `bare_pre_as_code_block`, `translation_mode` (`TranslationMode::Pure`). Builder: `HtmlToMarkdown::builder().options(Options).skip_tags(Vec<&str>).build()` (`src/lib.rs:190,197`), then `.convert(&str) -> io::Result<String>`. Probe with `skip_tags(["script","style","noscript","template","iframe","head"])`: `"## Hi\n\na [link](https://e.com) \\& `c`\n\n```rs\nfn x() {}\n```"`. The title, script, noscript, template and iframe content are all gone. | pass (names: `LinkStyle::Inlined`, `skip_tags`) | "API or feature names differ": record the names |
| Release activity | Releases in 2026: 0.5.1 (03-15), 0.5.2 (03-21), 0.5.3 (03-24), 0.5.4 (04-04), 0.5.5 (07-27), 0.5.6 (10-15), 0.6.0 (11-18), 0.6.1 (11-24), 0.7.0 (11-29). One owner (`letmutex`). Not unmaintained. | pass | — |
| Robustness gate (owned by C001-T-005; informational early signal only) | Source: the walker recurses once per nesting level (`walk_node` → `walk_children` → `walk_node`, `src/dom_walker.rs:27,63,193,206,228,264`). Probe (`src/bin/adrb_misc.rs`, `<div>`×N on a 2 MiB thread, the size of a `spawn_blocking` thread): **release: N=500 Ok (6 ms), N=1000 Ok (10 ms), N=2000, 5000, 10000 and 20000 → "thread has overflowed its stack" (process abort)**. Debug: overflow already at N=500. Debug N=100000 had not finished after more than 3 minutes when stopped. | **not the gate itself**, but a strong early sign that htmd will fail the 100 000-nested-element gate | to be applied by C001-T-005: "htmd fails the robustness gate → own converter on `html5ever` under the same fixtures" |

**Notes for C001-T-100**
- Pinned option names: `Options { heading_style: HeadingStyle::Atx, code_block_style: CodeBlockStyle::Fenced, code_block_fence: CodeBlockFence::Backticks, link_style: LinkStyle::Inlined, … }` and `HtmlToMarkdown::builder().options(..).skip_tags(vec!["script","style","noscript","template","iframe","head"]).build()`.
- Expect the C001-T-005 robustness gate to fail: the recursive walker overflows a 2 MiB stack at about 2 000 nesting levels in release. Plan for candidate B (own iterative converter on `html5ever`). html5ever itself is also worth timing at 100 000 levels, since the debug run did not finish.

**Notes for the architect**
- htmd declares no `rust-version`, so T-003's "every pinned version declares a `rust-version` ≤ MSRV" cannot be met for it as written. Accept "builds with the MSRV toolchain in CI" as the evidence for crates without the field, or treat it as moot if C001-T-005 replaces htmd.
- Licence expectations in ADR-005 ("MIT OR Apache-2.0 for the rest") are slightly off (`ego-tree` ISC, `phf` MIT). Both are allowed, and `markup5ever_rcdom` is not in the tree at all.
- Early signal: htmd 0.7.0 overflows its stack on deep nesting (see the table). The gate decision belongs to C001-T-005, but a superseding ADR in favour of candidate B is likely.

## C001-ADR-006 — Glob and grep libraries

| Crate | Version pinned | Licence | rust-version | RustSec | Features |
|---|---|---|---|---|---|
| ignore | 0.4.35 (latest) | Unlicense OR MIT | 1.88 | none | default (no features) |
| globset | 0.4.22 (latest) | Unlicense OR MIT | 1.88 | none | default (`log`) |
| grep-regex | 0.1.15 (latest) | Unlicense OR MIT | 1.96 | none | default |
| grep-searcher | 0.1.18 (latest) | Unlicense OR MIT | 1.96 | none | default |
| grep-matcher | 0.1.10 (latest) | Unlicense OR MIT | 1.96 | none | default |
| encoding_rs (transitive, also direct for WebFetch) | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | 1.88 | none | default |
| encoding_rs_io (transitive) | 0.1.8 | MIT OR Apache-2.0 | unset | none | — |
| memmap2 (transitive of grep-searcher) | 0.9.12 | MIT OR Apache-2.0 | 1.65 | RUSTSEC-2026-0186 (informational "unsound"), patched in >= 0.9.11, so 0.9.12 is not affected | — |
| other transitive crates | bstr 1.14.0, regex-automata 0.4.19, regex-syntax 0.8.12, aho-corasick 1.1.5, memchr 2.8.3, log 0.4.35, crossbeam-deque 0.8.8, crossbeam-epoch 0.9.21, crossbeam-utils 0.8.23, walkdir 2.5.1, same-file 1.0.6, winapi-util 0.1.11, core_detect 1.0.0, multiversion_no_op 1.0.0, simdutf8 0.1.5, scopeguard 1.2.0, cfg-if 1.0.5, libc 0.2.191 | all MIT / Apache-2.0 / Unlicense OR MIT | all ≤ 1.71 or unset | none | — |

| To-verify item | Finding (with source file:line or probe output) | Outcome (pass / fail) | §5 rule applied |
|---|---|---|---|
| Licences, BSD-3-Clause for `encoding_rs` | `cargo metadata`: encoding_rs 0.8.44 is `(Apache-2.0 OR MIT) AND BSD-3-Clause`. Every other crate in the subtree is MIT, Apache-2.0 or Unlicense OR MIT. `deny.toml` already allows BSD-3-Clause, and `cargo deny check licenses` passed on depprobe. | pass | — |
| RustSec advisories | `cargo deny check advisories` passed on depprobe with `unmaintained = "all"`. The only advisory on a crate in this subtree is memmap2 RUSTSEC-2026-0186 (informational, unsound). It is patched in `>= 0.9.11`, and the lock has 0.9.12. | pass | — |
| `rust-version` against MSRV 1.98 (and floor 1.89) | ignore and globset declare 1.88. grep-regex, grep-searcher and grep-matcher declare 1.96 (`cargo info`). All are ≤ 1.98. `cargo +1.98 build` of probeC succeeds. | pass | — |
| `TypesBuilder` with an unknown type name | Source: `ignore-0.4.35/src/types.rs:324-337`: `build()` returns `Err(Error::UnrecognizedFileType(name))` for an unknown selection. Probe: `add_defaults(); select("nosuchtype"); build()` → `Err(unrecognized file type: nosuchtype) / UnrecognizedFileType("nosuchtype")`. `negate("nosuchtype")` gives the same error. `select("rust")` builds Ok. | pass (error at build time, not silent) | — (fallback "own check" not needed) |
| `require_git(false)` honours `.gitignore` outside a repository | Source: `ignore-0.4.35/src/walk.rs:972` (`WalkBuilder::require_git`) and `src/dir.rs:602-603` (`any_git = !require_git \|\| parents.any(has_git)`). Probe in `<scratch>/igfix/root`, which has no `.git` (`git rev-parse` → "not a git repository"): root `.gitignore` = `*.log`, `sub/.gitignore` = `secret.txt`, walker with standard filters off and git_ignore, git_exclude, git_global and parents on, `.ignore` off, hidden on, follow_links off. `require_git(true)` → `[.gitignore, a.txt, b.log, sub/.gitignore, sub/c.txt, sub/secret.txt]`. `require_git(false)` → `[.gitignore, a.txt, sub/.gitignore, sub/c.txt]`. | pass | — (custom-ignore-filename fallback not needed) |
| `MmapChoice::never` exists; `auto` is `unsafe` | `grep-searcher-0.1.18/src/searcher/mmap.rs:49` is `pub unsafe fn auto()` and `:54` is `pub fn never()`. `Default` is `Never` (`mmap.rs:21-24`). `SearcherBuilder::memory_map` is at `searcher/mod.rs:498`. The probe compiles and runs `memory_map(MmapChoice::never())`. | pass | — |
| globset builder names `literal_separator`, `backslash_escape` | `globset-0.4.22/src/glob.rs:644` (`literal_separator`) and `:657` (`backslash_escape`), both on `GlobBuilder`. Probe: `src/*.rs` matches `src/a.rs`=true and `src/x/a.rs`=false. `a\*b` matches `'a*b'`=true and `'axb'`=false. `**/p` matches `p` and `x/y/p`. | pass | — |
| Other builder names used by ADR-006 item 3 | grep-regex `RegexMatcherBuilder::case_insensitive` (`matcher.rs:103`), `multi_line` (`:131`), `dot_matches_new_line` (`:143`), `line_terminator` (`:281`). grep-searcher `SearcherBuilder::line_number` (`searcher/mod.rs:371`), `multi_line` (`:391`), `after_context` (`:402`), `before_context` (`:416`), `binary_detection` (`:513`), `BinaryDetection::quit(u8)` (`:79`). WalkBuilder `git_ignore`, `git_exclude`, `git_global`, `ignore`, `hidden`, `parents`, `follow_links`, `standard_filters`, `filter_entry` (`walk.rs:778-1072`). Probe: a multi-line, case-insensitive search for `foo.bar` over `x\nFOO\nbar\ny\n` → `[(2, "FOO\nbar\n")]`. | pass | — |
| `unsafe` count of the subtree (record only) | cargo-geiger is not installed. A plain count of `unsafe` tokens in `src/`: ignore 0, globset 0, grep-regex 0, grep-matcher 0, grep-searcher 2, encoding_rs_io 0, walkdir 0, same-file 3, winapi-util 24, bstr 41, memmap2 111, encoding_rs 193. | record | record only (C001-T-099) |

Notes for C001-T-100
- Spec-revision item 12 (C001-REQ-0449 parity note) stands: `require_git(false)` makes `.gitignore` apply outside a repository, unlike ripgrep's default. The probe confirmed it.
- No fallback was applied for C001-ADR-006.

Notes for the architect
- The grep-* crates declare `rust-version = 1.96`. These pins bind the workspace MSRV to at least 1.96. The 1.89 floor of C001-CON-17 is reachable only with older grep-* releases.
- The ADR's line "ignore 0.4.35 states 1.88, below the 1.89 floor" reads the floor as a crate limit. A crate MSRV below the workspace MSRV is not a problem.

## C001-ADR-007 — CLI argument parser

| Crate | Version pinned | Licence | rust-version | RustSec | Features |
|---|---|---|---|---|---|
| lexopt | 0.3.2 (latest) | MIT | unset (README badge says MSRV 1.31; edition 2018) | none | none (no dependencies) |

| To-verify item | Finding (with source file:line or probe output) | Outcome (pass / fail) | §5 rule applied |
|---|---|---|---|
| Licence, RustSec | MIT (`cargo info`). The advisory DB has no entry for `lexopt`, and `cargo deny` passed on depprobe. | pass | — |
| `rust-version` | Not declared. `lexopt-0.3.2/README.md:5` badge says MSRV 1.31. It builds with `cargo +1.98`. | pass | — |
| No `unsafe` in lexopt | `lexopt-0.3.2/src/lib.rs:77` `#![forbid(unsafe_code)]`. The only other `unsafe` matches are in comments (`:276`, `:362`). | pass | — |
| Grouped short flags `-abc` | Probe (`Parser::from_args`, `lib.rs:767`): `-abc` → `short a, short b, short c`. | pass | — |
| `-Cdir` (value attached) | `-Cdir` → `C=Ok("dir")`. `-abCdir` → `short a, short b, C=Ok("dir")`. `-C dir2` → `C=Ok("dir2")`. | pass | — |
| `--flag=value` | `--flag=value` → `flag=Ok("value")`. `--flag v2` → `flag=Ok("v2")`. | pass | — |
| `--` | After `--`, the arguments `-x`, `--flag=z` and `pos` come back as `Value` (`value "-x"`, `value "--flag=z"`, `value "pos"`). | pass | — |
| Non-UTF-8 argument on Windows | Probe: `OsString::from_wide(&[0x61, 0xD800, 0x62])` (`to_str()` = None). As a positional argument → `value "a\u{d800}b"`. As `-C <bad>`, `-C<bad>` and `--flag=<bad>` → value `"a\u{d800}b"`, with the original `OsString` kept exactly. After `--` → `value "a\u{d800}b"`. No panic and no error. In option names, invalid code units become U+FFFD: `-aa<bad>b` → `short a, short a, short �, short b`, and `--a<bad>b` → `long a�b`. | pass | — |

Notes for C001-T-100
- None. All forms work in 0.3.2, so no pre-processing fallback is needed.

Notes for the architect
- `Parser::value()` returns `OsString`. A non-UTF-8 value reaches the app's own code unchanged, so the conversion and error for `PROMPT` and other string values are the app's own (C001-IF-004). A malformed option name is shown with U+FFFD in place of the bad unit, and the app's escape function must still be applied to it.

## C001-ADR-008 — Effective-user-ID check and macOS case-sensitivity query

| Crate | Version pinned | Licence | rust-version | RustSec | Features |
|---|---|---|---|---|---|
| nix (Unix only) | 0.32.0 (latest; the only `nix` in depprobe, shared with process-wrap 11.0.0) | MIT | 1.69 | RUSTSEC-2021-0119 applies only to < 0.23 (patched `>= 0.23.0`), so 0.32.0 is not affected | `signal`, `process`, `fs`, `user`, `term` |

| To-verify item | Finding (with source file:line or probe output) | Outcome (pass / fail) | §5 rule applied |
|---|---|---|---|
| `PathconfVar` has `_PC_CASE_SENSITIVE` (or `CASE_SENSITIVE`) on Apple targets | Checked by source; the Unix code cannot be built on this Windows host. `nix-0.32.0/src/unistd.rs:2360-2507`: `#[repr(i32)] #[non_exhaustive] pub enum PathconfVar`. The only variant with an `apple_targets` cfg is `MIN_HOLE_SIZE` (`:2381-2393`). The other variants are either ungated POSIX values (`LINK_MAX`, `MAX_CANON`, `MAX_INPUT`, `NAME_MAX`, `PATH_MAX`, `PIPE_BUF`, `_POSIX_CHOWN_RESTRICTED`, `_POSIX_NO_TRUNC`, `_POSIX_VDISABLE`) or gated to non-Apple targets. `grep -i case_sensitive` over `nix-0.32.0/src` finds nothing. `pathconf` passes `var as c_int` (`:2564-2571`), so no raw value can be passed through the safe API. libc 0.2.191 does define `_PC_CASE_SENSITIVE = 11` and `_PC_CASE_PRESERVING = 12` (`libc-0.2.191/src/unix/bsd/apple/mod.rs:2279-2280`), so the upstream addition is one variant. nix master was not checked (offline source only). | **fail** | Residual risk (row "C001-ADR-008: PathconfVar lacks _PC_CASE_SENSITIVE"): macOS `case_rule_at` returns `Unknown` (stricter outcome) until upstream adds the variant. P-01 decides later whether to stay on `Unknown` or revise C001-IF-011 §6 for the probe. |
| `nix` feature for `geteuid` | `unistd.rs:1780` `pub fn geteuid() -> Uid` sits in `feature! { #![feature = "user"] }` (`:1761-1762`). `Uid::is_root()` is at `unistd.rs:87` (const fn), and `Uid` sits in the `user` block (`:58-59`). | pass: feature `user` | — |
| `nix` feature for `pathconf` | `unistd.rs:2564` `pathconf` and `PathconfVar` sit in `feature! { #![all(feature = "fs", feature = "feature")] }` (`:2309-2310`, closing at `:2582`). `Cargo.toml` `[features]` has `user = ["feature"]` and `feature = []`. With the pinned set (`fs` + `user`), `pathconf` is available. | pass: features `fs` + `feature` (`feature` comes through `user`) | API/feature name differs from the assumption (fallback, no ADR change): record `fs` + `feature` |
| `killpg` location and feature (ADR-003 fallback) | `nix-0.32.0/src/sys/signal.rs:1111` `pub fn killpg<T: Into<Option<Signal>>>(pgrp: Pid, signal: T) -> Result<()>`, `#[cfg(not(target_os = "fuchsia"))]`, inside `feature! { #![feature = "signal"] }` (`:484-485`, closing at `:1129`, by brace count). | pass: `nix::sys::signal::killpg`, feature `signal` | — |
| `nix` version and rust-version against MSRV and process-wrap (one major) | 0.32.0, rust-version 1.69 ≤ 1.98. `cargo tree --target all -i nix` on depprobe shows one `nix v0.32.0`, used by depprobe and process-wrap v11.0.0. | pass | — |
| `cargo deny check` | Passed on depprobe (advisories, bans, sources; licences checked too). | pass | — |
| `nix` feature `inotify` for the lock watch of C001-TS-0977 (C001-T-141; test-only, Linux) | `nix-0.32.0/Cargo.toml:68` `inotify = []`. `src/sys/inotify.rs`: `pub fn init(flags: InitFlags) -> Result<Inotify>` (`:149`), `pub fn add_watch(&self, path, mask: AddWatchFlags) -> Result<WatchDescriptor>` (`:162`) and `pub fn read_events(&self) -> Result<Vec<InotifyEvent>>` (`:203`) are safe functions; their `unsafe` blocks are internal to `nix`. With `InitFlags::IN_NONBLOCK` a read with no event pending returns `EAGAIN`. Only `from_owned_fd`/`from_raw_fd` are `unsafe`, and the helper does not call them. Used through a Linux-only dev-dependency of `oxigent-it` (`[target.'cfg(target_os = "linux")'.dev-dependencies]`, the workspace `nix` with `inotify`); no crate is added to `Cargo.lock` | pass: feature `inotify`, no `unsafe` in the repository | — |

Notes for C001-T-100
- The macOS case-sensitivity query is not available through nix 0.32.0. `case_rule_at` returns `Unknown` on macOS (C001-IF-011 §6 failure path) until a nix release adds the variant. This is a residual risk with a parity note: macOS users on the default case-insensitive volume get a prompt where a case variant would have matched. Add it to architecture §6.1. P-01 confirms during C001-T-100: stay on `Unknown`, or revise C001-IF-011 §6 for the read-only probe (C001-OA-008 option 2).
- Record the nix feature names: `geteuid` needs `user`; `pathconf` needs `fs` + `feature` (`user` brings in `feature`); `killpg` needs `signal`.

Notes for the architect
- This needs a decision (P-01, deferred to C001-T-100): stay on macOS `Unknown`, or revise for the probe. An upstream PR to nix adding `CASE_SENSITIVE = libc::_PC_CASE_SENSITIVE` under `apple_targets` is small because libc already has the constant. Even if merged, it is usable only after a nix release that process-wrap also accepts (one nix major).
- If a later change drops the `user` feature, `pathconf` disappears unless `feature` is listed explicitly. Pin `fs`, `feature` and `user` explicitly in `[workspace.dependencies]`.

## C001-ADR-009 — WebFetch networking: host parsing, pinned resolution, proxy opt-in and connection seam

| Crate | Version pinned | Licence | rust-version | RustSec | Features |
|---|---|---|---|---|---|
| hyper | 1.13.0 | MIT | 1.63 | none for 1.x | `client`, `http1` |
| hyper-util | 0.1.21 | MIT | 1.85 | none filed | `tokio` (for `rt::TokioIo`) |
| tokio-rustls | 0.26.6 | MIT OR Apache-2.0 | 1.71 | RUSTSEC-2020-0019 only (old line) | `default-features = false`, `ring`, `tls12`, `logging` |
| rustls | 0.23.46 | Apache-2.0 OR ISC OR MIT | 1.71 | see ADR-001 | (shared with ADR-001) |
| url | 2.5.9 | MIT OR Apache-2.0 | 1.63 | RUSTSEC-2026-0592 patched ≥ 2.5.9 | default |
| idna (transitive, via url) | 1.1.0 | MIT OR Apache-2.0 | 1.57 | RUSTSEC-2024-0421 patched ≥ 1.0.0 | — |
| encoding_rs (step 14, Q-webfetchcharset-01) | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | 1.88 | none filed | default (`alloc`) |

| To-verify item | Finding (with source file:line or probe output) | Outcome (pass / fail) | §5 rule applied |
|---|---|---|---|
| `url` on C001-TS-0624 spellings | Probe output: `http://2130706433:8080/` → `Ipv4(127.0.0.1)`; `http://0x7f.1:8080/` → `Ipv4(127.0.0.1)`; `http://0177.0.0.1:8080/` → `Ipv4(127.0.0.1)`; `http://[::ffff:127.0.0.1]:8080/` → `Ipv6(::ffff:127.0.0.1)`, `to_ipv4_mapped()=Some(127.0.0.1)`, `Ipv6Addr::is_loopback()=false`; `http://[::ffff:7f00:1]:8080/` → same `Ipv6`, mapped `Some(127.0.0.1)`. All refused kinds of the §10 table are detectable (IPv4 forms normalised by the WHATWG parser, url/src/host.rs:276–333; mapped forms via `to_ipv4_mapped`, as ADR point 1 says) | pass | — |
| `url` on C001-TS-0652 spellings | `http://0.0.0.0:8080/` → `Ipv4(0.0.0.0)` unspecified; `http://0:8080/` → `Ipv4(0.0.0.0)` unspecified; `http://[::]:8080/` → `Ipv6(::)` unspecified; `http://zero.example.test:8080/` → `Domain(zero.example.test)` (refused at step 4 by resolution, as the scenario expects) | pass | — |
| Zone identifier `[fe80::1%25eth0]` (OA-005 fact 1, §10 step 2) | `ERR InvalidIpv6Address` | pass | — |
| §10 worked examples | `1684301000`, `0x646464c8`, `0144.0144.0144.0310` → `Ipv4(100.100.100.200)`; `[::ffff:100.100.100.200]`, `[::ffff:6464:64c8]` → mapped `Some(100.100.100.200)`; `[FD00:EC2::254]`, `[fd00:0ec2:0:0:0:0:0:0254]` → `Ipv6(fd00:ec2::254)`; `LOCALHOST.` → `Domain(localhost.)` (lower-cased, trailing dot kept) | pass | — |
| `idna` contains the RUSTSEC-2024-0421 fix | Resolved `idna 1.1.0` (only version in graph, via `url 2.5.9`); advisory patched range `>= 1.0.0` (advisory-db crates/idna/RUSTSEC-2024-0421.md). Fixed version: 1.0.0 | pass | — |
| hyper `CONNECT` upgrade API | `hyper::client::conn::http1::handshake(io)` (hyper-1.13.0/src/client/conn/http1.rs:150) → `(SendRequest, Connection)`; `Connection::with_upgrades()` (:304); `SendRequest::send_request` (:230); `hyper::upgrade::on<T: CanUpgrade>(msg) -> OnUpgrade` (src/upgrade.rs:106), `CanUpgrade` for `Response<B>` and `&mut Response<B>` (:355, :363); `Upgraded` (:66), `Upgraded::downcast` (:154). Probe compiles: TCP → `TokioIo` → handshake → `spawn(conn.with_upgrades())` → `CONNECT example.com:443` → `upgrade::on(resp)` → `TokioIo::new(upgraded)` → `tokio_rustls::TlsConnector::connect` | pass | — |
| No duplicate hyper / rustls / tokio-rustls | `cargo tree -d -e normal --target all`: no hyper, hyper-util, rustls, tokio-rustls, ring, url or idna duplicates. Duplicates present elsewhere: darling, getrandom (3), hashbrown, r-efi, syn (2/3), windows-sys 0.52 (ring) vs 0.61, peg-runtime/simdutf8 (build vs normal) | pass | — |
| reqwest 0.13 full custom-connector hook (C001-OA-005 sensitivity) | **No.** A user cannot supply their own connector or stream for every connection. `connector_layer` (client.rs:2475) only wraps reqwest's own connector service: the request type `Unnameable(pub(super) Uri)` and the response type `Conn { pub(super) inner, .. }` are sealed (src/connect.rs:1334–1352), so a layer can neither read the target URI nor build a `Conn` other than by calling the inner reqwest connector; the base `ConnectorService` is `pub(crate)` (:484). Other hooks are fixed-path only: `unix_socket` (Unix, client.rs:1829) and `windows_named_pipe` (client.rs:1846) take a path through sealed traits (connect.rs:1431, 1470) and disable TCP/proxy options. `dns_resolver` is bypassed for IP literals (hyper-util http.rs:559) | pass (condition for re-evaluation not met; ADR-009 candidate A stands) | row "reqwest 0.13 offers a full custom-connector hook" not triggered |
| encoding_rs decoding API (step 14) | `Encoding::for_label(&[u8]) -> Option<&'static Encoding>` (lib.rs:2774; WHATWG labels, e.g. `iso-8859-1` → `windows-1252` in probe, `bogus` → `None`); `for_label_no_replacement` (:2896); `for_bom` (:2921); `decode(&'static self, &[u8]) -> (Cow<str>, &'static Encoding, bool)` (:3039, BOM sniffing overrides the label, malformed → U+FFFD, bool = had errors); `decode_with_bom_removal -> (Cow<str>, bool)` (:3086); `decode_without_bom_handling -> (Cow<str>, bool)` (:3134); `decode_without_bom_handling_and_without_replacement -> Option<Cow<str>>` (:3231); streaming `new_decoder*` (:3392–3422) with `Decoder::decode_to_string` (:4113); `UTF_8` static (:1703), `name()` (:2940). Probe: `for_label(b"iso-8859-1").decode(b"caf\xe9")` → `windows-1252`, `café`, errors=false | pass | — |
| MSRV of hyper, hyper-util, tokio-rustls, url (≤ 1.98) | 1.63 / 1.85 / 1.71 / 1.63; idna 1.57; encoding_rs 1.88 | pass | — |

Notes for C001-T-100

- encoding_rs API for Q-webfetchcharset-01: `Encoding::for_label(charset_param)` falling back to `UTF_8` when absent or unknown, then `Encoding::decode(body)` (WHATWG "decode": a BOM overrides the label, malformed bytes become U+FFFD, the bool reports errors). `decode_without_bom_handling_and_without_replacement` exists if the spec prefers an error result over replacement characters. encoding_rs 0.8.44 is already in the graph through `grep-searcher` / `encoding_rs_io` (C001-ADR-006), so a direct dependency adds no crate; licence includes BSD-3-Clause.
- `for_label` follows the WHATWG Encoding Standard label table: `iso-8859-1`, `latin1`, `us-ascii` all map to `windows-1252`; a few labels map to the `replacement` encoding (use `for_label_no_replacement` to treat those as unknown).
- No `url` fallback applied: every spelling of C001-TS-0624 and C001-TS-0652 parses as the §10 table expects; the zone-identifier form is rejected by the parser.

Notes for the architect

- `url` keeps a trailing dot on domain hosts (`LOCALHOST.` → `localhost.`); the step-3 `localhost` and dotless rules must strip one trailing dot before comparing (the spec already names the trailing-dot form; implementation note for C001-T-062).
- For mapped IPv6 hosts, `Ipv6Addr::is_loopback()`/`is_unspecified()` return false; classification must go through `to_ipv4_mapped()` first (as ADR-009 point 1 already states). Recommend C001-T-062 tests cover exactly the probe spellings above.
- Upgrade path needs only `hyper` features `client` + `http1` and `hyper-util` feature `tokio`; a `http-body` implementation is needed for the request body (probe used a hand-written empty body; `http-body-util` is already in the graph through reqwest if `Empty` is preferred).

## C001-ADR-010 — Terminal input-buffer flush and Windows virtual-terminal query

| Crate | Version pinned | Licence | rust-version | RustSec | Features |
|---|---|---|---|---|---|
| nix (Unix only) | 0.32.0 | MIT | 1.69 | none open (see ADR-008) | `term` |
| crossterm_winapi (Windows only) | 0.9.1 (latest) | MIT | unset (edition 2018) | none | default |
| winapi (Windows only, transitive of crossterm_winapi) | 0.3.9 (latest) | MIT/Apache-2.0 | unset | none | `winbase`, `consoleapi`, `processenv`, `handleapi`, `synchapi`, `impl-default` and others (set by crossterm_winapi `Cargo.toml:37-45`) |
| winapi-util (Windows only) | 0.1.11 (latest) | Unlicense OR MIT | unset (edition 2021) | none | default (depends on windows-sys 0.61.2) |

| To-verify item | Finding (with source file:line or probe output) | Outcome (pass / fail) | §5 rule applied |
|---|---|---|---|
| `nix::sys::termios::tcflush` signature and feature; `FlushArg::TCIFLUSH` | Checked by source (Unix). `nix-0.32.0/src/sys/termios.rs:921` `pub fn tcflush<Fd: AsFd>(fd: Fd, action: FlushArg) -> Result<()>`, safe. `FlushArg::TCIFLUSH` is at `termios.rs:377-379` (`#[non_exhaustive]` libc_enum). The module is gated by `feature! { #![feature = "term"] }` (`src/sys/mod.rs:162-165`). `std::io::Stdin` implements `AsFd`, so `tcflush(std::io::stdin(), FlushArg::TCIFLUSH)` fits. | pass: feature `term` | — |
| `winapi_util::console::mode` exists, is safe, works on standard error | `winapi-util-0.1.11/src/console.rs:68` `pub fn mode<H: AsHandleRef>(h: H) -> io::Result<u32>` is a safe fn. `AsHandleRef` is implemented for `io::Stderr` (`win.rs:224`), and `HandleRef::stderr()` exists (`win.rs:138`). Probe in a new console window (`Start-Process`): `console::mode(stderr) = Ok("0x0007 VT=true")`, `mode(HandleRef::stderr()) = Ok("0x0007")`. Probe with standard error redirected to a pipe: `Err(Os { code: 6 })` (invalid handle), which is the "query failed" path. | pass | — |
| `crossterm_winapi::Console` methods `number_of_console_input_events`, `read_console_input` | `crossterm_winapi-0.9.1/src/console.rs:204` `pub fn number_of_console_input_events(&self) -> Result<u32>`. `:179` `pub fn read_console_input(&self) -> Result<Vec<InputRecord>>` reads exactly the pending count, so it does not block when the count is above 0. `:159` `read_single_input_event` blocks. `CONIN$` is opened through the safe `Handle::new(HandleType::CurrentInputHandle)` (`handle.rs:24-32, :143`). `KeyEventRecord { key_down, repeat_count, virtual_key_code, u_char }` is at `structs/input.rs:25-41`. Probe: `Console::from(CONIN$).number_of_console_input_events() = Ok(0)` runs in both runs. | pass | — |
| Flush method (FlushConsoleInputBuffer wrapper) | `grep -rn FlushConsoleInputBuffer crossterm_winapi-0.9.1/src` finds nothing. There is no flush method. | fail (no flush) | Row "crossterm_winapi::Console has no flush method": event-level drain (read records until none are pending, count Enter key-downs). A safe read exists, so there is no stop. |
| Windows console handling of a partial line when no read is pending | Probe under ConPTY: probeC-pty drives probeC through portable-pty 0.9.0. The driver types `abc` (no Enter) while the child sleeps 2.5 s with no read pending. Child output: `pending events before drain = Ok(6)`, `drained records = 6, key-down chars = "abc", enter key-downs = 0`, `pending after drain = Ok(0)`. The driver then types `y\r`, and the child's `stdin().read_line` → `Ok(3) "y\r\n"`. The partial line did not survive. A classic conhost window with real keyboard input was not tested (it needs a person typing), but ConPTY feeds the same console input buffer. | pass (under ConPTY) | Event-level drain (same row) confirmed; no stop |
| `crossterm_winapi::ConsoleMode` (fallback for the mode query) | `console_mode.rs:22` `ConsoleMode::new()` uses the **standard output** handle. `:44` `mode()` and `From<Handle>` exist. `HandleType` has no standard-error variant (`handle.rs:24-32`: Output, Input, CurrentOutput (`CONOUT$`), CurrentInput (`CONIN$`)). `Handle::from_raw` is `pub unsafe fn` (`handle.rs:103`). Probe: `ConsoleMode(CONIN$).mode = Ok(0x01f7)`, and `ConsoleMode::new()` (stdout) = `Ok(0x0007)` in a console. | n/a (fallback not needed); note: this fallback cannot target standard error safely | — |
| Licences | crossterm_winapi MIT, winapi MIT/Apache-2.0, winapi-util Unlicense OR MIT. All are allowed; `cargo deny check licenses` passed. | pass | — |
| rust-version | None of the three declares one. All build with `cargo +1.98` (depprobe and probeC). | pass | — |
| Does crossterm_winapi 0.9.1 depend on winapi 0.3? | Yes. `crossterm_winapi-0.9.1/Cargo.toml:37-38` has `[target."cfg(windows)".dependencies.winapi] version = "0.3.8"`. depprobe `cargo tree --target all -i winapi` → `winapi v0.3.9 └── crossterm_winapi v0.9.1`. winapi is in the graph, and deny.toml lists the windows-msvc targets. | yes (recorded) | — |
| RustSec state of crossterm_winapi, winapi, winapi-util; why winapi was not flagged | The advisory DB (2026-11-28) has no directory for `winapi`, `crossterm_winapi` or `winapi-util` under `crates/`, and `grep -rl winapi crates/` finds nothing. winapi has no RustSec advisory, not even an "unmaintained" one, so `unmaintained = "all"` has nothing to report. | pass (no flag) | — (the stop: P-01 row is not triggered) |
| winapi-util already in the tree | Yes, through ignore, walkdir and same-file (`cargo tree`: `same-file v1.0.6 └── winapi-util v0.1.11`, `ignore → winapi-util`). Same version, 0.1.11. | yes | — |
| `cargo deny check` | Passed on depprobe (advisories, bans, sources, licences). | pass | — |

Notes for C001-T-100
- Windows input flush: crossterm_winapi has no flush method. The event-level drain through `Console::read_console_input` on `CONIN$` is the mechanism. It removed a partial line typed while no read was pending (ConPTY probe), and its Enter key-down count gives the ERR-CLI-009 line count. Spec-revision item 13 (no cooked console read pending while a turn runs) stays consistent.
- Under ConPTY, conhost emitted `ESC[?9001h` (win32-input-mode request) and `ESC[6n` (cursor-position request, caused by portable-pty's `PSUEDOCONSOLE_INHERIT_CURSOR`, `portable-pty-0.9.0/src/win/psuedocon.rs:87`). The probe answered `ESC[1;1R`. This is input for C001-T-103.

Notes for the architect
- The §5 fallback for a missing `winapi_util::console::mode` ("query through `crossterm_winapi::ConsoleMode` on the standard-error handle") cannot be carried out safely. crossterm_winapi has no standard-error handle type, and `Handle::from_raw` is `unsafe`. The primary API passed, so this has no effect now. If that row is ever needed, it falls straight through to stop: P-01.
- The mintty question (§5 row on `IsTerminal` and MSYS ptys) was not verified here: it needs an interactive mintty session without a pseudo console. The tool's shell runs with piped stdio.
- winapi 0.3.9 is old (no release since 2020) but has no RustSec flag. It stays in the graph through crossterm_winapi and also portable-pty, if that crate is chosen. Watch it in the weekly `audit` job.

## Pseudo-terminal candidates (input to C001-T-103 and C001-ADR-011)

| Crate | Version pinned | Licence | rust-version | RustSec | Features |
|---|---|---|---|---|---|
| portable-pty | 0.9.0 (latest) | MIT; subtree MIT / Apache-2.0 / `BSD-2-Clause OR Apache-2.0` (serial2 0.2.39) / Unicode-3.0 | unset (edition 2018); builds with `cargo +1.98` | `cargo deny check advisories licenses` alone: **advisories ok, licenses ok** | default (none); Windows deps winapi 0.3.9, filedescriptor 0.8.3, winreg 0.10.1, shared_library; Unix dep **nix 0.28.0** |
| conpty (Windows only) | 0.7.0 (latest) | MIT; subtree windows 0.54 family, MIT OR Apache-2.0 | unset (edition 2021); builds with `cargo +1.98` | alone: **advisories ok, licenses ok** | default |
| expectrl | 0.9.0 (latest; `cargo info` without a version showed 0.5.2 as the MSRV-filtered default) | MIT; subtree MIT / Apache-2.0 / Unlicense OR MIT | unset (edition 2021); builds with `cargo +1.98` on Windows | alone: **advisories FAILED**: `pin-utils 0.1.1` unmaintained, **RUSTSEC-2026-0441** (repository archived 2026-10-01, "No safe upgrade is available"), reached through `nix 0.26.4` ← expectrl and ptyprocess 0.5.0; licences ok | default; Unix deps nix 0.26.4 and ptyprocess 0.5.0; Windows dep conpty **0.5.1** (windows 0.44) |
| nix `openpty` | 0.32.0 (already pinned) | MIT | 1.69 | none open | **no `pty` feature exists** in nix 0.32.0 (`Cargo.toml [features]`). `nix::pty` is gated by feature `term` (`src/lib.rs:168-171`), which is already in the pinned set. |

| To-verify item | Finding (with source file:line or probe output) | Outcome (pass / fail) | §5 rule applied |
|---|---|---|---|
| portable-pty: licence (no copyleft) | MIT, and the whole subtree is permissive. `cargo deny check licenses` ok. | pass | — |
| portable-pty: RustSec | `cargo deny check advisories` ok in an isolated probe (`<scratch>/pty-portable-pty`, repo deny.toml with targets). | pass | — |
| portable-pty: `unsafe` needed in the caller | Public API: `native_pty_system().openpty(PtySize)`, `slave.spawn_command(CommandBuilder)`, `master.take_writer()`, `try_clone_reader()`, `resize`, `Child::{try_wait, wait, process_id, kill, clone_killer}` (`src/lib.rs:92-165, 267`). There is no `pub unsafe fn` in `src/`; only internal `unsafe impl Send/Sync` (`win/mod.rs:133`, `win/psuedocon.rs:70-71`). `Child::as_raw_handle` returns a raw handle, which can only be used through `unsafe`. The ConPTY probe driver used no `unsafe`. On Unix the crate itself does `setsid` + `TIOCSCTTY` in `pre_exec` (`src/unix.rs:238-271`), so the child gets the pty as its controlling terminal without caller `unsafe`. | pass | — |
| portable-pty: ConPTY on Windows | Yes: `CreatePseudoConsole` (`win/psuedocon.rs:34, 83`). It prefers a side-loaded `conpty.dll` next to the executable and otherwise uses the system one (`:52-55`). It uses `PSUEDOCONSOLE_INHERIT_CURSOR` (`:27, :87`), so the harness must answer `ESC[6n`. The probe ran a child under it on Windows 11 and exchanged input and output. | pass | — |
| portable-pty: safe API sending a console control event | None. `kill()` is `TerminateProcess` (`win/mod.rs:43, :72`; `lib.rs:306`). `grep GenerateConsoleCtrlEvent\|CTRL_C_EVENT\|CTRL_BREAK` finds nothing. Ctrl+C can only be sent as byte `0x03` (or a win32-input-mode sequence) on the writer. | none (recorded) | Feeds the §5 rows on CTRL_C_EVENT and CTRL_BREAK_EVENT delivery (the C001-T-103 spike decides) |
| portable-pty: duplicate `nix` major | portable-pty 0.9.0 requires `nix ^0.28` (`Cargo.toml:65-66`). The workspace has nix 0.32.0 (process-wrap). This cannot be aligned: no portable-pty release uses 0.32. `multiple-versions = "warn"`, so `cargo deny` still passes. | fail (duplicate major, Unix dev-dependency only) | Row "Duplicate major versions (nix …)": align if possible, else a `deny.toml` skip naming the reason; architect informed |
| conpty: licence, RustSec, rust-version | MIT, advisories ok, licences ok (isolated probe). rust-version unset; builds with 1.98. | pass | — |
| conpty: `unsafe` in the caller | Public API: `conpty::spawn(cmd)`, `ProcessOptions::spawn(Command)`, `Process::{pid, wait(timeout), is_alive, resize, exit(code), set_echo, input() -> PipeWriter, output() -> PipeReader}` (`src/lib.rs:52`, `src/process.rs:58-147`). No `pub unsafe fn`; only internal `unsafe impl Send/Sync`. | pass | — |
| conpty: ConPTY on Windows; control event | It is a ConPTY wrapper on the `windows` 0.54 crate (Windows only, no Unix side). `exit(code)` is `TerminateProcess` (`process.rs:130-131, 466`). It has no control-event API. | ConPTY yes; control event none | As above |
| expectrl: licence, rust-version | MIT, licences ok; rust-version unset; builds with 1.98 on Windows. | pass | — |
| expectrl: RustSec | **Fails**: RUSTSEC-2026-0441 (pin-utils unmaintained) through nix 0.26.4, with no safe upgrade. expectrl 0.9.0 is the latest release. | **fail** | Row "Any crate: unmaintained advisory": pin a fixed version (none exists), otherwise the next candidate. expectrl is the last candidate (C) of the pseudo-terminal row, so it drops out. |
| expectrl: `unsafe` in the caller; ConPTY; control event | No `pub unsafe fn` (only `unsafe impl async_io::IoSafe`, `src/process/unix.rs:180`). On Windows it uses conpty **0.5.1** (older than 0.7.0). Control codes are bytes only (`ControlCode::EndOfText` = 0x03, `src/control_code.rs:9-17`, sent through `send`). It has no console control event API. | pass (unsafe); ConPTY yes; control event none | — |
| nix `openpty`: `unsafe` in the caller | Checked by source (Unix). `nix-0.32.0/src/pty.rs:256` `pub fn openpty(winsize, termios) -> Result<OpenptyResult>` is safe (`#[cfg(not(target_os = "aix"))]`). `forkpty` is `pub unsafe fn` (`:351`), `ptsname` is `pub unsafe fn` (`:196`), and `PtyMaster::from_owned_fd` is `pub unsafe fn` (`:61`). `ptsname_r` is safe but Linux and Android only (`:215-217`). The caller can give the slave fd to `std::process::Command` as stdio safely. Making it the child's **controlling terminal** (needed for `0x03` → SIGINT to the foreground group, and for `tcflush` semantics like a real terminal) needs `setsid` + `TIOCSCTTY` in `pre_exec`, which is `unsafe` in the caller (or would need a wrapper crate). | partial: `openpty` safe; controlling-tty setup needs `unsafe` | Input to C001-T-103 (candidate B on Unix) |
| nix `openpty`: ConPTY | Not applicable (Unix only). Candidate B on Windows is conpty 0.7.0. | n/a | — |

Notes for C001-T-100
- None directly. ADR-011 is the architect's.

Notes for the architect
- expectrl 0.9.0 fails `cargo deny` (RUSTSEC-2026-0441 through nix 0.26.4). Remove it from the candidate list unless a later release drops nix 0.26.
- portable-pty is clean on licences and RustSec and needs no caller `unsafe`. It adds a second nix major (0.28, Unix) and keeps winapi 0.3 in the graph. If chosen, it needs a `deny.toml` duplicate-version note for nix, or a skip if multiple-versions is ever set to deny.
- Candidate B on Unix (nix `openpty`) cannot set the controlling terminal without caller `unsafe` (`pre_exec`). Under C001-CON-16, B on Unix therefore only works if the tests do not need SIGINT from `0x03` or a controlling tty. The C001-T-103 spike should check this.
- None of the four candidates offers a safe API that sends CTRL_C_EVENT or CTRL_BREAK_EVENT to a child. Delivery depends on ConPTY turning byte `0x03` (or a win32-input-mode sequence; conhost requested mode `?9001h` in the probe) into the event. Ctrl+Break has no byte form. This keeps the §5 CTRL_BREAK_EVENT row open (stop: P-01 if no win32-input-mode encoding works).
- Release dates and maintenance activity of portable-pty, conpty and expectrl were not checked (no crates.io date in `cargo info`).

## C001-ADR-002 spike (C001-T-004)

`brush-parser` 0.5.0 in bash mode (`ParserOptions { posix_mode: false, sh_mode: false, .. }`),
tested by `crates/oxigent-core/src/permission/bash/spike_tests.rs` (16 tests, all passing; kept
as the regression suite of the C001-T-039 adapter). Run: `cargo test -p oxigent-core
permission::bash::spike`.

| C001-IF-011 §4.1 construct | Case | Outcome |
|---|---|---|
| Lists `&&`, `\|\|`, `;`, `&`, newline; pipelines `\|`, `\|&` | `spike_lists_and_pipelines_ts_0736` (C001-TS-0736), `spike_allowed_and_read_only_ts_0737` (C001-TS-0737) | pass: two subcommands for every separator |
| `\|&` | `spike_pipe_and_adds_stderr_duplication` | pass: parsed as `\|` plus a `2>&1` duplication on the left command |
| Subshells `( … )`, groups `{ …; }` | `spike_group_and_subshell`, C001-TS-0738 row 2 | pass |
| Command substitution `$( … )`, also inside double quotes and nested | `spike_substitution_inside_double_quotes`, C001-TS-0738 row 3 | pass: the word parser (`brush_parser::word::parse`) yields `CommandSubstitution` pieces, parsed again recursively |
| Backquotes, also inside double quotes | `spike_backquotes_inside_double_quotes`, C001-TS-0738 row 4 | pass: `BackquotedCommandSubstitution` pieces |
| Process substitution `<( … )`, `>( … )` | `spike_process_substitution` | pass: `ProcessSubstitution` items and redirect targets carry the inner command list |
| `if`, `while`, `until`, `for`, function definitions | `spike_if_while_until_function`, C001-TS-0738 row 5 | pass: conditions and bodies are walked; `for` values are walked for substitutions |
| `case` patterns | `spike_case_patterns` | pass |
| `[[ ]]`, `(( ))` | `spike_extended_test_and_arithmetic` | pass: no simple command of their own; substitutions in their operands are walked (`ExtendedTestExpr` words, the arithmetic text) |
| Here-documents, unquoted and quoted delimiters, `<<-` | `spike_here_documents` | pass: `requires_expansion` is true only for an unquoted delimiter, so only then is the body walked for substitutions |
| Redirections of §4.6 (`<`, `>`, `>>`, `>\|`, `&>`, `&>>`, `N>`, `N>>`, `<>`, `2>&1`) | `spike_redirections_of_ifc_011_4_6` | pass: operator, file descriptor and target as written; a duplication is `Duplicate`, not a file operand |
| Leading assignments | `spike_leading_assignments` | pass: `AssignmentWord` items in the prefix, value as written; substitutions in values are walked |
| Unparseable: trailing `&&`, unterminated quote, unterminated here-document, unclosed `(` and `$(` | `spike_unparseable_ts_0739` (C001-TS-0739, C001-REQ-0729) | pass: every case is a parse error |

**Source positions (§4.4).** Every simple command carries a `SourceSpan` with byte offsets
(`SimpleCommand::location()`); the matching text is cut from the input by that span, quotes and
escapes as written (`spike_source_spans_give_matching_text`, multi-byte text included). The §4.4
white-space reduction and the §4.3 stripping are adapter work in C001-T-039.

**Notes for C001-T-039.** Words inside substitutions are not parsed into the tree: the adapter
parses each word with `brush_parser::word::parse` and each substitution body again with the
program parser, as the spike walker does. The body of an unquoted here-document is walked as
double-quoted text.

**Decision: adopt.** `brush-parser` meets every §4.1 construct; C001-T-039 proceeds with the
adapter. The `tree-sitter-bash` fallback of C001-ADR-002 is not needed.

## C001-ADR-005 robustness gate (C001-T-005)

Gate: `crates/oxigent-tools/tests/markdown_gate.rs` (C001-TC-006). Each input converts on a new
thread with the default stack size (2 MiB, the size of a `spawn_blocking` thread).

| Input | htmd 0.7.0, debug | htmd 0.7.0, release | Own converter (html5ever 0.40.1 tokenizer), debug | Own converter, release |
|---|---|---|---|---|
| 100 000 nested `div` | not finished within 10 s | not finished within 10 s | 0.9 s | 0.07 s |
| 100 000 nested `ul`/`li` | not finished within 10 s | not finished within 10 s | 1.5 s | 0.16 s |
| 10 MiB page (75 000 paragraphs with links, bold, code, entities) | not finished within 10 s | finished, 7.1 MB output | 5.0 s | 0.62 s |

Measured on Windows 11 x86_64 (this machine); CI repeats the gate on Linux, macOS and Windows.
C001-T-003 had already found that htmd's walker recurses once per nesting level and overflows a
2 MiB stack at about 2 000 levels in release builds; at 100 000 levels the html5ever tree builder
under htmd also does not finish within the bound.

**Decision: htmd fails the gate; candidate B is used** (`10-strategy.md` §5 row "C001-ADR-005: htmd
fails the robustness gate": own converter on `html5ever` under the same fixtures). The architect
writes the superseding ADR for C001-ADR-005.

**Converter** (`crates/oxigent-tools/src/web_fetch/markdown.rs`, `html_to_markdown`, `page_text`):
- Built on the `html5ever` tokenizer, not its tree builder: tokens stream through small state
  stacks, with no recursion and no tree, so cost is linear in the input and independent of the
  nesting depth.
- List and quote nesting add indentation up to 32 levels; deeper levels are written at level 32.
  Empty list items write nothing. Output is capped at 32 MiB.
- Rules of C001-ADR-005 rule 2: ATX headings, fenced code blocks (language from
  `class="language-…"`), inline links and images, GFM tables, `**`/`*` emphasis, `---` rules,
  `>` quotes. The content of `script`, `style`, `noscript`, `template`, `iframe`, `head` and
  `title` is dropped.
- `page_text` converts only `text/html` (media-type essence, any parameters); other content
  passes unchanged (C001-TS-0619).

**Fixtures** (`crates/oxigent-tools/tests/fixtures/markdown/`): C001-TS-0618, lists, a table,
links and images, nested code with a language and inline code containing a backtick, entities,
dropped elements, headings, emphasis, quote, rule and line break, each with its golden Markdown
file.

**Time bound.** The 10 s bound applies to the shipped (release) build: the CI `test` job runs
`cargo test --release -p oxigent-tools --test markdown_gate` on all three platforms. Debug and
coverage builds run the same hostile inputs on a default-size stack (so an abort is caught there
too) with a 60 s watchdog against hangs, because unoptimised code is about ten times slower.
The html5ever, markup5ever and tendril crates are optimised in debug builds
(`[profile.dev.package.*]`).

## Pseudo-terminal backend (for C001-ADR-011) — C001-T-103 spike

Spike: `spikes/pty/` (own workspace, `unsafe_code = "forbid"`), run by
`.github/workflows/spike-pty.yml` on `ubuntu-latest`, `macos-latest` and `windows-latest`
(run 46261133939) and locally on Windows 11; both were deleted after C001-ADR-011 was accepted and
remain in the history (commits bdc257a and later). A probe child echoes each input line and reports
every interrupt and termination it receives (tokio signal handlers: SIGINT/SIGTERM on Unix,
CTRL_C/CTRL_BREAK on Windows) without exiting on them. No `unsafe` code in any driver.

| Step | A `portable-pty` 0.9.0 — Linux | A — macOS | A — Windows (ConPTY) | B `nix::pty::openpty` — Linux | B — macOS | B `conpty` 0.7.0 — Windows |
|---|---|---|---|---|---|---|
| Spawn, type a line, read it back | pass | pass | pass | pass | pass | pass |
| Interrupt: byte `0x03` on the input | pass (SIGINT: the pty is the controlling terminal) | pass | pass (CTRL_C_EVENT), see the note | **fail**: no SIGINT (no controlling terminal without `unsafe` `pre_exec`) | **fail** (same) | pass (CTRL_C_EVENT) |
| Interrupt: win32-input-mode Ctrl+C `ESC[67;46;3;1;8;1_` | n/a | n/a | pass | n/a | n/a | pass |
| Interrupt: `kill(pid, SIGINT)` (nix, safe) | pass | pass | n/a | pass | pass | n/a |
| Termination: `kill(pid, SIGTERM)` | pass | pass | n/a | pass | pass | n/a |
| Termination: win32-input-mode Ctrl+Break `ESC[3;70;0;1;8;1_` (and with ENHANCED_KEY, `Cs=264`) | n/a | n/a | pass (CTRL_BREAK_EVENT) | n/a | n/a | pass |
| Probe still reads input after the events | pass | pass | pass | pass | pass | pass |

Candidate C `expectrl` 0.9.0 was not run: it fails `cargo deny` (RUSTSEC-2026-0441 through
nix 0.26.4, no safe upgrade), so it drops out under the §5 RustSec row (C001-T-003).

**Note: inherited "ignore Ctrl+C".** A Windows process started by a parent that ignores Ctrl+C
inherits that flag: with the driver started from Git Bash (locally and on the runner), neither
`0x03` nor the Ctrl+C key sequence raised CTRL_C_EVENT in the probe, while Ctrl+Break still did;
started from PowerShell, both raised it. Neither crate creates a new process group
(`portable-pty` `win/psuedocon.rs:145`, `conpty` `process.rs:315`), so the flag comes from the
ancestors. The CLI tests that deliver Ctrl+C on Windows must therefore run from a test process
that does not ignore Ctrl+C (the CI `test` job runs `cargo test` from PowerShell). Whether the
`oxigent` binary should re-enable Ctrl+C itself is a question for the architect (C001-T-088);
re-enabling needs `SetConsoleCtrlHandler(NULL, FALSE)`, which has no safe wrapper in the pinned set.

**ConPTY cursor query.** `portable-pty` creates the pseudo console with
`PSEUDOCONSOLE_INHERIT_CURSOR`; the harness must answer the `ESC[6n` query (the spike answers
`ESC[1;1R`), or the child's output stalls.

**Recommendation for C001-ADR-011: candidate A, `portable-pty`, on all three platforms.**
- One safe API on Linux, macOS and Windows; on Unix it makes the pty the child's controlling
  terminal itself, so byte `0x03` delivers SIGINT as a real terminal does, with no `unsafe` in the
  workspace (C001-CON-16). Candidate B on Unix cannot do that without `unsafe` `pre_exec`.
- Interrupt delivery: Unix — byte `0x03` on the input (or `nix::sys::signal::kill` with SIGINT);
  Windows — byte `0x03` on the ConPTY input raises CTRL_C_EVENT.
- Termination delivery: Unix — `kill` with SIGTERM; Windows — the win32-input-mode Ctrl+Break key
  sequence raises CTRL_BREAK_EVENT. This is the first mechanism of the §5 row "Windows
  CTRL_BREAK_EVENT delivery without `unsafe` in the workspace", so no stop is needed.
- Costs: a second `nix` major (0.28, Unix, dev-dependency of `oxigent-it` only) next to 0.32 —
  `deny.toml` `multiple-versions = "warn"` keeps `cargo deny` passing; per the §5 duplicate-version
  row this is recorded for the architect. `winapi` 0.3 stays in the graph (no RustSec advisory).

**§5 outcome rules applied.** Pseudo-terminal backend: candidate A works on every platform (no
fallback). CTRL_C_EVENT: byte `0x03` works (no fallback). CTRL_BREAK_EVENT: win32-input-mode
encoding works (the row's first mechanism; no stop).

**Pinned by C001-T-077 (C001-ADR-011 rules 1, 6 and 7).** `portable-pty = "=0.9.0"` in the
workspace dependencies, a normal dependency of the unpublished `oxigent-it` only (the harness is
library code in `crates/oxigent-it/src/cli/`). Its `nix` 0.28 has a `deny.toml` `[bans] skip`
entry; `cargo tree -i nix@0.28.0 --target all` shows `portable-pty` → `oxigent-it` as the only
path. `cargo deny check licenses bans advisories sources` passes.

## Dependencies added by implementation tasks

Each crate added outside the ADRs, with the reason (constitution principle 7). Licences and
advisories are checked by `cargo deny check` on every pull request.

| Crate | Added by | Where | Reason |
|---|---|---|---|
| `serde` 1 (`derive`) | C001-T-006 | `oxigent-protocol` | JSON traits of the protocol types; named by C001-COMP-001 and C001-IF-002 §1 ("only `serde` and `serde_json`") |
| `serde_json` 1 (`float_roundtrip`) | C001-T-006 | `oxigent-protocol` | `serde_json::Value` in the public API (C001-CON-12) and the JSON form of C001-IF-003. `float_roundtrip` makes f64 costs survive a JSON text round trip exactly (C001-REQ-0118); `jsonschema` enables the same feature workspace-wide (C001-ADR-004 section) |
| `proptest` 1 | C001-T-006 | dev-dependency of `oxigent-protocol` | Property tests of the round trip and of unknown-field tolerance (C001-TS-01033, C001-TS-01034); named by C001-T-006 step 5 |
| `trybuild` 1 | C001-T-006 | dev-dependency of `oxigent-it` | Downstream compile and compile-fail fixtures of C001-TC-001 (C001-TS-01042, C001-TS-01043); named by C001-T-006 Targets |
| `jsonschema` 0.63.2 (no default features) | C001-T-008 | `oxigent-it`; dev-dependency of `oxigent-protocol` | Schema registry helper `oxigent_it::schema` (C001-ADR-004 item 8). `oxigent-protocol` tests include the helper by path instead of depending on `oxigent-it`, which would form a dev-dependency cycle and build the whole workspace for protocol tests |
| `serde_json` 1 | C001-T-008 | `oxigent-it` | `Value` documents validated by the schema helper |
| `syn` 2.0.119 (`full`) and `serde_json` 1 | C001-T-008 | `scripts/ci/signature-sheets` (own workspace, CI tool, not shipped) | `syn` parse of the signature-sheet blocks and reading the rustdoc JSON, named by C001-T-008 Targets. Rustdoc JSON comes from the pinned `nightly-2026-11-28` in the `doc` job, because the format is unstable |
| `tokio` 1.54.1 (`sync`, `time`, `macros`), `tokio-util` 0.7.20, `futures-core` 0.3.34 | C001-T-009 | `oxigent-model` | Model-client seam of C001-IF-014 §1: async `send` with a `CancellationToken`, an event `Stream`, scripted delays on the tokio clock. tokio is the runtime every ADR assumes (reqwest, hyper-util, process-wrap `tokio1`), first added here because the seam is the first async code |
| `futures-util` 0.3.34 | C001-T-009 | `oxigent-model` behind feature `mock`; dev-dependency | `stream::unfold` for the mocked client's event stream; `StreamExt` in tests |
| `tokio`, `hyper` (`server`, `client`, `http1`), `hyper-util` (`tokio`), `futures-util`; new: `http-body-util` 0.1.5, `bytes` 1.12.2 | C001-T-012 | `oxigent-it` | The in-process mock Messages API server (`mock_api`) and its standalone `mock-api` binary. `hyper` and `hyper-util` are the C001-ADR-009 pins; `http-body-util` and `bytes` are hyper's body helpers, already in the graph through reqwest |
| `thiserror` 2 | C001-T-018 | `oxigent` | The public error enum, which C001-IF-001 §13 and C001-T-018 name |
| `tracing` 0.1 (no default features, `std`) | C001-T-018 | `oxigent`, optional behind the non-default feature `tracing` | `TracingSink` of C001-IF-001 §12 |
| `criterion` 0.8.2 (no default features, `cargo_bench_support`; Apache-2.0 OR MIT, MSRV 1.86) | C001-T-104 | dev-dependency of `oxigent-core` | The C001-NFR-001 benchmark `benches/agent_step.rs` (C001-TC-091), which `60-test-plan.md` names as a criterion benchmark with `iter_custom`. Without default features: no `plotters`, no `rayon`, no HTML reports |
| `nix` 0.32.0 (C001-ADR-003 pin) | C001-T-031 | Unix dev-dependency of `oxigent-core` | Sets the umask to 0022 in `tests/store.rs`, so the owner-only mode checks of C001-TC-029 (C001-NFR-007 method) do not depend on the runner. No new third-party crate |
| `proptest` 1 | C001-T-037 | dev-dependency of `oxigent-core` | Property test of the rule grammar on arbitrary strings (C001-TC-035, "no panic on any string"); named by C001-T-037 step 1. No new third-party crate |
| `url` 2.5.9 (C001-ADR-009 pin, already a dependency of `oxigent-model`) | C001-T-044 | `oxigent-core` | The host of a WebFetch URL for `domain:` rules (C001-REQ-0604, C001-REQ-0605), with WHATWG parsing of user information, ports and case; the task names `url` until the web tool's parser of C001-T-062. No new third-party crate |
| `oxigent-core` (path), `oxigent` feature `tracing`, `tracing` 0.1 | C001-T-028, C001-T-117 | dev-dependencies of `oxigent-it` | The shared session-test helpers and the session task for C001-TC-007, and a minimal recording `tracing` subscriber for C001-TS-01103. No new third-party crate |

| `rcgen` 0.14.10 (no default features, `ring`, `pem`, `crypto`; MIT OR Apache-2.0) | C001-T-064 | dev-dependency of `oxigent-it` | Generates, per test run, the test root and the leaf certificate of the TLS page server that C001-TC-108 needs ("over TLS with a certificate the test trusts"); no key material is committed. The ring backend keeps `aws-lc-sys` out (C001-NFR-004 check (b)) |
| `process-wrap` 11.0.0 (C001-ADR-003 pin), feature `creation-flags` added | C001-T-146 | `oxigent-core` | C001-ADR-013 rule 2: the `CreationFlags(CREATE_NO_WINDOW)` wrapper of the runner's Windows starts (D-057). No new third-party crate and no new `windows` feature (section "C001-ADR-013" below); `Cargo.lock` unchanged |
| console-check helper program, no dependency | C001-T-146 | `tools/console-check/` (own workspace, test tool, not shipped) | C001-ADR-014: the console probe, the console-list reader and the Git Bash wrapper of the console checks (C001-TC-124). One foreign declaration, `GetConsoleProcessList` (kernel32), in its one `#[allow(unsafe_code)]` module; the package denies `unsafe_code` elsewhere. Built by `cargo build --locked --release --manifest-path tools/console-check/Cargo.toml --target-dir target/console-check` from the repository root (the Windows step of the `test` job and `crates/oxigent-it/src/console.rs`). CI: `cargo deny --manifest-path tools/console-check/Cargo.toml --config deny.toml check licenses bans advisories sources` in `deny` (cargo-deny 0.22: both options are top-level, before `check`), `cargo fmt --check --manifest-path tools/console-check/Cargo.toml` in `fmt`, `cargo clippy --locked --manifest-path tools/console-check/Cargo.toml --target x86_64-pc-windows-msvc -- -D warnings` in `clippy` |

## CI tools (C001-T-095)

Tools that CI installs, not crates of the workspace (SW-B-19, SW-B-23, plan critic CR-80):

| Tool | Version | Job | Purpose |
|---|---|---|---|
| Rust toolchain `nightly-2026-11-28` | pinned | `doc`, `semver`, `coverage-doctests` | Rustdoc JSON (format version 61) for the signature sheets and the semver step of C001-TS-01042; doc-test coverage, which `cargo llvm-cov --doctests` counts on nightly only |
| `llvm-tools-preview` of `nightly-2026-11-28` | the toolchain's | `coverage-doctests` | Coverage instrumentation of that nightly, with the features of the `coverage` job (`oxigent-model/mock,oxigent-model/test-connector`) |
| `cargo-semver-checks` | 0.52.0 (`cargo install --version 0.52.0 --locked`) | `semver` | Reads rustdoc JSON format version 61 of `nightly-2026-11-28`; compares the normal and the `cfg(oxigent_semver_probe)` builds of `oxigent-protocol` and `oxigent` with `--release-type minor` |

## C001-ADR-013 — Windows console of runner starts

C001-T-146 registers `process-wrap`'s `CreationFlags(CREATE_NO_WINDOW)` (`0x0800_0000`, a private
constant of `crates/oxigent-core/src/process/runner.rs`) with `JobObject` and `KillOnDrop` for every
Windows start of the runner: the Bash tool, the key helper and the session query.

- **No new crate, no new `windows` feature.** `cargo tree -e features -i windows --target
  x86_64-pc-windows-msvc` before and after the change lists the same 11 `windows` features
  (`windows` v0.62.2); the only new lines are the edges of `process-wrap` feature
  `creation-flags`. `cargo deny check`: `advisories ok, bans ok, licenses ok, sources ok`.
  `Cargo.lock` is unchanged.
- **Start-up time per command** (Windows 11 dev machine, debug build, `bash --noprofile --norc -c
  true` through `runner::run`, 30 starts after one warm-up, two series each): with the flag a median
  of 148 to 151 ms (p90 163 to 246 ms); without it 108 to 110 ms (p90 118 to 146 ms). The flag adds
  about 40 ms per start: Windows creates a hidden console and its console host for the shell.
- **The job still empties when the tree ends** (rule 6, item 2): pass. C001-TS-0572, row "the
  developer interrupts the turn", records the shell, its two probes and the `conhost.exe` that
  Windows starts for the tree's console (a child of a process of that console), and checks that
  none exists when the call has ended.
- **C001-NFR-002 on Windows** (rule 6, item 3): pass. The dispatched `ci` run 47956972518 / 1 on
  `d13142a` (job `nfr (windows-latest)`, `nfr002_nfr_loop_50_runs_per_variant`, release build): 50
  runs per variant with 0 repeated and 0 failed; maximum 39.5 ms (`sdk_interrupt`), 38.5 ms
  (`sdk_cancel`), 57.0 ms (`cli_ctrl_c`) and 46.2 ms (`cli_terminate`). The `nfr` jobs of Linux and
  macOS in the same run are green.

## C001-ADR-015 — Windows console line reader

C001-T-139 step 3 (D-052; 3ee77fc, 287a7ac, 1c648ba, 0dbfa81) builds each line of a Windows console
standard input from key events (`crates/oxigent-cli/src/terminal/windows.rs` › `ConsoleLines`, the
editor in `terminal/line_editor.rs`).

- **Calls of the pinned `crossterm_winapi` 0.9.1** (rule 10): `Handle::input_handle` (the
  standard-input handle; a standard handle is not closed on drop), `Console::number_of_console_input_events`
  (the console test of `ConsoleLines::open`, and the 10 ms poll), `Console::read_single_input_event`
  (one event per call, only once one is waiting, so it never blocks and never reads past a line's
  Enter). The echo goes to `CONOUT$` through `std::fs::OpenOptions`. The drain of C001-ADR-010
  (`Handle::current_in_handle`, `Console::read_console_input`) is unchanged.
- **No new crate, no new feature, no `unsafe` code.** `Cargo.toml` and `Cargo.lock` are unchanged
  since 2334c95; `cargo tree -e features -i crossterm_winapi --target x86_64-pc-windows-msvc` lists
  only its `default` feature, used by `oxigent-cli`. The console mode is never read for the reader
  or changed.

## Spec questions raised during implementation (for C001-T-100)

- **C001-IF-002 §1 vs C001-REQ-0118 (unknown fields).** §1 says unknown fields "are ignored";
  C001-REQ-0118 and C001-T-006 step 3 require a lossless round trip. C001-T-006 keeps unknown fields
  of message-level structs and `ApiAssistantMessage`/`ApiUserMessage` in a private field, so they
  round-trip; inside content blocks, `Usage`, `ModelUsage`, `ImageSource`, `ToolResultBlock`,
  `CompactMetadata` and `PermissionDenial` they are dropped (the sheet's public shapes leave no room).
- **C001-IF-002 §1 vs C001-IF-003 (None fields).** §1: "`None` fields are omitted on write";
  `message.schema.json` makes `parent_tool_use_id` (assistant, user, stream_event) and `status`
  (status message) required and nullable. C001-T-006 follows the schema and writes `null` for these.
- **C001-TS-01033 (new system subtype).** An unknown system `subtype` maps to
  `Message::System(SystemMessage::Unknown(_))` (C001-IF-002 §1, §4), which the scenario calls "the
  unknown-message variant".
- **`ToolResultContent` has no unknown variant.** A tool result with an unknown content item reads as
  `UserContentBlock::Unknown(raw)`.
- **C001-T-007 text** lists a "mode change" system message that C001-IF-002 §4 does not define.
- **C001-IF-002 §8 / C001-IF-003: no JSON form for the permission values** (defect D-001, raised by
  C001-T-007). Resolved in the C001-T-100 revision: snake_case everywhere (C001-IF-002 §6, the
  C001-IF-003 `$defs`, Q-permjson-01); C001-T-007 follows it.
- **C001-T-007 `DiagnosticCode`** is named by the task but not by C001-IF-002 §7
  (`Diagnostic.code: Option<String>`); added as an extra closed enum of the ERR-DIAG codes, the
  sheet field kept. §7 values have no serde form (§8 covers §2-§6 only).
- **`PermissionRule` grammar** (C001-IF-011 §2) does not say how parentheses inside a specifier are
  handled (`Bash(echo ( )`, `Bash(echo ))`); C001-T-037 needs the answer.
