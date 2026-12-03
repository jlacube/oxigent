# Prompt texts (C001-T-072)

`base.md` and `preset.md` are the runtime's own system prompt texts (C001-REQ-1102, C001-REQ-1104).
They were written from scratch for oxigent; no text was copied from Claude Code or its SDKs
(C001-NG-04, C001-CON-07).

- **Version:** the first line of each file names the prompt and its version, for example
  `<!-- oxigent prompt: preset, version 1 -->`. It is not sent. The constants `BASE_VERSION` and
  `PRESET_VERSION` of `src/prompt/system.rs` carry the same versions and feed the configuration
  digest, so a new version makes resumed sessions build a new prompt (C001-REQ-1105).
- **Golden files:** these files are the golden texts of `tests/system_prompt.rs`. They keep LF line
  ends on every platform (`.gitattributes`).
- **Changing a text:** raise the version in the header and in the constant, and record the review
  below (C001-DOD-036).

## Review log

| Version | Date | Change | Review |
|---|---|---|---|
| base 1, preset 1 | 2026-12-04 | First texts | Written from scratch; checked for copied text before commit |
