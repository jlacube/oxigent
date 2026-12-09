---
id: "C001-IF-010"
artifact: spec/interface
change: "CHG-001"
phase: 10-spec
status: draft
kind: conventions
---
# C001-IF-010 — Storage directory layout and file conventions

Own files of C001-DEC-009 (Q-names-02, Q-ownfiles-01). File formats: C001-IF-007 (settings and
saved permissions), C001-IF-008 (trust record), C001-IF-009 (transcripts). Owners: C001-COMP-006
(settings, trust, saved permissions) and C001-COMP-007 (sessions, spill files).

## §1 Storage directory
- The storage directory is the `storage_dir` option when set (C001-REQ-0808), else `.oxigent` in
  the user's home directory: `$HOME/.oxigent` on Linux and macOS, `%USERPROFILE%\.oxigent` on
  Windows (`std::env::home_dir`).
- The storage-directory option moves every file of §2, the user memory file included.
- It is created on the first write, never on a read. It is resolved at start, before the settings
  load and the session lookup of §4 (C001-SPEC-STATES §5, Resolving). A storage directory that
  cannot be resolved at the start of a persisted session, new, resumed, continued or forked (no
  `storage_dir` option and no home directory), fails the start with `Error::Storage` (ERR-STO-001) whose `path` is the unexpanded default
  `~/.oxigent` and whose `source` is an `io::Error` of kind `NotFound`; a resume or a continue
  therefore gets this error, not `Error::SessionNotFound`. With persistence off it is no error,
  and a resume or a continue then finds no transcript (§4). A failure to save a permission update
  or a trust answer only warns (C001-REQ-0763).
- **Files of a new session** (Q-transcriptcreate-01, D-017). A new persisted session, which
  includes a fork's new session and a continue that finds no session, gets its session ID at start
  (C001-REQ-0902) but creates none of its session files there. Its files are created during the
  first turn's setup, after the turn-start settings reload and before that turn's first model
  request (C001-SPEC-STATES §1), in this order:
  `projects/<key>/` with `project.json` when they do not exist yet (§3), `sessions/`, the session
  lock (§5), then the transcript with its `session_start` record (C001-IF-009; C001-REQ-0901). A
  failure to create any of them ends that turn with a result message of subtype
  `error_during_execution`, terminal reason `turn_setup_failed` and an errors list naming the path,
  and no model request is sent (C001-REQ-0145). The session stays open, and the setup of each
  later turn tries again while its transcript does not exist or, for a fork, still lacks records
  to copy ([architecture.md](../60-architecture/architecture.md) §6.2). The transcript exists once the
  file at its path is a transcript by the rule of §4, which the setup applies as every lookup
  does: its first line is a complete `session_start` record. A later setup takes only the steps
  that have not succeeded:
  - a session lock already taken stays held and its file is not opened again (§5);
  - a file at the transcript's path that is no transcript, empty or holding only a cut
    `session_start` line, is removed and the transcript created;
  - a file that is the transcript is kept, also when the write of its `session_start` line
    reported an error, and for a fork only the records not yet copied are appended to it, after
    the removal of a cut final line (C001-IF-009).
- **Transcript created at a later turn.** It holds what the session's history holds, so that a
  resume restores the history that later requests send (C001-REQ-0912): its `session_start`
  record, for a fork the copied records (§4), then the records of that turn and of the turns after
  it. A turn that ends with `turn_setup_failed` adds its user message neither to the history nor
  to the transcript (C001-SPEC-STATES §1), so nothing of the earlier turns is recorded. The rule
  covers every `turn_setup_failed` turn, also one of a session whose transcript exists and whose
  prompt record cannot be appended before the first request: the prompt joins the history only
  once its record is written ([architecture.md](../60-architecture/architecture.md) §6.2).
- A resumed session, or a continued session that found a transcript, neither forked, keeps its
  start steps: after the lookup of §4, the session lock of §5, persistence on or off, and the
  transcript append of the interrupted-call result (C001-REQ-0917; none with persistence off,
  C001-REQ-0925) run at start. An I/O failure in these two steps fails the start with
  `Error::Storage` (ERR-STO-001) naming the file, before any model request, and a lock
  already taken is released (Q-resumestorage-01): the session lock file cannot be opened, created
  when missing, or locked, for a reason other than a lock held elsewhere, which is
  `Error::SessionInUse` (§5); or the interrupted-call result cannot be appended to the transcript.
  An I/O failure of the lookup is no storage error (§4).
  The rule: a storage failure at start is `Error::Storage`; one inside a turn ends that turn with
  a result message (C001-REQ-0145).

## §2 Layout
```text
<storage dir>/                                  0700
├── settings.json                               user settings file (C001-IF-007)          0600
├── settings.json.lock                          lock file of §5                            0600
├── CLAUDE.md                                   user memory file; read only by the runtime
├── trust.json                                  trust record, trusted folders only (C001-IF-008) 0600
├── trust.json.lock                                                                         0600
└── projects/                                   0700
    └── <project key>/                          §3                                          0700
        ├── project.json                        {"v":1,"path":"<canonical path>"}           0600
        ├── permissions.json                    saved-permission file (C001-IF-007)        0600
        ├── permissions.json.lock                                                           0600
        ├── sessions/                                                                       0700
        │   ├── <session-id>.jsonl              transcript (C001-IF-009)                    0600
        │   └── <session-id>.lock               session lock of §5                          0600
        └── spill/                                                                          0700
            └── <session-id>/                   spill directory                             0700
                └── <tool-use-id>.<ext>         spill file: .txt, or the image extension    0600
```
Modes apply on Linux and macOS; on Windows files inherit the profile directory's access control
list (C001-REQ-0828, C001-REQ-0907, C001-NFR-007). Modes are set at creation (`OpenOptions` mode
and `DirBuilder` mode), not by a later `chmod`, so the umask cannot widen them.

## §3 Canonical path and project key
- **Canonical path** of a directory: `std::fs::canonicalize` (absolute, `.` and `..` resolved,
  symbolic links resolved); on Windows the `\\?\` prefix is removed when the remainder is a drive
  path, and the drive letter is upper case. Text form: UTF-8; a path that is not valid Unicode is
  encoded with `to_string_lossy` for keys only.
- **Project key** = the 16 lowercase hexadecimal digits of the 64-bit FNV-1a hash (offset basis
  `0xcbf29ce484222325`, prime `0x100000001b3`) of the canonical path's UTF-8 bytes
  (C001-REQ-0906). FNV-1a is specified here so that the key is stable across releases and
  platforms without a dependency.
- **Collision rule.** `project.json` records the canonical path. When it names another path, the
  runtime tries `<key>-1`, `<key>-2`, … and uses the first directory whose `project.json` matches
  or that does not exist.
- The trust record and session lookup compare canonical paths as strings. The trust record holds
  only folders trusted with "trust and remember"; a "do not trust" answer writes nothing
  (C001-REQ-0826, Q-trustno-01).

## §4 Session lookup
- **Transcript** (critic CR-73). A file at `sessions/<id>.jsonl` is a transcript when its first
  line is a complete `session_start` record: the line ends with `\n` and parses as a
  `session_start` record (C001-IF-009). A file without such a first line, an empty file included,
  is no transcript. A setup that failed or was killed while it created the transcript can leave
  one; its session removes it at a later setup (§1), and a session that ends first leaves it
  behind. Both searches judge each file by this rule, from the file alone: a resume counts a file
  that is no transcript as no match, and a continue skips it. A file whose first line cannot be
  read counts as found, and fails the start as a transcript that cannot be read (below).
- **Resume** (C001-REQ-0911, C001-REQ-0918, C001-REQ-0920): the ID must parse as a UUID before any
  path is formed. Then `projects/*/sessions/<id>.jsonl` is searched, the project of the `cwd`
  option first. No match: `Error::SessionNotFound`.
- **Continue** (C001-REQ-0908): among the files `projects/<key>/sessions/*.jsonl` of the primary
  working directory that are transcripts, the one with the latest modification time; ties broken
  by the larger file name.
- **I/O failures of the lookup.** A directory that cannot be listed, or a file whose metadata
  cannot be read, during either search counts as no match, so the lookup never fails with
  `Error::Storage`: a resume gets
  `Error::SessionNotFound` (C001-REQ-0918), a continue starts a new session or gets
  `Error::SessionNotFound` (C001-REQ-0909, C001-REQ-0928). A transcript that is found but cannot
  be read fails the start with `Error::TranscriptUnreadable` (ERR-SES-004; C001-IF-009).
- **Working directory and project key of a resumed session** (C001-REQ-0929; Q-resumecwd-01,
  confirmed by P-01 in Round 12, Q-assumptions-01). The session runs in the directory recorded in its transcript
  (C001-IF-001 §10). New records are
  appended to the transcript file where it was found, in the project of the recorded directory,
  whatever the key of the resuming query's `cwd` option. A later continue from the recorded
  directory finds the session; a continue from the resuming query's directory does not.
- **Fork** (C001-REQ-0921, C001-REQ-0924): the complete lines of the original present at the
  moment of the fork, when the original is read at start, are copied, with `session_id` rewritten,
  after a new `session_start` record carrying `forked_from`; the original is opened read-only and
  its lock is not taken. The new transcript goes to `projects/<key>/sessions/` of the recorded
  directory, which the fork keeps as its working directory; it is created, with its session lock,
  at the first turn's setup (§1, §5).
- **Listing** (`oxigent::list_sessions`, C001-IF-001 §10; C001-REQ-0931 to C001-REQ-0934,
  C001-REQ-0936, C001-REQ-0940, C001-REQ-0941, C001-REQ-0943, C001-REQ-0944; the CLI app's
  C001-REQ-1258, C001-REQ-1261, C001-REQ-1264 to C001-REQ-1267 rest on it; Q-clilist-01, answered
  by P-01 in Round 48 of the 10-spec questions log). The listing only reads: it creates no file or
  directory, the storage directory included (§1), takes or tests no lock (§5), and changes no file
  (C001-REQ-0940, C001-REQ-0941).
  1. The storage directory is resolved as in §1. When it cannot be resolved (no `storage_dir`
     option and no home directory), the call fails with `Error::Storage` (ERR-STO-001;
     C001-REQ-0943).
  2. The project directory is the one of the canonical primary working directory: the `cwd`
     option, or the process's current directory captured at `build()` (§3, collision rule
     included). A working directory that no longer exists, or is not a directory, fails the call
     with `Error::Config`, option `cwd`, `DirectoryNotFound` (ERR-CFG-004; C001-REQ-0944).
  3. The entries are the files that a continue considers (above): the transcripts among
     `projects/<key>/sessions/*.jsonl` (C001-REQ-0931). A storage directory, project directory or
     `sessions/` directory that does not exist gives no entry (C001-REQ-0934). I/O failures of the search count as no match,
     as for continue. Hence the first entry is the transcript that a continue from the same
     directory picks, unless that transcript is unreadable (item 5), and an empty list without a
     warning means that such a continue finds no session.
  4. Order: latest modification time first; for equal times, the larger file name first (the
     continue order).
  5. Each transcript is read with the reading rules of C001-IF-009: a final line without `\n` and
     records of an unknown kind are skipped. A transcript that cannot be read, or that holds any
     other invalid line, is **unreadable**: it is left out of the list, and the listing emits the
     warning diagnostic `session.transcript_unreadable` (ERR-DIAG-016) that names the file, through
     the options' diagnostic sink (C001-IF-001 §12; C001-REQ-0933, C001-REQ-1266). The other
     transcripts are listed. A resume or continue of an unreadable transcript fails with
     ERR-SES-004.
  6. Values of an entry (C001-REQ-0932): the session ID (the file name without `.jsonl`); the modification time of
     the file; the **turn count**, which is the number of exchanges (below); and the **first
     prompt**, which is the prompt of the first exchange. The first prompt is empty when the
     transcript holds no exchange.

  A session that another query or process holds open is listed like any other session. Its lock
  is neither taken nor tested, and a record that it is still appending, not yet ended by `\n`, is
  skipped as a cut final line.
- **Exchanges** (`oxigent::recent_exchanges` and the turn count of the listing, C001-IF-001 §10;
  the exchange of the C001-CAP-12 conventions; C001-REQ-0935 to C001-REQ-0944; the CLI app's
  C001-REQ-1254 to C001-REQ-1256 and C001-REQ-1258 rest on it; Q-clireplay-01, Round 48).
  `recent_exchanges` finds the transcript of the given ID as a resume does (every project, the
  project of the `cwd` option first; C001-REQ-0935). It takes no lock and creates nothing
  (C001-REQ-0940, C001-REQ-0941). Errors: `Error::Config`, option `cwd`, `DirectoryNotFound`
  (ERR-CFG-004) when the working directory captured at `build()` no longer exists or is not a
  directory (C001-REQ-0944); `Error::Storage` (ERR-STO-001) when the storage directory cannot be
  resolved (C001-REQ-0943); `Error::SessionNotFound` (ERR-SES-001) when the ID has no transcript
  (C001-REQ-0938); `Error::TranscriptUnreadable` (ERR-SES-004) when the transcript is unreadable
  by the rule of item 5 above (C001-REQ-0939). Every record of the file counts, the records before
  the last compaction included (C001-REQ-0936); `session_start`, `system_prompt`, `compaction` and
  `turn_end` records play no part.
  - **Exchange.** Each `message` record of origin `prompt` starts one exchange. The exchange holds
    that record and the `message` records after it, up to the next record of origin `prompt` or
    the end of the file. Records before the first prompt record belong to no exchange. A turn that
    the process did not finish, because it was killed or ended by a termination signal
    (C001-REQ-1234), still counts once its prompt record is written. In a fork, the copied records
    count as the fork's own.
  - **Prompt:** the text of the starting record, its text blocks joined by a line feed and its
    image blocks left out. Records of origin `context`, `tool_results` and `interrupted` are not
    shown.
  - **Tool calls:** each `tool_use` block of the exchange's `response` records, in order, with its
    name and input.
  - **Reply** (the final reply text): the text of the exchange's last `response` record, its text
    blocks concatenated in order with nothing between them, as the result text of a `success`
    result (C001-REQ-0128). An exchange has no reply when it holds no `response` record or the last
    one holds no text block.

  `recent_exchanges` returns the last `limit` exchanges of the transcript, oldest first, or all of
  them when the transcript holds fewer.

## §5 Locks
- **Session lock.** A query that opens a session (new and persisted, continued or resumed, not a
  fork source) creates `<session-id>.lock` and takes an exclusive, non-blocking OS lock on it
  (`std::fs::File::try_lock`, `flock` on Unix, `LockFileEx` on Windows). A new session whose
  persistence is off creates no lock file (C001-REQ-0925). A resumed session, or a continued
  session that found its transcript, takes the lock whether its persistence is on or off: the lock
  file is no transcript file, so C001-REQ-0925 allows it, and C001-REQ-0919 applies to it. The
  lock is held until the session is closed, cancelled or dropped, and the OS releases it when the process dies, so a
  killed process never leaves a stale lock (C001-NFR-008). A held lock means session-in-use:
  `Error::SessionInUse` (ERR-SES-002, C001-REQ-0919). Locks are per open file, so two queries of one
  process also exclude each other.
  - **When.** A resumed session, or a continued session that found a transcript, takes the lock at
    start, before any model request, so session-in-use fails the start (C001-IF-001 §3), and any
    other failure to open or lock the file fails it with `Error::Storage` (§1). A new persisted
    session, a fork's new session included, takes it during the first turn's setup, or during a
    later turn's setup while its transcript does not exist and it does not hold the lock yet,
    after `sessions/` is created and before its transcript is created (§1; Q-transcriptcreate-01).
    The
    lock file lives in `sessions/`, which does not exist before that step, and no other query can
    resume or continue the session before its transcript exists, since no lookup finds a file
    that is no transcript (§4), so a lock taken at start would
    protect nothing; taking it before the transcript is created means that a transcript found on
    disk is locked whenever its session is open. A failure to create or lock the file there ends
    the turn with `turn_setup_failed`, as a transcript failure does (§1).
  - **After a failed setup** (critic CR-69). When that setup fails after the lock is taken, on the
    transcript, the session keeps the lock until it is closed, cancelled or dropped, as for any
    session lock. The setup of a later turn does not open the lock file again and creates only
    what is still missing (§1): opening it a second time would find the lock held by the session
    itself, since locks are per open file, and would fail every later turn. Unlike a failure at
    start, which releases the lock because no session opens (§1, Q-resumestorage-01), the session
    stays open here and keeps the lock that marks it open (C001-INV-10). Once its transcript
    exists, for example when only a fork's copy failed, the held lock makes a resume, or a
    continue that finds that transcript, fail with `Error::SessionInUse` instead of taking the
    session; a file at the transcript's path that is no transcript is found by no lookup (§4).
  - **Readers that take no lock** (C001-REQ-0941; the CLI app's C001-REQ-1265). The listing and the exchange reading of §4 open
    no lock file and call no `try_lock`. A probe would take the lock for a moment, and a resume or continue that
    starts at that moment would fail with `Error::SessionInUse`. They read the transcript only,
    which a session appends to and never rewrites (C001-INV-10), so they need no lock.
- **Update locks.** Read-modify-write of `settings.json`, `permissions.json` and `trust.json`
  takes an exclusive lock on the matching `.lock` file. It tries once (`try_lock`); when the lock
  is held, it waits for the exclusive lock with the operating system's blocking lock call
  (`std::fs::File::lock`: `flock` on Unix, `LockFileEx` on Windows) for up to 5 s.
  - **Guarantee.** The waiting writer sleeps in the operating system's lock queue and is woken
    when the lock is released: no busy retry, no polling interval between attempts. The order in
    which waiting writers then obtain the lock is the operating system's and is not specified.
    On Linux and macOS, `flock` wakes the waiters, which compete for the lock with any process
    that locks it again, so a writer saving back to back can still win; the 5 s deadline bounds
    the wait on every platform (critic CR-48).
  - **Decision.** Defect D-011, P-01 on 2026-12-02: "make waiting writers take turns fairly, or
    use a blocking lock wait" (recorded in `docs/handoffs/chg-001-spec-revision-handoff.md` §2
    D-011). This section takes the second alternative, the blocking lock wait (code `f254486`);
    it does not claim the first.
  - The blocking wait runs off the session task
    ([architecture.md](../60-architecture/architecture.md) §6, "Performance"). When the 5 s pass
    first, the update is not saved, a warning is emitted (C001-REQ-0763), and a lock obtained
    after the deadline is released at once, so it never stays held. Taking the lock for the
    whole read-modify-write prevents lost updates between processes (C001-REQ-0764).

## §6 Atomic replace
Every write of `settings.json`, `permissions.json`, `trust.json` and `project.json`
(C001-REQ-0764): (1) take the update lock; (2) read the current file; (3) apply the change and keep
unrelated keys unchanged (C001-REQ-0760); (4) write the whole content to `<name>.tmp-<16 random
hex>` in the same directory, mode 0600; (5) `sync_all`; (6) `std::fs::rename` over the target;
(7) release the lock. A reader therefore sees the old or the new content, never a mix.

## §7 Spill files
- Persisted session: `projects/<key>/spill/<session-id>/<tool-use-id>.txt` (C001-REQ-0321,
  C001-REQ-0322); images of an unsupported media type keep their extension, derived from the media
  type's subtype, or `.bin` (C001-REQ-0309).
- Persistence off: a per-query directory `oxigent-spill-<16 random hex>` under
  `std::env::temp_dir()`, mode 0700, created on the first spill and deleted with its content when
  the query ends by completion, close or cancellation (C001-REQ-0926, C001-REQ-0927).
- The Read tool may read the spill files of the current session without approval unless a deny
  rule matches (C001-REQ-0324).

## §8 Files the runtime reads in a project, and files it never touches
| Path | Access | Requirement |
|---|---|---|
| `<cwd>/.claude/settings.json` | read when the `project` source is selected; sensitive keys applied only while the folder is trusted | C001-REQ-0804, C001-REQ-0823 |
| `<cwd>/.claude/settings.local.json` | read when the `local` source is selected; sensitive keys applied only while the folder is trusted | C001-REQ-0805, C001-REQ-0823 |
| `CLAUDE.md`, `.claude/CLAUDE.md`, `CLAUDE.local.md` from the filesystem root to `<cwd>`, and below `<cwd>` on demand | read per the enabled sources | C001-REQ-1107, C001-REQ-1110 |
| `<storage dir>/CLAUDE.md` | read when the `user` source is selected | C001-REQ-1107 |
| `.claude/` of any project, `~/.claude/`, `~/.claude.json`, managed-policy files and directories | never created, modified or deleted; `~/.claude*` and managed-policy files never read | C001-REQ-0807, C001-REQ-0819, C001-REQ-1111 |
| `.oxigent/` inside a project | reserved; neither read nor written in CHG-001 | Q-ownfiles-01 |
| added directories | no settings or CLAUDE.md file read from them | C001-REQ-0743 |

## §9 Retention
Transcripts and spill directories of persisted sessions are kept until the user deletes them; no
automatic clean-up exists in CHG-001 (C001-CAP-09 parity notes).
