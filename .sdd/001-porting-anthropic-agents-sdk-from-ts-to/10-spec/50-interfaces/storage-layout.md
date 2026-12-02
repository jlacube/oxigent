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
- It is created on the first write, never on a read. A missing home directory, or a failure to
  create a directory needed to start a persisted session, fails the start with `Error::Storage`
  (ERR-STO-001); a failure to save a permission update or a trust answer only warns
  (C001-REQ-0763).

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
- **Resume** (C001-REQ-0911, C001-REQ-0918, C001-REQ-0920): the ID must parse as a UUID before any
  path is formed. Then `projects/*/sessions/<id>.jsonl` is searched, the project of the `cwd`
  option first. No match: `Error::SessionNotFound`.
- **Continue** (C001-REQ-0908): among `projects/<key>/sessions/*.jsonl` of the primary working
  directory, the file with the latest modification time; ties broken by the larger file name.
- **Working directory and project key of a resumed session** (C001-REQ-0929; Q-resumecwd-01,
  confirmed by P-01 in Round 12, Q-assumptions-01). The session runs in the directory recorded in its transcript
  (C001-IF-001 §10). New records are
  appended to the transcript file where it was found, in the project of the recorded directory,
  whatever the key of the resuming query's `cwd` option. A later continue from the recorded
  directory finds the session; a continue from the resuming query's directory does not.
- **Fork** (C001-REQ-0921, C001-REQ-0924): the complete lines of the original present at the
  moment of the fork are copied, with `session_id` rewritten, after a new `session_start` record
  carrying `forked_from`; the original is opened read-only and its lock is not taken. The new
  transcript goes to `projects/<key>/sessions/` of the recorded directory, which the fork keeps
  as its working directory.

## §5 Locks
- **Session lock.** A query that opens a session (new, continued or resumed, not a fork source)
  creates `<session-id>.lock` and takes an exclusive, non-blocking OS lock on it
  (`std::fs::File::try_lock`, `flock` on Unix, `LockFileEx` on Windows). The lock is held until
  the session is closed, cancelled or dropped, and the OS releases it when the process dies, so a
  killed process never leaves a stale lock (C001-NFR-008). A held lock means session-in-use:
  `Error::SessionInUse` (ERR-SES-002, C001-REQ-0919). Locks are per open file, so two queries of one
  process also exclude each other.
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
