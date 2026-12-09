---
id: "C001-CAP-04"
artifact: spec/acceptance
change: "CHG-001"
phase: 10-spec
status: draft
capability: "File and search tools"
---
# C001-CAP-04 — Acceptance criteria and scenarios

Requirements: [requirements.md](requirements.md). Test conventions, valid unless a scenario states
otherwise:

- The query runs with the mocked model client, which requests the tool call named in the When step
  and records the tool result the runtime sends back.
- `W` is a fresh temporary directory and the working directory of the query.
- An allow rule for the tool in the query options lets the permission engine allow the call
  (Write calls through an `Edit(...)` rule, C001-REQ-0721).
- The active model is a model ID that the model capability table marks as requiring a prior read;
  the Given steps state which files the session has read.
- Token counts are token estimates of the result text: `ceil(UTF-8 byte length / 4)`
  (C001-REQ-0404, C001-IF-012 §3). "A result text of B bytes" means B UTF-8 bytes of the text
  the Read tool would return, line-number prefixes included.
- "Remaining space" is the context-window space remaining in the session (C001-IF-012 §3); the
  test sets it through the compaction threshold and the latest context size reported by the
  mocked model client.
- Tag `@oracle`: needs the opt-in Claude Code oracle (C001-DEC-003) and is not part of the default
  CI run; the scenario runs the same call through Claude Code 2.1.332 and the parity notes
  (DOD-G-07) record any difference.
- TS IDs: `C001-TS-0401`–`C001-TS-0498` (first issue); scenarios added later use the block
  `C001-TS-04501`–`C001-TS-04999`.

## C001-REQ-0401

#### C001-AC-0401.1 — Relative paths resolve against the working directory before the permission check
```gherkin
Scenario: C001-TS-0401 — Read a file given by a relative path
  Given the file "W/src/a.txt" contains "alpha\n"
  When the model calls Read with file_path "src/a.txt"
  Then the tool result contains the line "1\talpha"
```

```gherkin
Scenario Outline: C001-TS-0402 — Other file and search tools resolve a relative path
  Given the file "W/src/a.txt" contains "alpha\n" and the session has read it
  When the model calls <tool> with <input>
  Then <outcome>

  Examples:
    | tool  | input                                                   | outcome                                                  |
    | Write | file_path "out/b.txt", content "beta\n"                 | the file "W/out/b.txt" contains "beta\n"                 |
    | Edit  | file_path "src/a.txt", old_string "alpha", new_string "gamma" | the file "W/src/a.txt" contains "gamma\n"          |
    | Glob  | pattern "*.txt", path "src"                             | the tool result lists the path "W/src/a.txt"             |
    | Grep  | pattern "alpha", path "src"                             | the tool result lists the path "W/src/a.txt"             |
```

```gherkin
Scenario: C001-TS-0403 — A deny rule on the absolute path applies to a relative call
  Given the file "W/secret/key.txt" contains "k-123\n"
  And the query options hold the deny rule "Read(<W>/secret/**)" with <W> the absolute path of W
  When the model calls Read with file_path "secret/key.txt"
  Then the tool result is an error result that reports a permission denial
  And the tool result does not contain "k-123"
```

```gherkin
Scenario: C001-TS-0404 — A relative path that climbs out of the working directory is checked as an outside path
  Given the file "../sibling/key.txt" next to W contains "k-456\n"
  And the permission mode is default, no rule names that file and no permission callback is registered
  When the model calls Read with file_path "../sibling/key.txt"
  Then the tool result is an error result that reports a permission denial
  And the tool result does not contain "k-456"
```

## C001-REQ-0402

#### C001-AC-0402.1 — Read returns each line with its line number and a tab
```gherkin
Scenario: C001-TS-0405 — Read a two-line text file
  Given the file "W/main.rs" contains "fn main() {\n}\n"
  When the model calls Read with file_path "W/main.rs"
  Then the tool result holds exactly the lines "1\tfn main() {" and "2\t}"
```

```gherkin
Scenario: C001-TS-0406 — Read a single line without a trailing newline
  Given the file "W/one.txt" contains "x" with no newline
  When the model calls Read with file_path "W/one.txt"
  Then the tool result holds exactly the line "1\tx"
```

```gherkin
Scenario: C001-TS-0407 — A denied Read returns no file content
  Given the file "W/notes.txt" contains "private-77\n"
  And the query options hold the deny rule "Read(<W>/notes.txt)" and no allow rule
  When the model calls Read with file_path "W/notes.txt"
  Then the tool result is an error result that reports a permission denial
  And the tool result does not contain "private-77"
```

## C001-REQ-0403

#### C001-AC-0403.1 — offset and limit select a range of lines
```gherkin
Scenario Outline: C001-TS-0408 — Page through a ten-line file
  Given the file "W/ten.txt" holds the 10 lines "L1" to "L10"
  When the model calls Read with file_path "W/ten.txt"<range>
  Then the tool result holds exactly the lines <lines>

  Examples:
    | range                  | lines                          |
    | , offset 3, limit 2    | "3\tL3", "4\tL4"               |
    | , limit 3              | "1\tL1", "2\tL2", "3\tL3"      |
    | , offset 8             | "8\tL8", "9\tL9", "10\tL10"    |
```

```gherkin
Scenario: C001-TS-0409 — A range that starts on the last line and asks for more lines than remain
  Given the file "W/ten.txt" holds the 10 lines "L1" to "L10"
  When the model calls Read with file_path "W/ten.txt", offset 10, limit 5
  Then the tool result holds exactly the line "10\tL10"
```

## C001-REQ-0404

#### C001-AC-0404.1 — A range whose result text has a token estimate above 25 000 is refused with that estimate and advice
```gherkin
Scenario: C001-TS-0410 — Refuse a range with a token estimate of 60 000
  Given the file "W/big.log" whose lines 1 to 4 000 give a result text of 240 000 bytes
  When the model calls Read with file_path "W/big.log", offset 1, limit 4000
  Then the tool result is an error result of kind too_large that states the token estimate 60000
  And the error result advises a smaller offset and limit range
  And the tool result contains no line of the file
```

```gherkin
Scenario Outline: C001-TS-0411 — The 25 000-token limit of a range
  Given the file "W/edge.log" whose lines 1 to 500 give a result text of <bytes> bytes
  When the model calls Read with file_path "W/edge.log", offset 1, limit 500
  Then <outcome>

  Examples:
    | bytes  | outcome                                                                 |
    | 100000 | the tool result holds the 500 numbered lines                            |
    | 100001 | the tool result is an error result that states the token estimate 25001 |
```
```gherkin
Scenario: C001-TS-04501 — The estimate counts UTF-8 bytes, not characters
  Given the file "W/cjk.txt" whose lines 1 to 400 hold 40 000 characters of "漢" (3 UTF-8 bytes each, 120 000 bytes) plus their line-number prefixes
  When the model calls Read with file_path "W/cjk.txt", offset 1, limit 400
  Then the tool result is an error result that states a token estimate of at least 30000
  And no network request was made to count tokens
```

## C001-REQ-0405

#### C001-AC-0405.1 — A whole-file read above 256 KB is refused with the file size and advice
```gherkin
Scenario: C001-TS-0412 — Refuse a whole-file read of 1 MB
  Given the file "W/dump.txt" of 1 048 576 bytes of text
  When the model calls Read with file_path "W/dump.txt" and neither offset nor limit
  Then the tool result is an error result that states the size 1048576 bytes
  And the error result advises reading the file in ranges with offset and limit
```

```gherkin
Scenario Outline: C001-TS-0413 — The 256 KB limit of a whole-file read
  Given the file "W/edge.txt" of <size> bytes of text
  When the model calls Read with file_path "W/edge.txt" and neither offset nor limit
  Then <outcome>

  Examples:
    | size   | outcome                                                                  |
    | 262144 | the tool result is not a size error and holds line "1" of the file       |
    | 262145 | the tool result is an error result that states the size 262145 bytes      |
```

```gherkin
Scenario: C001-TS-0414 — A ranged read of a file above 256 KB is not refused by size
  Given the file "W/dump.txt" of 1 048 576 bytes holding 20 000 lines
  When the model calls Read with file_path "W/dump.txt", offset 100, limit 10
  Then the tool result holds exactly the lines numbered 100 to 109
```

## C001-REQ-0406

#### C001-AC-0406.1 — A whole-file read whose result text has a token estimate above 25 000 returns a partial view with line counts
```gherkin
Scenario: C001-TS-0415 — Partial view of a 5 000-line file with a token estimate of 60 000
  Given the file "W/long.txt" of 210 000 bytes holding 5 000 lines whose whole-file result text has 240 000 bytes
  When the model calls Read with file_path "W/long.txt" and neither offset nor limit
  Then the tool result holds the lines numbered 1 to N in order, with N lower than 5000
  And the returned lines form a result text with a token estimate of at most 25 000
  And the tool result ends with a partial-view notice that states N lines returned of 5000
```

```gherkin
Scenario: C001-TS-0416 — A result text with a token estimate of exactly 25 000 is returned whole
  Given the file "W/fit.txt" holding 1 200 lines whose whole-file result text has 100 000 bytes
  When the model calls Read with file_path "W/fit.txt" and neither offset nor limit
  Then the tool result holds the lines numbered 1 to 1200
  And the tool result contains no partial-view notice
```

## C001-REQ-0407

#### C001-AC-0407.1 — allow_large compares the token estimate of the result text with the remaining space instead of the 256 KB and 25 000-token limits
```gherkin
Scenario: C001-TS-0417 — Read a 400 KB file whole with allow_large
  Given the remaining space is 150 000 tokens
  And the file "W/large.txt" of 409 600 bytes holding 8 000 lines whose whole-file result text has a token estimate of 110 000
  When the model calls Read with file_path "W/large.txt" and allow_large true
  Then the tool result holds the lines numbered 1 to 8000
  And the tool result contains neither a size error nor a partial-view notice
```
```gherkin
Scenario Outline: C001-TS-04502 — allow_large with a result text of <estimate> estimated tokens against <space> tokens of remaining space
  Given the remaining space is <space> tokens
  And the file "W/range.txt" whose lines 1 to 2000 give a result text with a token estimate of <estimate>
  When the model calls Read with file_path "W/range.txt", offset 1, limit 2000 and allow_large true
  Then <outcome>

  Examples:
    | space | estimate | outcome                                                                 |
    | 40000 | 40000    | the tool result holds the lines numbered 1 to 2000                      |
    | 40000 | 30000    | the tool result holds the lines numbered 1 to 2000, above the 25 000-token limit of C001-REQ-0404 |
```

## C001-REQ-0453

#### C001-AC-0453.1 — An allow_large read whose token estimate exceeds the remaining space is refused with both numbers and advice, without a partial view
```gherkin
Scenario: C001-TS-04503 — allow_large whole-file read above the remaining space
  Given the remaining space is 20 000 tokens
  And the file "W/mid.txt" of 120 000 bytes holding 3 000 lines whose whole-file result text has a token estimate of 32 000
  When the model calls Read with file_path "W/mid.txt" and allow_large true
  Then the tool result is an error result of kind too_large that states the token estimate 32000 and the remaining space 20000
  And the error result advises a smaller offset and limit range
  And the tool result contains no line of the file and no partial-view notice
```
```gherkin
Scenario Outline: C001-TS-04504 — allow_large range of <estimate> estimated tokens against 40 000 tokens of remaining space
  Given the remaining space is 40000 tokens
  And the file "W/range.txt" whose lines 1 to 2000 give a result text with a token estimate of <estimate>
  When the model calls Read with file_path "W/range.txt", offset 1, limit 2000 and allow_large true
  Then <outcome>

  Examples:
    | estimate | outcome                                                                                      |
    | 40000    | the tool result holds the lines numbered 1 to 2000                                           |
    | 40001    | the tool result is an error result that states the token estimate 40001 and the remaining space 40000 |
```
```gherkin
Scenario: C001-TS-04505 — allow_large on a 1 MB file with little remaining space
  Given the remaining space is 5 000 tokens
  And the file "W/dump.txt" of 1 048 576 bytes of text
  When the model calls Read with file_path "W/dump.txt" and allow_large true
  Then the tool result is an error result that states a token estimate above 262144 and the remaining space 5000
  And the tool result contains no line of the file
```
```gherkin
@oracle
Scenario: C001-TS-04506 — Compare the over-limit allow_large outcome with Claude Code
  Given the file "W/dump.txt" of 1 048 576 bytes of text, whose token estimate is above 262144
  And the runtime and Claude Code 2.1.332 each run a fresh session with the compaction threshold "autoCompactWindow" set to 100000, so the remaining space is below 100 000 tokens
  When the runtime and Claude Code each run Read on "W/dump.txt" with allow_large true
  Then the outcome kinds (error result or partial view) are compared
  And any difference is recorded as a parity note
```

## C001-REQ-0408

#### C001-AC-0408.1 — An empty file is reported as empty
```gherkin
Scenario: C001-TS-0419 — Read a file of 0 bytes
  Given the file "W/empty.txt" of 0 bytes
  When the model calls Read with file_path "W/empty.txt"
  Then the tool result is a notice that the file is empty
```

```gherkin
Scenario: C001-TS-0420 — A file of one newline is not reported as empty
  Given the file "W/nl.txt" contains "\n" (1 byte)
  When the model calls Read with file_path "W/nl.txt"
  Then the tool result holds exactly the line "1\t"
  And the tool result contains no empty-file notice
```

## C001-REQ-0409

#### C001-AC-0409.1 — An offset past the end returns the line count
```gherkin
Scenario: C001-TS-0421 — Offset 11 on a ten-line file
  Given the file "W/ten.txt" holds the 10 lines "L1" to "L10"
  When the model calls Read with file_path "W/ten.txt", offset 11
  Then the tool result is a notice that states the file has 10 lines
  And the tool result contains no line of the file
```

## C001-REQ-0410

#### C001-AC-0410.1 — A directory is refused with the Glob and Bash alternatives
```gherkin
Scenario: C001-TS-0422 — Read a directory
  Given the directory "W/src" exists
  When the model calls Read with file_path "W/src"
  Then the tool result is an error result that states "W/src" is a directory
  And the error result names the Glob tool and the Bash tool
```

## C001-REQ-0411

#### C001-AC-0411.1 — Binary files are refused with their type and a suggestion
```gherkin
Scenario Outline: C001-TS-0423 — Refuse a file with an extension on the binary-extension list
  Given the file "W/<file>" exists
  When the model calls Read with file_path "W/<file>"
  Then the tool result is an error result that names the file type "<type>"
  And the error result suggests another way to inspect the file
  And the tool result contains no file content

  Examples:
    | file         | type    |
    | report.xlsx  | xlsx    |
    | data.parquet | parquet |
    | bundle.zip   | zip     |
    | logo.png     | png     |
    | manual.pdf   | pdf     |
```

```gherkin
Scenario: C001-TS-0424 — Refuse a file named as text whose content holds a NUL byte
  Given the file "W/notes.txt" holds the bytes "ab" 0x00 "cd" and no byte-order mark
  When the model calls Read with file_path "W/notes.txt"
  Then the tool result is an error result that names the file type as binary
  And the tool result contains neither "ab" nor "cd"
```

```gherkin
Scenario: C001-TS-0425 — A UTF-16 file with a byte-order mark is read as text despite its NUL bytes
  Given the file "W/u16.txt" holds the bytes FF FE followed by "hi\n" in UTF-16 LE
  When the model calls Read with file_path "W/u16.txt"
  Then the tool result holds exactly the line "1\thi"
```

```gherkin
Scenario: C001-TS-0426 — A notebook file is read as plain JSON text
  Given the file "W/nb.ipynb" contains "{\"cells\": []}\n"
  When the model calls Read with file_path "W/nb.ipynb"
  Then the tool result holds exactly the line "1\t{\"cells\": []}"
```

## C001-REQ-0412

#### C001-AC-0412.1 — Content is decoded as UTF-16 with a BOM, as UTF-8 otherwise, with U+FFFD for invalid bytes
```gherkin
Scenario Outline: C001-TS-0427 — Decode the supported encodings
  Given the file "W/enc.txt" holds "héllo\n" encoded as <encoding>
  When the model calls Read with file_path "W/enc.txt"
  Then the tool result holds exactly the line "1\théllo"

  Examples:
    | encoding                       |
    | UTF-8 without byte-order mark  |
    | UTF-16 LE with byte-order mark |
    | UTF-16 BE with byte-order mark |
```

```gherkin
Scenario: C001-TS-0428 — An invalid UTF-8 byte is shown as U+FFFD
  Given the file "W/latin.txt" holds the bytes "caf" 0xE9 "\n"
  When the model calls Read with file_path "W/latin.txt"
  Then the tool result holds exactly the line "1\tcaf�"
```

## C001-REQ-0413

#### C001-AC-0413.1 — A missing file gives an error result and the query goes on
```gherkin
Scenario: C001-TS-0429 — Read a file that does not exist
  Given no file "W/nope.txt" exists
  And the mocked model client ends the turn with a text reply after the tool result
  When the model calls Read with file_path "W/nope.txt"
  Then the tool result is an error result that states the file does not exist
  And the query ends with a result message of subtype success
```

## C001-REQ-0414

#### C001-AC-0414.1 — Write makes the file content exactly the call's content
```gherkin
Scenario: C001-TS-0430 — Create a new file
  Given no file "W/new.txt" exists
  When the model calls Write with file_path "W/new.txt", content "hello\n"
  Then the file "W/new.txt" holds exactly the 6 bytes "hello\n"
```

```gherkin
Scenario: C001-TS-0431 — Replace an existing file without appending or merging
  Given the file "W/old.txt" contains "old line\nmore\n" and the session has read it
  When the model calls Write with file_path "W/old.txt", content "new\n"
  Then the file "W/old.txt" holds exactly the 4 bytes "new\n"
```

```gherkin
Scenario: C001-TS-0432 — Write empty content
  Given the file "W/old.txt" contains "old\n" and the session has read it
  When the model calls Write with file_path "W/old.txt", content ""
  Then the file "W/old.txt" has 0 bytes
```

```gherkin
Scenario: C001-TS-0433 — The same Write twice leaves the same file
  Given no file "W/twice.txt" exists
  When the model calls Write with file_path "W/twice.txt", content "same\n" in two consecutive turns
  Then both tool results report success
  And the file "W/twice.txt" holds exactly the 5 bytes "same\n"
```

```gherkin
Scenario: C001-TS-0434 — An Edit deny rule blocks a Write
  Given the file "W/locked.txt" contains "keep\n" and the session has read it
  And the query options hold the deny rule "Edit(<W>/locked.txt)"
  When the model calls Write with file_path "W/locked.txt", content "changed\n"
  Then the tool result is an error result that reports a permission denial
  And the file "W/locked.txt" still contains "keep\n"
```

## C001-REQ-0415

#### C001-AC-0415.1 — Missing parent directories are created
```gherkin
Scenario: C001-TS-0435 — Write into a directory chain that does not exist
  Given no directory "W/a" exists
  When the model calls Write with file_path "W/a/b/c/new.txt", content "x\n"
  Then the directories "W/a", "W/a/b" and "W/a/b/c" exist
  And the file "W/a/b/c/new.txt" contains "x\n"
```

```gherkin
Scenario: C001-TS-0436 — A parent path that is a file gives an error result
  Given the file "W/a" contains "plain\n"
  When the model calls Write with file_path "W/a/b.txt", content "x\n"
  Then the tool result is an error result
  And the file "W/a" still contains "plain\n"
```

## C001-REQ-0416

#### C001-AC-0416.1 — Write encodes UTF-8 without a byte-order mark
```gherkin
Scenario: C001-TS-0437 — Write non-ASCII text
  Given no file "W/u.txt" exists
  When the model calls Write with file_path "W/u.txt", content "naïve ✓\n"
  Then the file "W/u.txt" holds exactly the UTF-8 encoding of "naïve ✓\n"
  And the file does not start with the bytes EF BB BF
```

```gherkin
Scenario: C001-TS-0438 — Replacing a UTF-16 file writes UTF-8
  Given the file "W/u16.txt" holds FF FE followed by "old\n" in UTF-16 LE and the session has read it
  When the model calls Write with file_path "W/u16.txt", content "new\n"
  Then the file "W/u16.txt" holds exactly the 4 bytes "new\n"
```

## C001-REQ-0417

#### C001-AC-0417.1 — U+FFFD is not written over a non-UTF-8 file
```gherkin
Scenario: C001-TS-0439 — Refuse to write U+FFFD into a Latin-1 file
  Given the file "W/latin.txt" holds the bytes "caf" 0xE9 "\n" and the session has read it
  When the model calls Write with file_path "W/latin.txt", content "caf�!\n"
  Then the tool result is an error result
  And the file "W/latin.txt" still holds the bytes "caf" 0xE9 "\n"
```

```gherkin
Scenario: C001-TS-0440 — Content without U+FFFD replaces a non-UTF-8 file
  Given the file "W/latin.txt" holds the bytes "caf" 0xE9 "\n" and the session has read it
  When the model calls Write with file_path "W/latin.txt", content "café!\n"
  Then the file "W/latin.txt" holds exactly the UTF-8 encoding of "café!\n"
```

```gherkin
Scenario: C001-TS-0441 — U+FFFD may replace a valid UTF-8 file
  Given the file "W/ok.txt" contains "plain\n" in UTF-8 and the session has read it
  When the model calls Write with file_path "W/ok.txt", content "marker �\n"
  Then the file "W/ok.txt" holds exactly the UTF-8 encoding of "marker �\n"
```

## C001-REQ-0418

#### C001-AC-0418.1 — Models that need it must read an existing file before overwriting it
```gherkin
Scenario Outline: C001-TS-0442 — Refuse to overwrite an unread file
  Given the active model is <model>
  And the file "W/a.txt" contains "keep\n" and the session has not read it
  When the model calls Write with file_path "W/a.txt", content "new\n"
  Then the tool result is an error result that asks for a Read of "W/a.txt" first
  And the file "W/a.txt" still contains "keep\n"

  Examples:
    | model                                                                       |
    | a model ID marked as requiring a prior read in the model capability table   |
    | the model ID "claude-test-unknown-1", absent from the model capability table |
```

```gherkin
Scenario: C001-TS-0443 — Overwrite after a full Read
  Given the file "W/a.txt" contains "keep\n"
  And the session has read "W/a.txt" with a result that is not a partial view
  When the model calls Write with file_path "W/a.txt", content "new\n"
  Then the file "W/a.txt" contains "new\n"
```

```gherkin
Scenario: C001-TS-0444 — A partial view does not count as a read
  Given the file "W/long.txt" holds 5 000 lines that measure 60 000 tokens
  And the session's only Read of "W/long.txt" returned a partial view
  When the model calls Write with file_path "W/long.txt", content "short\n"
  Then the tool result is an error result that asks for a Read of "W/long.txt" first
  And the file "W/long.txt" still holds its 5 000 lines
```

```gherkin
Scenario: C001-TS-0445 — A new file needs no prior read
  Given no file "W/fresh.txt" exists and the session has read no file
  When the model calls Write with file_path "W/fresh.txt", content "x\n"
  Then the file "W/fresh.txt" contains "x\n"
```

## C001-REQ-0419

#### C001-AC-0419.1 — Models that relax the rule still need a read after a partial view or when a Read would need approval
```gherkin
Scenario: C001-TS-0446 — A relaxing model overwrites an unread file that it could read without approval
  Given the active model is a model ID marked as relaxing the prior-read rule in the model capability table
  And the file "W/a.txt" contains "keep\n" and the session has not read it
  And a Read of "W/a.txt" would be allowed without approval (read-only access inside the working directory, C001-REQ-0740)
  When the model calls Write with file_path "W/a.txt", content "new\n"
  Then the file "W/a.txt" contains "new\n"
```

```gherkin
Scenario: C001-TS-0447 — A relaxing model must read a file it saw only as a partial view
  Given the active model is a model ID marked as relaxing the prior-read rule in the model capability table
  And the session's only Read of "W/long.txt" returned a partial view
  When the model calls Write with file_path "W/long.txt", content "short\n"
  Then the tool result is an error result that asks for a Read of "W/long.txt" first
  And the file "W/long.txt" is unchanged
```

```gherkin
Scenario: C001-TS-0448 — A relaxing model must read a file whose Read would need approval
  Given the active model is a model ID marked as relaxing the prior-read rule in the model capability table
  And the file "W/guarded.txt" contains "keep\n" and the session has not read it
  And the query options hold the ask rule "Read(<W>/guarded.txt)" and the allow rule "Edit(<W>/guarded.txt)"
  When the model calls Write with file_path "W/guarded.txt", content "new\n"
  Then the tool result is an error result that asks for a Read of "W/guarded.txt" first
  And the file "W/guarded.txt" still contains "keep\n"
```

## C001-REQ-0420

#### C001-AC-0420.1 — A unique exact match is replaced, whitespace included, without regex or fuzzy matching
```gherkin
Scenario: C001-TS-0449 — Replace a unique string
  Given the file "W/main.rs" contains "let x = 1;\nlet y = 2;\n" and the session has read it
  When the model calls Edit with file_path "W/main.rs", old_string "x = 1", new_string "x = 10"
  Then the file "W/main.rs" contains exactly "let x = 10;\nlet y = 2;\n"
```

```gherkin
Scenario: C001-TS-0450 — Edit a file changed on disk after the read
  Given the file "W/main.rs" contains "let x = 1;\n" and the session has read it
  And another process then appends "let z = 3;\n" to "W/main.rs"
  When the model calls Edit with file_path "W/main.rs", old_string "x = 1", new_string "x = 10"
  Then the file "W/main.rs" contains exactly "let x = 10;\nlet z = 3;\n"
```

```gherkin
Scenario: C001-TS-0451 — Regular-expression characters are matched literally
  Given the file "W/re.txt" contains "axb\na.b\n" and the session has read it
  When the model calls Edit with file_path "W/re.txt", old_string "a.b", new_string "A.B"
  Then the file "W/re.txt" contains exactly "axb\nA.B\n"
```

```gherkin
Scenario: C001-TS-0452 — A Read deny rule blocks an Edit
  Given the file "W/secret.env" contains "TOKEN=1\n"
  And the query options hold the deny rule "Read(<W>/secret.env)" and the allow rule "Edit(<W>/secret.env)"
  When the model calls Edit with file_path "W/secret.env", old_string "TOKEN=1", new_string "TOKEN=2"
  Then the tool result is an error result that reports a permission denial
  And the file "W/secret.env" still contains "TOKEN=1\n"
```

## C001-REQ-0421

#### C001-AC-0421.1 — replace_all replaces every occurrence and states the count
```gherkin
Scenario: C001-TS-0453 — Replace three occurrences
  Given the file "W/f.txt" contains "foo bar foo\nfoo\n" and the session has read it
  When the model calls Edit with file_path "W/f.txt", old_string "foo", new_string "baz", replace_all true
  Then the file "W/f.txt" contains exactly "baz bar baz\nbaz\n"
  And the tool result states 3 replacements
```

```gherkin
Scenario: C001-TS-0454 — replace_all with a single occurrence
  Given the file "W/f.txt" contains "foo\n" and the session has read it
  When the model calls Edit with file_path "W/f.txt", old_string "foo", new_string "baz", replace_all true
  Then the file "W/f.txt" contains exactly "baz\n"
  And the tool result states 1 replacement
```

## C001-REQ-0422

#### C001-AC-0422.1 — A string that does not occur is refused and the file stays unchanged
```gherkin
Scenario Outline: C001-TS-0455 — Refuse an old_string that is not in the file
  Given the file "W/main.rs" contains "let x = 1;\n" and the session has read it
  When the model calls Edit with file_path "W/main.rs", old_string "<old>", new_string "y", replace_all <all>
  Then the tool result is an error result that states the string was not found
  And the file "W/main.rs" still contains "let x = 1;\n"

  Examples:
    | old       | all   |
    | x  = 1    | false |
    | Let x     | false |
    | x = 2     | true  |
```

## C001-REQ-0423

#### C001-AC-0423.1 — An ambiguous match is refused with the occurrence count
```gherkin
Scenario Outline: C001-TS-0456 — Refuse a string that occurs twice
  Given the file "W/f.txt" contains "foo\nfoo\n" and the session has read it
  When the model calls Edit with file_path "W/f.txt", old_string "foo", new_string "bar"<flag>
  Then the tool result is an error result that states 2 occurrences
  And the file "W/f.txt" still contains "foo\nfoo\n"

  Examples:
    | flag                |
    |                     |
    | , replace_all false |
```

## C001-REQ-0424

#### C001-AC-0424.1 — An edit with equal strings is refused
```gherkin
Scenario: C001-TS-0457 — old_string equals new_string
  Given the file "W/f.txt" contains "foo\n" and the session has read it
  When the model calls Edit with file_path "W/f.txt", old_string "foo", new_string "foo"
  Then the tool result is an error result that states there is no change to make
  And the file "W/f.txt" still contains "foo\n" and its modification time is unchanged
```

## C001-REQ-0425

#### C001-AC-0425.1 — An empty old_string is refused with a pointer to the Write tool
```gherkin
Scenario: C001-TS-0458 — Edit with an empty old_string
  Given the file "W/f.txt" contains "foo\n" and the session has read it
  When the model calls Edit with file_path "W/f.txt", old_string "", new_string "bar"
  Then the tool result is an error result that names the Write tool
  And the file "W/f.txt" still contains "foo\n"
```

```gherkin
@oracle
Scenario: C001-TS-0459 — Compare the empty old_string handling with Claude Code
  Given the file "W/f.txt" contains "foo\n" and both the runtime and Claude Code 2.1.332 have read it
  When each receives the Edit call with old_string "" and new_string "bar"
  Then the parity notes record both results and the file content each one left
```

## C001-REQ-0426

#### C001-AC-0426.1 — Editing a missing file gives an error result
```gherkin
Scenario: C001-TS-0460 — Edit a file that does not exist
  Given no file "W/missing.rs" exists
  When the model calls Edit with file_path "W/missing.rs", old_string "a", new_string "b"
  Then the tool result is an error result that states the file does not exist
  And no file "W/missing.rs" exists
```

## C001-REQ-0427

#### C001-AC-0427.1 — Files that are neither UTF-8 nor UTF-16 LE with a BOM are refused
```gherkin
Scenario Outline: C001-TS-0461 — Refuse to edit a file in another encoding
  Given the file "W/enc.txt" holds <bytes> and the session has read it
  When the model calls Edit with file_path "W/enc.txt", old_string "caf", new_string "tea"
  Then the tool result is an error result that states the encoding problem
  And the file "W/enc.txt" still holds <bytes>

  Examples:
    | bytes                                         |
    | "caf" 0xE9 "\n" (Latin-1)                     |
    | FE FF followed by "caf\n" in UTF-16 BE        |
```

## C001-REQ-0428

#### C001-AC-0428.1 — An edited UTF-16 LE file keeps its encoding and byte-order mark
```gherkin
Scenario: C001-TS-0462 — Edit a UTF-16 LE file
  Given the file "W/cfg.ini" holds FF FE followed by "name = old\r\n" in UTF-16 LE and the session has read it
  When the model calls Edit with file_path "W/cfg.ini", old_string "old", new_string "new"
  Then the file "W/cfg.ini" holds exactly FF FE followed by "name = new\r\n" in UTF-16 LE
```

## C001-REQ-0429

#### C001-AC-0429.1 — Models that need it must read a file before editing it
```gherkin
Scenario Outline: C001-TS-0463 — Refuse to edit an unread file
  Given the active model is <model>
  And the file "W/main.rs" contains "let x = 1;\n" and the session has not read it
  When the model calls Edit with file_path "W/main.rs", old_string "x = 1", new_string "x = 2"
  Then the tool result is an error result that asks for a Read of "W/main.rs" first
  And the file "W/main.rs" still contains "let x = 1;\n"

  Examples:
    | model                                                                       |
    | a model ID marked as requiring a prior read in the model capability table   |
    | the model ID "claude-test-unknown-1", absent from the model capability table |
```

```gherkin
Scenario: C001-TS-0464 — A partial view does not count as a read before an edit
  Given the file "W/long.txt" holds 5 000 lines that measure 60 000 tokens, line 1 being "head"
  And the session's only Read of "W/long.txt" returned a partial view
  When the model calls Edit with file_path "W/long.txt", old_string "head", new_string "top"
  Then the tool result is an error result that asks for a Read of "W/long.txt" first
  And the file "W/long.txt" is unchanged
```

## C001-REQ-0430

#### C001-AC-0430.1 — Models that relax the rule still need a read after a partial view or when a Read would need approval
```gherkin
Scenario: C001-TS-0465 — A relaxing model edits an unread file that it could read without approval
  Given the active model is a model ID marked as relaxing the prior-read rule in the model capability table
  And the file "W/main.rs" contains "let x = 1;\n" and the session has not read it
  When the model calls Edit with file_path "W/main.rs", old_string "x = 1", new_string "x = 2"
  Then the file "W/main.rs" contains exactly "let x = 2;\n"
```

```gherkin
Scenario: C001-TS-0466 — A relaxing model must read a file it saw only as a partial view before editing
  Given the active model is a model ID marked as relaxing the prior-read rule in the model capability table
  And the session's only Read of "W/long.txt" returned a partial view, line 1 being "head"
  When the model calls Edit with file_path "W/long.txt", old_string "head", new_string "top"
  Then the tool result is an error result that asks for a Read of "W/long.txt" first
  And the file "W/long.txt" is unchanged
```

```gherkin
Scenario: C001-TS-0467 — A relaxing model must read a file whose Read would need approval before editing
  Given the active model is a model ID marked as relaxing the prior-read rule in the model capability table
  And the file "W/guarded.txt" contains "keep\n" and the session has not read it
  And the query options hold the ask rule "Read(<W>/guarded.txt)" and the allow rule "Edit(<W>/guarded.txt)"
  When the model calls Edit with file_path "W/guarded.txt", old_string "keep", new_string "gone"
  Then the tool result is an error result that asks for a Read of "W/guarded.txt" first
  And the file "W/guarded.txt" still contains "keep\n"
```

## C001-REQ-0431

#### C001-AC-0431.1 — A successful single-file shell read counts as a read for Edit
```gherkin
Scenario Outline: C001-TS-0468 — Edit after a counted shell read
  Given the file "W/main.rs" contains "fn main() {}\n" and the session has made no Read call
  And the session ran the allowed Bash command "<command>" in W, which exited with code 0
  When the model calls Edit with file_path "W/main.rs", old_string "main", new_string "start"
  Then the file "W/main.rs" contains exactly "fn start() {}\n"

  Examples:
    | command               |
    | cat main.rs           |
    | head -n 5 main.rs     |
    | tail main.rs          |
    | sed -n '1,3p' main.rs |
    | grep fn main.rs       |
    | rg fn main.rs         |
```

```gherkin
Scenario Outline: C001-TS-0469 — Shell commands that do not count as a read
  Given the file "W/main.rs" contains "fn main() {}\n" and the session has made no Read call
  And the session ran the Bash command "<command>" in W, with the outcome <outcome>
  When the model calls Edit with file_path "W/main.rs", old_string "main", new_string "start"
  Then the tool result is an error result that asks for a Read of "W/main.rs" first
  And the file "W/main.rs" still contains "fn main() {}\n"

  Examples:
    | command                     | outcome                          |
    | cat main.rs \| head -n 1    | exit code 0                      |
    | cat main.rs > copy.rs       | exit code 0                      |
    | cat main.rs other.rs        | exit code 0                      |
    | cat main.rs && touch x.txt  | exit code 0                      |
    | grep zzz main.rs            | exit code 1                      |
    | cat main.rs                 | denied by the permission engine  |
```

## C001-REQ-0432

#### C001-AC-0432.1 — Glob returns the files that match the pattern
```gherkin
Scenario Outline: C001-TS-0470 — Match glob syntax under the working directory
  Given W holds the files "src/main.rs", "src/lib.rs", "src/util/mod.rs", "docs/a.md", "docs/b.txt" and "README.md"
  When the model calls Glob with pattern "<pattern>" and no path
  Then the tool result lists exactly the paths <paths> under W

  Examples:
    | pattern          | paths                                              |
    | **/*.rs          | src/main.rs, src/lib.rs, src/util/mod.rs           |
    | src/*.rs         | src/main.rs, src/lib.rs                            |
    | docs/?.md        | docs/a.md                                          |
    | docs/[ab].txt    | docs/b.txt                                         |
    | **/*.{md,txt}    | docs/a.md, docs/b.txt, README.md                   |
```

```gherkin
Scenario: C001-TS-0471 — Search under a given path
  Given W holds the files "src/main.rs", "src/lib.rs" and "tests/it.rs"
  When the model calls Glob with pattern "*.rs" and path "W/src"
  Then the tool result lists exactly the paths "W/src/main.rs" and "W/src/lib.rs"
```

```gherkin
Scenario: C001-TS-0472 — No file matches
  Given W holds the file "src/main.rs" only
  When the model calls Glob with pattern "**/*.py"
  Then the tool result lists no path and is not an error result
```

## C001-REQ-0433

#### C001-AC-0433.1 — Results are ordered by modification time, most recent first
```gherkin
Scenario: C001-TS-0473 — Order three files by modification time
  Given W holds "a.rs" modified at 10:00, "b.rs" modified at 12:00 and "c.rs" modified at 11:00 on the same day
  When the model calls Glob with pattern "*.rs"
  Then the tool result lists "b.rs", "c.rs", "a.rs" in that order
```

```gherkin
@oracle
Scenario: C001-TS-0474 — Compare the sort direction with Claude Code
  Given W holds "a.rs" modified at 10:00, "b.rs" modified at 12:00 and "c.rs" modified at 11:00 on the same day
  When the runtime and Claude Code 2.1.332 each run Glob with pattern "*.rs"
  Then the parity notes record both orders
```

## C001-REQ-0434

#### C001-AC-0434.1 — More than 100 matches give the first 100 and a truncation flag
```gherkin
Scenario Outline: C001-TS-0475 — The 100-file cap
  Given W holds <count> files "f001.txt" onward, each modified one second after the previous one
  When the model calls Glob with pattern "*.txt"
  Then the tool result lists <listed> paths, starting with the most recently modified file
  And the result <flag> marked as truncated

  Examples:
    | count | listed | flag   |
    | 100   | 100    | is not |
    | 101   | 100    | is     |
```
In the 101-file row, "f001.txt", the oldest file, is the path left out.

## C001-REQ-0435

#### C001-AC-0435.1 — Glob includes files excluded by .gitignore
```gherkin
Scenario: C001-TS-0476 — A gitignored file is listed
  Given W is a git repository whose ".gitignore" holds the line "target/"
  And W holds the files "src/main.rs" and "target/out.rs"
  When the model calls Glob with pattern "**/*.rs"
  Then the tool result lists "W/src/main.rs" and "W/target/out.rs"
```

## C001-REQ-0436

#### C001-AC-0436.1 — A null byte in pattern or path is refused without searching
```gherkin
Scenario Outline: C001-TS-0477 — Refuse a null byte
  Given W holds the file "src/main.rs"
  When the model calls Glob with <input>
  Then the tool result is an error result
  And the tool result lists no path

  Examples:
    | input                                    |
    | pattern "*.rs\u0000../**", no path       |
    | pattern "*.rs", path "W/src\u0000/etc"   |
```

## C001-REQ-0437

#### C001-AC-0437.1 — A path that is not an existing directory is reported
```gherkin
Scenario Outline: C001-TS-0478 — Glob in a missing directory
  Given W holds the file "README.md" and no directory "nope"
  When the model calls Glob with pattern "*" and path "<path>"
  Then the tool result is an error result that states the directory does not exist

  Examples:
    | path        |
    | W/nope      |
    | W/README.md |
```

## C001-REQ-0438

#### C001-AC-0438.1 — Grep searches contents with ripgrep regular-expression syntax
```gherkin
Scenario: C001-TS-0479 — Find files that define a function
  Given W holds "a.rs" containing "fn alpha() {}\n", "b.rs" containing "fn  beta(x: u8) {}\n" and "c.rs" containing "let gamma = 1;\n"
  When the model calls Grep with pattern "fn\s+\w+\(" and no path
  Then the tool result lists exactly the paths "W/a.rs" and "W/b.rs"
```

```gherkin
Scenario: C001-TS-0480 — Search a single file with a Perl-style class
  Given W holds "v.txt" containing "version 12\nno digits\n"
  When the model calls Grep with pattern "\d+", path "W/v.txt" and output mode content
  Then the tool result holds the line 1 "version 12" of "W/v.txt" and no other line
```

```gherkin
Scenario: C001-TS-0481 — A pattern prone to backtracking finishes
  Given W holds "a.txt" containing 50 000 "a" characters followed by "b"
  When the model calls Grep with pattern "(a+)+$" and path "W/a.txt"
  Then the tool result arrives within 5 seconds of the call
  And the tool result lists no path
```

## C001-REQ-0439

#### C001-AC-0439.1 — The default output mode lists the files with a match
```gherkin
Scenario Outline: C001-TS-0482 — files_with_matches mode
  Given W holds "a.rs" with 3 lines containing "todo", "b.rs" with 1 such line and "c.rs" with none
  When the model calls Grep with pattern "todo" and <mode>
  Then the tool result lists exactly the paths "W/a.rs" and "W/b.rs", once each

  Examples:
    | mode                             |
    | no output mode                   |
    | output mode files_with_matches   |
```

## C001-REQ-0440

#### C001-AC-0440.1 — Content mode returns each matching line with path and line number
```gherkin
Scenario: C001-TS-0483 — content mode
  Given W holds "src/a.rs" containing "let a = 0;\nlet total = 0;\nreturn total;\n"
  When the model calls Grep with pattern "total" and output mode content
  Then the tool result holds exactly two entries
  And one entry holds path "W/src/a.rs", line number 2 and the text "let total = 0;"
  And the other entry holds path "W/src/a.rs", line number 3 and the text "return total;"
```

## C001-REQ-0441

#### C001-AC-0441.1 — Context options add lines after, before or around each match
```gherkin
Scenario Outline: C001-TS-0484 — Context lines around a match on line 5 of 9
  Given W holds "n.txt" with the 9 lines "l1" to "l9"
  When the model calls Grep with pattern "^l5$", output mode content and <option> 1
  Then the tool result holds exactly the lines numbered <lines> of "W/n.txt"

  Examples:
    | option | lines   |
    | -A     | 5, 6    |
    | -B     | 4, 5    |
    | -C     | 4, 5, 6 |
```

```gherkin
Scenario: C001-TS-0485 — Context before a match on the first line
  Given W holds "n.txt" with the 9 lines "l1" to "l9"
  When the model calls Grep with pattern "^l1$", output mode content and -B 2
  Then the tool result holds exactly the line numbered 1 of "W/n.txt"
  And the tool result is not an error result
```

## C001-REQ-0442

#### C001-AC-0442.1 — Count mode returns per-file counts and the total
```gherkin
Scenario: C001-TS-0486 — count mode
  Given W holds "a.rs" with 3 matches of "todo", "b.rs" with 1 match and "c.rs" with none
  When the model calls Grep with pattern "todo" and output mode count
  Then the tool result states 3 for "W/a.rs" and 1 for "W/b.rs"
  And the tool result states the total 4
  And the tool result does not name "W/c.rs"
```

## C001-REQ-0443

#### C001-AC-0443.1 — A glob filter limits the searched files
```gherkin
Scenario Outline: C001-TS-0487 — Filter by glob
  Given W holds "a.rs", "Cargo.toml" and "notes.md", each containing "serde"
  When the model calls Grep with pattern "serde" and glob "<glob>"
  Then the tool result lists exactly the paths <paths>

  Examples:
    | glob           | paths                       |
    | *.rs           | W/a.rs                      |
    | *.{rs,toml}    | W/a.rs, W/Cargo.toml        |
```

## C001-REQ-0444

#### C001-AC-0444.1 — A type filter limits the searched files to that type of ripgrep's default type table
```gherkin
Scenario: C001-TS-0488 — Filter by ripgrep file type
  Given W holds "a.rs" and "notes.md", each containing "serde"
  When the model calls Grep with pattern "serde" and type "rust"
  Then the tool result lists exactly the path "W/a.rs"
```
```gherkin
Scenario Outline: C001-TS-04507 — Type "<type>" uses the globs of the default type table
  Given W holds "a.js", "b.mjs", "c.ts", "d.py" and "e.pyi", each containing "needle"
  When the model calls Grep with pattern "needle" and type "<type>"
  Then the tool result lists exactly the paths <paths>

  Examples:
    | type | paths                     |
    | js   | "W/a.js", "W/b.mjs"       |
    | py   | "W/d.py", "W/e.pyi"       |
```

## C001-REQ-0454

#### C001-AC-0454.1 — A type that is not in ripgrep's default type table is refused with its name, without searching
```gherkin
Scenario Outline: C001-TS-04508 — Grep with the unknown type "<type>"
  Given W holds "a.rs" containing "serde"
  When the model calls Grep with pattern "serde" and type "<type>"
  Then the tool result is an error result that names the type "<type>"
  And the tool result lists no path
  And the query goes on and ends with a result message

  Examples:
    | type      |
    | rustlang  |
    | RUST      |
    |           |
```
```gherkin
Scenario: C001-TS-04509 — An unknown type opens no file
  Given W holds 1 000 files and a probe that counts file opens under W
  When the model calls Grep with pattern "serde" and type "no-such-type"
  Then the tool result is an error result that names the type "no-such-type"
  And the probe counted 0 file opens under W
```

## C001-REQ-0445

#### C001-AC-0445.1 — -i matches without regard to case
```gherkin
Scenario Outline: C001-TS-0489 — Case-insensitive matching
  Given W holds "t.txt" with the lines "TODO one", "Todo two" and "todo three"
  When the model calls Grep with pattern "todo", output mode content<flag>
  Then the tool result holds exactly the lines numbered <lines>

  Examples:
    | flag    | lines   |
    | , -i    | 1, 2, 3 |
    |         | 3       |
```

## C001-REQ-0446

#### C001-AC-0446.1 — multiline lets a match span line ends
```gherkin
Scenario Outline: C001-TS-0490 — A match across three lines
  Given W holds "s.rs" containing "struct Foo {\n    a: u8,\n}\n"
  When the model calls Grep with pattern "struct Foo \{.*?\}"<flag>
  Then the tool result <outcome>

  Examples:
    | flag            | outcome                      |
    | , multiline     | lists the path "W/s.rs"      |
    |                 | lists no path                |
```

## C001-REQ-0447

#### C001-AC-0447.1 — offset and head_limit page the output entries
```gherkin
Scenario Outline: C001-TS-0491 — Page ten entries
  Given W holds the files "m01.txt" to "m10.txt", each with one line "hit", so that the call yields 10 entries in a fixed order E1 to E10
  When the model calls Grep with pattern "hit", <mode><paging>
  Then the tool result holds exactly the entries <entries>

  Examples:
    | mode                         | paging                      | entries   |
    | no output mode               | , offset 0, head_limit 3    | E1 to E3  |
    | no output mode               | , offset 3, head_limit 3    | E4 to E6  |
    | no output mode               | , offset 8                  | E9, E10   |
    | output mode content          | , head_limit 2              | E1, E2    |
```

```gherkin
Scenario: C001-TS-0492 — A page that starts at the last entry
  Given the call of C001-TS-0491 yields 10 entries E1 to E10
  When the model calls Grep with pattern "hit", offset 9, head_limit 5
  Then the tool result holds exactly the entry E10
```

## C001-REQ-0448

#### C001-AC-0448.1 — An offset at or past the last entry returns the notice with the entry count
```gherkin
Scenario Outline: C001-TS-0493 — Offset past the entries
  Given W holds the files "m01.txt" to "m10.txt", each with one line "hit"
  When the model calls Grep with pattern "hit" and offset <offset>
  Then the tool result contains "No entries at this offset" and the number 10

  Examples:
    | offset |
    | 10     |
    | 15     |
```

## C001-REQ-0449

#### C001-AC-0449.1 — Grep skips gitignored files
```gherkin
Scenario: C001-TS-0494 — A gitignored file is not searched
  Given W is a git repository whose ".gitignore" holds the line "target/"
  And "W/src/main.rs" and "W/target/out.rs" both contain "needle"
  When the model calls Grep with pattern "needle"
  Then the tool result lists exactly the path "W/src/main.rs"
```

```gherkin
Scenario: C001-TS-04510 — Outside a git repository the .gitignore rules still apply
  Given W is not inside a git repository: neither W nor any of its parent directories holds a ".git" entry
  And W's ".gitignore" holds the line "target/"
  And "W/src/main.rs" and "W/target/out.rs" both contain "needle"
  When the model calls Grep with pattern "needle"
  Then the tool result lists exactly the path "W/src/main.rs"
```
ripgrep's default would also list `W/target/out.rs` here, because it applies `.gitignore` only
inside a git repository; the Grep tool applies it outside one too (parity note of C001-REQ-0449,
C001-ADR-006; critic CR-33). The test creates W in a temporary directory that no git repository
encloses and checks that precondition before the call.

## C001-REQ-0450

#### C001-AC-0450.1 — An invalid pattern returns the regex engine's diagnostic
```gherkin
Scenario: C001-TS-0495 — Unclosed group
  Given W holds "a.rs" containing "fn a() {}\n"
  When the model calls Grep with pattern "fn("
  Then the tool result is an error result that contains the regex engine's diagnostic for "fn(", which reports an unclosed group
```

```gherkin
Scenario: C001-TS-0496 — A pattern above the engine's compiled size limit is refused
  Given W holds "a.txt" containing "a\n"
  When the model calls Grep with pattern "(a{1000}){1000}"
  Then the tool result is an error result that contains the regex engine's size-limit diagnostic
  And the query goes on to the next model request
```

## C001-REQ-0451

#### C001-AC-0451.1 — Grep works with no rg executable installed
```gherkin
Scenario: C001-TS-0497 — Search on a machine without ripgrep
  Given the runtime process's PATH holds no "rg" executable except a stub "rg" that writes the file "rg-called" in a marker directory
  And W holds "a.rs" containing "needle"
  When the model calls Grep with pattern "needle"
  Then the tool result lists exactly the path "W/a.rs"
  And no file "rg-called" exists in the marker directory
```

## C001-REQ-0452

#### C001-AC-0452.1 — Glob and Grep are in the default tool set on every platform
```gherkin
Scenario Outline: C001-TS-0498 — Default tool set per platform
  Given the runtime runs on <platform> and the query options select no tools explicitly
  When the query sends its first Messages API request
  Then the tool definitions recorded by the mocked model client include "Glob" and "Grep"

  Examples:
    | platform |
    | Linux    |
    | macOS    |
    | Windows  |
```

## Coverage table

| REQ | happy | alternate | boundary | error | authorization | concurrency/idempotency | abuse |
|---|---|---|---|---|---|---|---|
| C001-REQ-0401 | TS-0401 | TS-0402 | n/a: no size or count limit in the rule | n/a: failures after resolution are the per-tool errors (TS-0429, TS-0460, TS-0478) | TS-0403 | n/a | TS-0404 |
| C001-REQ-0402 | TS-0405 | n/a: one output form | TS-0406 | n/a: read failures are C001-REQ-0410, C001-REQ-0411, C001-REQ-0413 | TS-0407 | n/a | n/a: no input beyond the path; path misuse is TS-0404 |
| C001-REQ-0403 | TS-0408 | TS-0414 | TS-0409 | n/a: out-of-range values are C001-REQ-0404 and C001-REQ-0409; schema-invalid values are C001-REQ-0304 | n/a | n/a | n/a: an oversized range is TS-0410 |
| C001-REQ-0404 | TS-0410 | TS-04501 | TS-0411 | TS-0410 | n/a | n/a | TS-04501 |
| C001-REQ-0405 | TS-0412 | TS-0414 | TS-0413 | TS-0412 | n/a | n/a | n/a: the limit itself bounds misuse; TS-0412 |
| C001-REQ-0406 | TS-0415 | n/a: one partial-view form | TS-0416 | n/a: the rule returns content, not an error | n/a | n/a | n/a: output bounded by the rule itself |
| C001-REQ-0407 | TS-0417 | TS-04502 | TS-04502 | n/a: a read above the remaining space is C001-REQ-0453 | n/a | n/a | n/a: bounded by the remaining space (C001-REQ-0453) |
| C001-REQ-0453 | TS-04503 | TS-04504, TS-04506 | TS-04504 | TS-04503, TS-04505 | n/a | n/a | TS-04505 |
| C001-REQ-0408 | TS-0419 | n/a: one notice | TS-0420 | n/a: the notice is not an error | n/a | n/a | n/a: no input to misuse |
| C001-REQ-0409 | TS-0421 | n/a: one notice | TS-0409 | n/a: the notice is not an error | n/a | n/a | n/a: no input to misuse beyond the offset value |
| C001-REQ-0410 | TS-0422 | n/a: one refusal form | n/a: no limit | TS-0422 | n/a | n/a | n/a: directory listing is offered through permission-checked tools |
| C001-REQ-0411 | TS-0423 | TS-0425, TS-0426 | TS-0425 | TS-0423, TS-0424 | n/a | n/a | TS-0424 |
| C001-REQ-0412 | TS-0427 | TS-0427 | TS-0428 | TS-0428 | n/a | n/a | n/a: undecodable bytes are shown, not executed |
| C001-REQ-0413 | TS-0429 | n/a: one refusal form | n/a: no limit | TS-0429 | n/a | n/a | n/a: no input beyond the path |
| C001-REQ-0414 | TS-0430 | TS-0431 | TS-0432 | n/a: write failures are C001-REQ-0417, C001-REQ-0418, C001-REQ-0419 and TS-0436 | TS-0434 | TS-0433 | n/a: path misuse is TS-0404 and C001-REQ-0745 |
| C001-REQ-0415 | TS-0435 | n/a: one behaviour | n/a: no depth limit stated | TS-0436 | n/a | n/a | n/a: created directories lie on the path the engine allowed |
| C001-REQ-0416 | TS-0437 | TS-0438 | TS-0438 | n/a: encoding cannot fail for valid content | n/a | n/a | n/a: no input beyond the content |
| C001-REQ-0417 | TS-0439 | TS-0440 | TS-0441 | TS-0439 | n/a | n/a | TS-0439 |
| C001-REQ-0418 | TS-0443 | TS-0445 | TS-0444 | TS-0442 | n/a | n/a | TS-0442 |
| C001-REQ-0419 | TS-0446 | TS-0448 | TS-0447 | TS-0447 | TS-0448 | n/a | TS-0448 |
| C001-REQ-0420 | TS-0449 | TS-0451 | TS-0451 | n/a: failures are C001-REQ-0422 to C001-REQ-0427 | TS-0452 | TS-0450 | TS-0451 |
| C001-REQ-0421 | TS-0453 | n/a: one option | TS-0454 | TS-0455 | n/a | n/a | n/a: replacements are bounded by the occurrences in the file |
| C001-REQ-0422 | TS-0455 | TS-0455 | TS-0455 | TS-0455 | n/a | n/a | n/a: no fuzzy matching to exploit; TS-0455 |
| C001-REQ-0423 | TS-0456 | TS-0456 | n/a: two occurrences is the lowest ambiguous count | TS-0456 | n/a | n/a | n/a: refusal leaves the file unchanged |
| C001-REQ-0424 | TS-0457 | n/a: one refusal form | n/a: equality has no boundary | TS-0457 | n/a | n/a | n/a: refusal leaves the file unchanged |
| C001-REQ-0425 | TS-0458 | TS-0459 | n/a: empty is the boundary itself | TS-0458 | n/a | n/a | n/a: refusal leaves the file unchanged |
| C001-REQ-0426 | TS-0460 | n/a: one refusal form | n/a: no limit | TS-0460 | n/a | n/a | n/a: no file is created |
| C001-REQ-0427 | TS-0461 | TS-0461 | TS-0462 | TS-0461 | n/a | n/a | n/a: refusal leaves the file unchanged |
| C001-REQ-0428 | TS-0462 | n/a: one encoding | n/a: no limit | n/a: encoding errors are C001-REQ-0427 | n/a | n/a | n/a: no input beyond the strings |
| C001-REQ-0429 | TS-0449 | TS-0463 | TS-0464 | TS-0463 | n/a | n/a | TS-0463 |
| C001-REQ-0430 | TS-0465 | TS-0467 | TS-0466 | TS-0466 | TS-0467 | n/a | TS-0467 |
| C001-REQ-0431 | TS-0468 | TS-0468 | TS-0469 | TS-0469 | TS-0469 | n/a | TS-0469 |
| C001-REQ-0432 | TS-0470 | TS-0471 | TS-0472 | n/a: failures are C001-REQ-0436 and C001-REQ-0437 | n/a | n/a | n/a: patterns reaching outside the working directories are path-rule checks (C001-REQ-0746, C001-REQ-0747) |
| C001-REQ-0433 | TS-0473 | TS-0474 | n/a: equal times have no stated order | n/a: ordering cannot fail | n/a | n/a | n/a: no input to misuse |
| C001-REQ-0434 | TS-0475 | n/a: one cap | TS-0475 | n/a: the cap is not an error | n/a | n/a | TS-0475 |
| C001-REQ-0435 | TS-0476 | n/a: one rule | n/a: no limit | n/a: the rule cannot fail | n/a | n/a | n/a: Read deny rules on results are C001-REQ-0747 |
| C001-REQ-0436 | TS-0477 | TS-0477 | n/a: one forbidden byte | TS-0477 | n/a | n/a | TS-0477 |
| C001-REQ-0437 | TS-0478 | TS-0478 | n/a: no limit | TS-0478 | n/a | n/a | n/a: no search runs |
| C001-REQ-0438 | TS-0479 | TS-0480 | n/a: no limit | TS-0495 | n/a | n/a | TS-0481 |
| C001-REQ-0439 | TS-0482 | TS-0482 | n/a: no limit | n/a: failures are C001-REQ-0450 | n/a | n/a | n/a: output bounded by C001-REQ-0447 and C001-REQ-0321 |
| C001-REQ-0440 | TS-0483 | n/a: one output form | n/a: no limit | n/a: failures are C001-REQ-0450 | n/a | n/a | n/a: output bounded by C001-REQ-0447 and C001-REQ-0321 |
| C001-REQ-0441 | TS-0484 | TS-0484 | TS-0485 | n/a: the requirement states no failure | n/a | n/a | n/a: output bounded by C001-REQ-0447 and C001-REQ-0321 |
| C001-REQ-0442 | TS-0486 | n/a: one output form | n/a: no limit | n/a: failures are C001-REQ-0450 | n/a | n/a | n/a: no input beyond the pattern |
| C001-REQ-0443 | TS-0487 | TS-0487 | n/a: no limit | n/a: the requirement states no failure | n/a | n/a | n/a: the filter narrows the search only |
| C001-REQ-0444 | TS-0488 | TS-04507 | TS-04507 | n/a: an unknown type name is C001-REQ-0454 | n/a | n/a | n/a: the filter narrows the search only |
| C001-REQ-0454 | TS-04508 | TS-04508 | TS-04508 | TS-04508, TS-04509 | n/a | n/a | TS-04509 |
| C001-REQ-0445 | TS-0489 | TS-0489 | n/a: no limit | n/a: the flag cannot fail | n/a | n/a | n/a: no input beyond the flag |
| C001-REQ-0446 | TS-0490 | TS-0490 | n/a: no limit | n/a: failures are C001-REQ-0450 | n/a | n/a | TS-0481 |
| C001-REQ-0447 | TS-0491 | TS-0491 | TS-0492 | n/a: an offset past the entries is C001-REQ-0448 | n/a | n/a | n/a: paging only reduces output; the overall size bound is C001-REQ-0321 (TS-03047) |
| C001-REQ-0448 | TS-0493 | TS-0493 | TS-0493 | n/a: the notice is not an error | n/a | n/a | n/a: no output beyond the notice |
| C001-REQ-0449 | TS-0494 | TS-04510 | n/a: no limit | n/a: the rule cannot fail | n/a | n/a | n/a: Read deny rules on results are C001-REQ-0747 |
| C001-REQ-0450 | TS-0495 | n/a: one refusal form | TS-0496 | TS-0495 | n/a | n/a | TS-0496 |
| C001-REQ-0451 | TS-0497 | n/a: one condition | n/a: no limit | n/a: the requirement states no failure | n/a | n/a | TS-0497 |
| C001-REQ-0452 | TS-0498 | TS-0498 | n/a: no limit | n/a: tool-set selection errors are C001-REQ-0314 | n/a | n/a | n/a: no input |

Column notes:

- **authorization** `n/a`: the requirement acts after the permission engine has decided the call;
  rule, mode and path checks of these tools are specified and tested in C001-CAP-07
  (C001-US-0703, C001-US-0705). The tool-level gates are shown in TS-0403, TS-0407, TS-0434,
  TS-0452 and the read-dependent rules in TS-0448, TS-0467, TS-0469.
- **concurrency/idempotency** `n/a`: the requirement concerns one call on a file that does not
  change during the call; concurrent scheduling of Read, Glob and Grep is C001-REQ-0318 and
  C001-REQ-0319, and Write and Edit run one at a time (C001-REQ-0319).
