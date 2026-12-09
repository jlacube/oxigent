---
id: "C001-CAP-04"
artifact: spec/requirements
change: "CHG-001"
phase: 10-spec
status: draft
capability: "File and search tools"
---
# C001-CAP-04 — Requirements

Stories: [stories.md](stories.md). Every call of these tools passes the permission engine first
(C001-CAP-07): rule evaluation, path rules, working directories and the best-effort application of
`Read(...)` deny rules to Glob and Grep results belong to C001-US-0703 and C001-US-0705. Of these
tools only Read sets its own output limits (C001-REQ-0404 to C001-REQ-0407, C001-REQ-0453); the
results of Write, Edit, Glob and Grep are bounded by the spill rule of C001-REQ-0321 (C001-US-0305),
in addition to the Glob cap of C001-REQ-0434 and Grep paging (C001-REQ-0447). Result texts and lists:
C001-IF-012 §4 to §8; component C001-COMP-011. Parity notes (DOD-G-07) record every **Parity**
line below against `@anthropic-ai/claude-agent-sdk` 0.3.332 and Claude Code 2.1.332 (C001-DEC-007,
C001-DEC-008). Terms used below (Read tool, Write tool, Edit tool, Glob tool, Grep tool, default
tool set, partial view, read by the session, model capability table, binary-extension list) belong
in `40-domain/glossary-delta.md`. A file is **read by the session** when the session contains a
Read call of that file whose result was not a partial view (C001-REQ-0406); for the Edit tool, a
shell read of C001-REQ-0431 also counts.

## Common to the file and search tools

### C001-REQ-0401 — Resolve relative paths against the working directory
- **Pattern:** event-driven
- **Statement:** WHEN a Read, Write, Edit, Glob or Grep call gives a relative path, THE runtime SHALL resolve that path against the working directory of the query before the permission engine evaluates the call.
- **Rationale:** RC-26 (path rules are matched on resolved paths); the working directory is the `cwd` option (F-09, C001-US-0110).
- **Parity:** Claude Code's tool descriptions ask the model for absolute paths (F-13 input types); accepting a relative path is a superset of that behaviour.
- **Stories:** C001-US-0401, C001-US-0402, C001-US-0403, C001-US-0404, C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0401.1

## Read (C001-US-0401)

### C001-REQ-0402 — Return text with line numbers
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine allows a Read call on a text file, THE Read tool SHALL return the file's lines, each prefixed by its line number counted from 1 and a tab character.
- **Rationale:** RC-11 (text with line numbers); F-13 `FileReadInput`.
- **Stories:** C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0402.1

### C001-REQ-0403 — Page through a file with offset and limit
- **Pattern:** event-driven
- **Statement:** WHEN a Read call gives an `offset` or a `limit`, THE Read tool SHALL return the lines that start at line `offset` (line 1 when absent) and number at most `limit` (all remaining lines when absent).
- **Rationale:** RC-11 (`offset`, `limit`); F-13 `FileReadInput`.
- **Stories:** C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0403.1

### C001-REQ-0404 — Refuse a range above the per-call token limit
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Read call that gives an `offset` or a `limit` would return a result text whose token estimate exceeds 25 000 tokens, THEN THE Read tool SHALL return an error result that states that token estimate and advises a smaller `offset` and `limit` range.
- **Rationale:** RC-11 (one call returns at most 25 000 tokens). The token estimate is `ceil(UTF-8 byte length / 4)` of the text, computed locally with no network call and no tokenizer (C001-IF-012 §3); the same estimate serves C001-REQ-0406, C001-REQ-0407 and C001-REQ-0453. Error text: C001-IF-012 §4, kind `too_large` (ERR-TOOL-012).
- **Parity:** Claude Code counts with its own tokenizer (RC-11), so the boundary can fall at another line; the parity notes record the estimate.
- **Stories:** C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0404.1

### C001-REQ-0405 — Refuse an oversized whole-file read
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Read call gives neither `offset` nor `limit` and the file is larger than 256 KB (262 144 bytes), THEN THE Read tool SHALL return an error result that states the file size and advises reading the file in ranges with `offset` and `limit`.
- **Rationale:** RC-11 (whole file over 256 KB refused with advice to page).
- **Stories:** C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0405.1

### C001-REQ-0406 — Return a partial view of a long whole-file read
- **Pattern:** event-driven
- **Statement:** WHEN a Read call gives neither `offset` nor `limit` and the result text of the whole file would have a token estimate (C001-REQ-0404) above 25 000 tokens, THE Read tool SHALL return the leading lines whose result text stays within a token estimate of 25 000 tokens, followed by a partial-view notice that states the number of lines returned and the total number of lines.
- **Rationale:** RC-11 (first page with a `PARTIAL view` notice). A partial view does not count as a read for C001-REQ-0418, C001-REQ-0419, C001-REQ-0429 and C001-REQ-0430 (RC-11, RC-12).
- **Stories:** C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0406.1

### C001-REQ-0407 — Size a large read against the remaining context window
- **Pattern:** optional-feature
- **Statement:** WHERE a Read call sets `allow_large` to true, THE Read tool SHALL replace the 256 KB limit of C001-REQ-0405 and the 25 000-token limit of C001-REQ-0404 and C001-REQ-0406 with the context-window space remaining in the session, compared with the token estimate (C001-REQ-0404) of the result text.
- **Rationale:** RC-11 (`allow_large`, CLI 2.1.296+); F-13 `FileReadInput`. Remaining space: effective compaction threshold minus the latest context size minus the estimate of content added since (C001-IF-012 §3), supplied by C001-COMP-008 (C001-CAP-10). A read above it: C001-REQ-0453.
- **Stories:** C001-US-0401
- **Priority:** Should
- **Acceptance:** C001-AC-0407.1

### C001-REQ-0453 — Refuse a large read above the remaining context window
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Read call sets `allow_large` to true and the token estimate (C001-REQ-0404) of the result text it would return exceeds the context-window space remaining in the session, THEN THE Read tool SHALL return an error result that states that token estimate and the remaining space and advises a smaller `offset` and `limit` range, without returning a partial view.
- **Rationale:** RC-11 does not state this outcome. An error matches the refusals of C001-REQ-0404 and C001-REQ-0405 and keeps one read from filling the context up to the compaction threshold (C001-CAP-10). Q-allowlarge-01, confirmed by P-01, Q-assumptions-01 (10-spec Round 12). It covers a whole file above 256 KB and a range alike. Remaining space: C001-IF-012 §3; kind `too_large` (ERR-TOOL-012).
- **Parity:** the opt-in differential oracle (C001-DEC-003) checks Claude Code's outcome and the parity notes record any difference.
- **Stories:** C001-US-0401
- **Priority:** Should
- **Acceptance:** C001-AC-0453.1

### C001-REQ-0408 — Report an empty file
- **Pattern:** event-driven
- **Statement:** WHEN a Read call targets a file of 0 bytes, THE Read tool SHALL return a notice that the file is empty.
- **Rationale:** RC-11 (empty-file notice).
- **Stories:** C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0408.1

### C001-REQ-0409 — Report an offset past the end of the file
- **Pattern:** event-driven
- **Statement:** WHEN a Read call gives an `offset` greater than the number of lines in the file, THE Read tool SHALL return a notice that states the number of lines in the file.
- **Rationale:** RC-11 (offset past the end returns the line count).
- **Stories:** C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0409.1

### C001-REQ-0410 — Refuse a directory
- **Pattern:** unwanted-behaviour
- **Statement:** IF the path of a Read call names a directory, THEN THE Read tool SHALL return an error result that states that the path is a directory and names the Glob tool and the Bash tool as the ways to list it.
- **Rationale:** RC-11 (directories refused).
- **Stories:** C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0410.1

### C001-REQ-0411 — Refuse a binary file
- **Pattern:** unwanted-behaviour
- **Statement:** IF the file of a Read call has an extension on the Read tool's documented binary-extension list, or its content contains a NUL byte and does not start with a UTF-16 byte-order mark, THEN THE Read tool SHALL return an error result that names the file type and suggests another way to inspect the file.
- **Rationale:** RC-11 (binary extensions such as `.xlsx`, `.parquet`, `.zip` refused with a suggestion). In CHG-001 the list also holds the image and PDF extensions, whose Read forms are later (RC-20, C001-US-0401 Out of scope).
- **Parity:** Claude Code 2.1.332 returns images and PDFs through Read (RC-20); CHG-001 refuses them until RC-20 is delivered. A `.ipynb` file is read as plain JSON text, not as cells.
- **Stories:** C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0411.1

### C001-REQ-0412 — Decode text content
- **Pattern:** event-driven
- **Statement:** WHEN the Read tool returns file content, THE Read tool SHALL decode it as UTF-16 when the file starts with a UTF-16 byte-order mark and as UTF-8 otherwise, showing each invalid byte sequence as U+FFFD.
- **Rationale:** RC-12 and RC-13 (UTF-8 files, UTF-16 LE with BOM accepted by Edit, U+FFFD guard on Write) need a defined decoding on the read side.
- **Stories:** C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0412.1

### C001-REQ-0413 — Report a missing file
- **Pattern:** unwanted-behaviour
- **Statement:** IF the file of a Read call does not exist, THEN THE Read tool SHALL return an error result that states that the file does not exist.
- **Rationale:** RC-11; tool failures reach the model as error results and do not fail the query (F-14, C001-US-0109).
- **Stories:** C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0413.1

## Write (C001-US-0402)

### C001-REQ-0414 — Create or replace a whole file
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine allows a Write call, THE Write tool SHALL make the content of the target file exactly the call's content, creating the file when it does not exist.
- **Rationale:** RC-12 (creates or overwrites with the full content; never appends or merges).
- **Stories:** C001-US-0402
- **Priority:** Must
- **Acceptance:** C001-AC-0414.1

### C001-REQ-0415 — Create missing parent directories
- **Pattern:** event-driven
- **Statement:** WHEN the parent directory of a Write call's target file does not exist, THE Write tool SHALL create the missing directories before it writes the file.
- **Rationale:** RC-12 (file creation); the directories lie on the path the permission engine already allowed (C001-US-0705).
- **Stories:** C001-US-0402
- **Priority:** Should
- **Acceptance:** C001-AC-0415.1

### C001-REQ-0416 — Write UTF-8
- **Pattern:** ubiquitous
- **Statement:** THE Write tool SHALL encode the content it writes as UTF-8 without a byte-order mark.
- **Rationale:** RC-12 (saves UTF-8).
- **Stories:** C001-US-0402
- **Priority:** Must
- **Acceptance:** C001-AC-0416.1

### C001-REQ-0417 — Refuse to write U+FFFD into a non-UTF-8 file
- **Pattern:** unwanted-behaviour
- **Statement:** IF a Write call would replace a file that is not valid UTF-8 with content that contains U+FFFD, THEN THE Write tool SHALL return an error result and leave the file unchanged.
- **Rationale:** RC-12 (refusal protects files whose undecodable bytes the model saw as U+FFFD, C001-REQ-0412).
- **Stories:** C001-US-0402
- **Priority:** Must
- **Acceptance:** C001-AC-0417.1

### C001-REQ-0418 — Require a read before overwriting (models that need it)
- **Pattern:** complex
- **Statement:** WHILE the active model is marked as requiring a prior read in the model capability table, or is absent from that table, IF a Write call targets an existing file that the session has not read, THEN THE Write tool SHALL return an error result that asks for a Read of the file first and leave the file unchanged.
- **Rationale:** RC-12 (prior read required on Opus 4.6, Haiku 4.5 and older models); RK-10 (model-dependent behaviour, capability table keyed by model ID, C001-US-0203). "Read" means a Read call of the file whose result was not a partial view (C001-REQ-0406).
- **Stories:** C001-US-0402
- **Priority:** Must
- **Acceptance:** C001-AC-0418.1

### C001-REQ-0419 — Require a read before overwriting (models that relax the rule)
- **Pattern:** complex
- **Statement:** WHILE the active model is marked as relaxing the prior-read rule in the model capability table, IF a Write call targets an existing file that the session has not read and either a Read of that file in the session returned a partial view or a Read call for that file would need approval from the permission engine, THEN THE Write tool SHALL return an error result that asks for a Read of the file first and leave the file unchanged.
- **Rationale:** RC-12 (newer models may overwrite unread files when reading would not need a permission prompt; partially read files always need the read); RK-10.
- **Stories:** C001-US-0402
- **Priority:** Must
- **Acceptance:** C001-AC-0419.1

## Edit (C001-US-0403)

### C001-REQ-0420 — Replace a unique exact match
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine allows an Edit call whose `old_string` occurs exactly once in the file's current content on disk, THE Edit tool SHALL replace that occurrence with `new_string`, comparing characters exactly, whitespace included, without regular-expression or fuzzy matching.
- **Rationale:** RC-13 (exact string replacement; a file changed on disk after the read can still be edited when the match is unambiguous). Edit and Write calls are governed by `Edit(...)` rules, and a `Read(...)` deny applies before any check of the tool (RC-10, RC-13, C001-US-0703).
- **Stories:** C001-US-0403
- **Priority:** Must
- **Acceptance:** C001-AC-0420.1

### C001-REQ-0421 — Replace every occurrence on request
- **Pattern:** event-driven
- **Statement:** WHEN an Edit call sets `replace_all` to true and `old_string` occurs in the file, THE Edit tool SHALL replace every occurrence of `old_string` with `new_string` and state the number of replacements in the result.
- **Rationale:** RC-13 (`replace_all`); F-13 `FileEditInput`.
- **Stories:** C001-US-0403
- **Priority:** Must
- **Acceptance:** C001-AC-0421.1

### C001-REQ-0422 — Refuse a missing match
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `old_string` of an Edit call does not occur in the file's current content, THEN THE Edit tool SHALL return an error result that states that the string was not found and leave the file unchanged.
- **Rationale:** RC-13 (the string must match exactly).
- **Stories:** C001-US-0403
- **Priority:** Must
- **Acceptance:** C001-AC-0422.1

### C001-REQ-0423 — Refuse an ambiguous match
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `old_string` of an Edit call occurs more than once in the file and `replace_all` is not true, THEN THE Edit tool SHALL return an error result that states the number of occurrences and leave the file unchanged.
- **Rationale:** RC-13 (unique unless `replace_all`).
- **Stories:** C001-US-0403
- **Priority:** Must
- **Acceptance:** C001-AC-0423.1

### C001-REQ-0424 — Refuse an edit that changes nothing
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `old_string` and `new_string` of an Edit call are equal, THEN THE Edit tool SHALL return an error result that states that there is no change to make and leave the file unchanged.
- **Rationale:** RC-13 (exact replacement); an identical replacement has no observable effect and signals a model mistake.
- **Stories:** C001-US-0403
- **Priority:** Should
- **Acceptance:** C001-AC-0424.1

### C001-REQ-0425 — Refuse an empty search string
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `old_string` of an Edit call is empty, THEN THE Edit tool SHALL return an error result that names the Write tool for creating or replacing whole files and leave the file unchanged.
- **Rationale:** RC-13 (an empty string has no unique occurrence); C001-REQ-0414 covers whole-file writes.
- **Parity:** RC-13 does not state Claude Code's handling of an empty `old_string`; the opt-in differential oracle (C001-DEC-003) checks it and the parity notes record any difference.
- **Stories:** C001-US-0403
- **Priority:** Should
- **Acceptance:** C001-AC-0425.1

### C001-REQ-0426 — Refuse a missing file
- **Pattern:** unwanted-behaviour
- **Statement:** IF the target file of an Edit call does not exist, THEN THE Edit tool SHALL return an error result that states that the file does not exist.
- **Rationale:** RC-13; tool failures do not fail the query (F-14, C001-US-0109).
- **Stories:** C001-US-0403
- **Priority:** Must
- **Acceptance:** C001-AC-0426.1

### C001-REQ-0427 — Refuse files in other encodings
- **Pattern:** unwanted-behaviour
- **Statement:** IF the target file of an Edit call is neither valid UTF-8 nor UTF-16 LE starting with a byte-order mark, THEN THE Edit tool SHALL return an error result that states the encoding problem and leave the file unchanged.
- **Rationale:** RC-13 (non-UTF-8 files refused, UTF-16 LE with BOM excepted).
- **Stories:** C001-US-0403
- **Priority:** Must
- **Acceptance:** C001-AC-0427.1

### C001-REQ-0428 — Keep the encoding of a UTF-16 LE file
- **Pattern:** event-driven
- **Statement:** WHEN the Edit tool changes a UTF-16 LE file that starts with a byte-order mark, THE Edit tool SHALL write the changed content as UTF-16 LE with the byte-order mark.
- **Rationale:** RC-13 (UTF-16 LE with BOM is editable); keeping the encoding avoids rewriting the whole file in another encoding.
- **Stories:** C001-US-0403
- **Priority:** Must
- **Acceptance:** C001-AC-0428.1

### C001-REQ-0429 — Require a read before editing (models that need it)
- **Pattern:** complex
- **Statement:** WHILE the active model is marked as requiring a prior read in the model capability table, or is absent from that table, IF an Edit call targets a file that the session has not read, THEN THE Edit tool SHALL return an error result that asks for a Read of the file first and leave the file unchanged.
- **Rationale:** RC-13 (read-before-edit, model-dependent as for Write); RC-11 (a partial view does not count); RK-10, C001-US-0203.
- **Stories:** C001-US-0403, C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0429.1

### C001-REQ-0430 — Require a read before editing (models that relax the rule)
- **Pattern:** complex
- **Statement:** WHILE the active model is marked as relaxing the prior-read rule in the model capability table, IF an Edit call targets a file that the session has not read and either a Read of that file in the session returned a partial view or a Read call for that file would need approval from the permission engine, THEN THE Edit tool SHALL return an error result that asks for a Read of the file first and leave the file unchanged.
- **Rationale:** RC-13 (model-dependent as for Write, RC-12); RK-10.
- **Stories:** C001-US-0403, C001-US-0401
- **Priority:** Must
- **Acceptance:** C001-AC-0430.1

### C001-REQ-0431 — Count a single-file shell read as a read
- **Pattern:** ubiquitous
- **Statement:** THE Edit tool SHALL count a file as read by the session when an allowed Bash command of the session consisting of one `cat`, `head`, `tail`, `sed -n`, `grep` or `rg` invocation on that file only, with no pipe and no redirection, exited with code 0.
- **Rationale:** RC-13 (such a command counts as a read for read-before-edit).
- **Stories:** C001-US-0403
- **Priority:** Could
- **Acceptance:** C001-AC-0431.1

## Glob (C001-US-0404)

### C001-REQ-0432 — Find files by glob pattern
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine allows a Glob call, THE Glob tool SHALL return the paths of the files under the call's `path` (the working directory when absent) that match the call's `pattern` in glob syntax with `*`, `?`, `[...]`, `**` and `{a,b}`.
- **Rationale:** RC-14 (standard glob syntax with `**` and `{a,b}`).
- **Stories:** C001-US-0404
- **Priority:** Must
- **Acceptance:** C001-AC-0432.1

### C001-REQ-0433 — Sort results by modification time
- **Pattern:** ubiquitous
- **Statement:** THE Glob tool SHALL order its result paths by file modification time, most recently modified first.
- **Rationale:** RC-14 (sorted by modification time).
- **Open items:** RC-14 does not state the direction; the opt-in differential oracle (C001-DEC-003) checks it and the parity notes record any difference.
- **Stories:** C001-US-0404
- **Priority:** Must
- **Acceptance:** C001-AC-0433.1

### C001-REQ-0434 — Cap results with a truncation flag
- **Pattern:** unwanted-behaviour
- **Statement:** IF more than 100 files match a Glob call, THEN THE Glob tool SHALL return the first 100 paths in the order of C001-REQ-0433 and mark the result as truncated.
- **Rationale:** RC-14 (capped at 100 files with a truncation flag).
- **Stories:** C001-US-0404
- **Priority:** Must
- **Acceptance:** C001-AC-0434.1

### C001-REQ-0435 — Do not filter by .gitignore
- **Pattern:** ubiquitous
- **Statement:** THE Glob tool SHALL include matching files that `.gitignore` rules exclude.
- **Rationale:** RC-14 (does not respect `.gitignore` by default).
- **Parity:** Claude Code's `CLAUDE_CODE_GLOB_NO_IGNORE` environment switch is not read in CHG-001.
- **Stories:** C001-US-0404
- **Priority:** Must
- **Acceptance:** C001-AC-0435.1

### C001-REQ-0436 — Reject a null byte
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `pattern` or the `path` of a Glob call contains a null byte, THEN THE Glob tool SHALL return an error result without searching.
- **Rationale:** RC-14 (a null byte in `pattern` or `path` is an error).
- **Stories:** C001-US-0404
- **Priority:** Must
- **Acceptance:** C001-AC-0436.1

### C001-REQ-0437 — Report a missing search directory
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `path` of a Glob call is not an existing directory, THEN THE Glob tool SHALL return an error result that states that the directory does not exist.
- **Rationale:** RC-14; tool failures do not fail the query (F-14, C001-US-0109).
- **Stories:** C001-US-0404
- **Priority:** Must
- **Acceptance:** C001-AC-0437.1

## Grep (C001-US-0405)

### C001-REQ-0438 — Search file contents with ripgrep syntax
- **Pattern:** event-driven
- **Statement:** WHEN the permission engine allows a Grep call, THE Grep tool SHALL search the file or the files under the call's `path` (the working directory when absent) for the call's `pattern`, read as a regular expression in ripgrep syntax.
- **Rationale:** RC-15 (ripgrep regex syntax, not POSIX).
- **Stories:** C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0438.1

### C001-REQ-0439 — Return matching files by default
- **Pattern:** optional-feature
- **Statement:** WHERE the output mode of a Grep call is `files_with_matches` or not set, THE Grep tool SHALL return the paths of the files that contain at least one match.
- **Rationale:** RC-15 (`files_with_matches` is the default output mode).
- **Stories:** C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0439.1

### C001-REQ-0440 — Return matching lines
- **Pattern:** optional-feature
- **Statement:** WHERE the output mode of a Grep call is `content`, THE Grep tool SHALL return each matching line with its file path and line number.
- **Rationale:** RC-15 (`content` mode).
- **Stories:** C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0440.1

### C001-REQ-0441 — Include context lines
- **Pattern:** optional-feature
- **Statement:** WHERE the output mode of a Grep call is `content` and the call sets a number of context lines after (`-A`), before (`-B`) or around (`-C`) each match, THE Grep tool SHALL include that number of lines after, before or on both sides of each matching line.
- **Rationale:** F-13 (the Grep input type carries ripgrep flags); RC-15.
- **Stories:** C001-US-0405
- **Priority:** Should
- **Acceptance:** C001-AC-0441.1

### C001-REQ-0442 — Return match counts
- **Pattern:** optional-feature
- **Statement:** WHERE the output mode of a Grep call is `count`, THE Grep tool SHALL return the number of matches for each file that matches and the total over all files.
- **Rationale:** RC-15 (`count` per file plus a total).
- **Stories:** C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0442.1

### C001-REQ-0443 — Filter files by glob
- **Pattern:** optional-feature
- **Statement:** WHERE a Grep call sets a `glob` filter, THE Grep tool SHALL search only the files whose paths match that glob.
- **Rationale:** RC-15 (`glob` parameter).
- **Stories:** C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0443.1

### C001-REQ-0444 — Filter files by type
- **Pattern:** optional-feature
- **Statement:** WHERE a Grep call sets a file `type`, THE Grep tool SHALL search only the files that belong to that ripgrep file type.
- **Rationale:** RC-15 (`type` parameter); ripgrep's default type table (C001-IF-012 §8). An unknown type name: C001-REQ-0454.
- **Stories:** C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0444.1

### C001-REQ-0454 — Refuse an unknown file type
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `type` of a Grep call is not a file type of ripgrep's default type table, THEN THE Grep tool SHALL return an error result that names the unknown type, without searching.
- **Rationale:** RC-15 (`type` parameter, ripgrep semantics; `rg --type` refuses an unrecognised type name); C001-IF-012 §8. The input schema accepts any string for `type` (C001-IF-013), so the check happens in the tool. Tool failures do not fail the query (F-14, C001-US-0109). Error kind `invalid_input` (ERR-TOOL-002, [errors.md](../../50-interfaces/errors.md) §2).
- **Stories:** C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0454.1

### C001-REQ-0445 — Match without regard to case
- **Pattern:** optional-feature
- **Statement:** WHERE a Grep call sets case-insensitive matching (`-i`), THE Grep tool SHALL match the pattern without regard to letter case.
- **Rationale:** F-13 (ripgrep flags in the Grep input type).
- **Stories:** C001-US-0405
- **Priority:** Should
- **Acceptance:** C001-AC-0445.1

### C001-REQ-0446 — Match across lines
- **Pattern:** optional-feature
- **Statement:** WHERE a Grep call sets `multiline`, THE Grep tool SHALL let a match span line ends, with `.` matching a newline character.
- **Rationale:** RC-15 (`multiline`).
- **Stories:** C001-US-0405
- **Priority:** Should
- **Acceptance:** C001-AC-0446.1

### C001-REQ-0447 — Page the output
- **Pattern:** event-driven
- **Statement:** WHEN a Grep call gives `offset` or `head_limit`, THE Grep tool SHALL skip the first `offset` output entries (0 when absent) and return at most `head_limit` of the entries that follow (all when absent).
- **Rationale:** RC-15 (`head_limit`, `offset`). An entry is a file path, a line or a per-file count, by output mode. The overall result size bound is C001-REQ-0321.
- **Stories:** C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0447.1

### C001-REQ-0448 — Report an offset past the last entry
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `offset` of a Grep call is greater than or equal to the number of output entries, THEN THE Grep tool SHALL return the notice `No entries at this offset` with the number of entries.
- **Rationale:** RC-15 (`No entries at this offset` hint).
- **Stories:** C001-US-0405
- **Priority:** Should
- **Acceptance:** C001-AC-0448.1

### C001-REQ-0449 — Skip gitignored files
- **Pattern:** ubiquitous
- **Statement:** THE Grep tool SHALL skip the files that `.gitignore` rules exclude.
- **Rationale:** RC-15 (skips gitignored files). The rules apply inside and outside a git repository (C001-ADR-006 item 3, recorded under Q-specrev-01, 20-plan questions-log Round 4; confirmed by the C001-T-003 probe, `docs/dependencies.md`).
- **Parity:** ripgrep applies `.gitignore` rules only inside a git repository by default; the Grep tool applies them outside a git repository too (C001-ADR-006).
- **Stories:** C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0449.1

### C001-REQ-0450 — Return the regex diagnostic for an invalid pattern
- **Pattern:** unwanted-behaviour
- **Statement:** IF the `pattern` of a Grep call is not a valid regular expression, THEN THE Grep tool SHALL return an error result that contains the regular-expression engine's diagnostic.
- **Rationale:** RC-15 (the diagnostic is returned on a rejected pattern).
- **Stories:** C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0450.1

### C001-REQ-0451 — Search without an external ripgrep
- **Pattern:** ubiquitous
- **Statement:** THE Grep tool SHALL complete its searches on a machine where no `rg` executable is installed.
- **Rationale:** C001-US-0405 value (no ripgrep install); C001-CON-01 (in-process runtime).
- **Stories:** C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0451.1

## Default tool set (C001-US-0404, C001-US-0405)

### C001-REQ-0452 — Offer Glob and Grep by default on every platform
- **Pattern:** ubiquitous
- **Statement:** THE runtime SHALL include the Glob tool and the Grep tool in the default tool set on Linux, macOS and Windows.
- **Rationale:** RC-14 (a native runtime can choose either design); NFR-D-07 (same behaviour on the three platforms); C001-US-0404 and C001-US-0405 value (portable discovery and search without spawning shell commands); RC-26 (`Read(...)` deny rules reach Glob and Grep results but not Bash subprocesses). The runtime embeds no `bfs` or `ugrep`, so the Claude Code design for macOS and Linux would depend on the platform's `find` and `grep`. Default-set selection itself is C001-US-0303.
- **Parity:** Claude Code 2.1.332 leaves Glob and Grep out of the default tool set on macOS, Linux and WSL and keeps them on Windows (RC-14, C001-R-003 Conflicting evidence); the TypeScript SDK lists both as core built-in tools (F-13). CHG-001 includes them on every platform.
- **Stories:** C001-US-0404, C001-US-0405
- **Priority:** Must
- **Acceptance:** C001-AC-0452.1
