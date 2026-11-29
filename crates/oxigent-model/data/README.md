# Compiled model table

`model-table.json` is the release's model table (C001-IF-015, `model-table.schema.json`), compiled
into `oxigent-model` by `include_str!` (C001-T-010). It is validated against the schema in the
crate's tests (`tests/table.rs`).

- **Reviewed:** 2026-11-29, against Anthropic's pricing page (`/docs/en/about-claude/pricing`) and
  models overview (`/docs/en/models/overview`) of that date (C001-DOD-035 repeats the review on the
  release date). The schema allows no extra field, so the date is recorded here (defect D-002).
- **Models:** the generally available Claude models on those pages. Left out: retired models
  (Opus 4.1, Opus 4, Sonnet 4), the limited-availability Mythos models, and the older Opus 4.5 and
  Sonnet 4.5, which still pass through unchanged as model IDs (C001-REQ-0211).
- **Prices:** USD per million tokens; `cache_write_5m` is the 5-minute cache-write price; web search
  is USD 10 per 1 000 searches.
- **Known gaps (defect D-002 on C001-IF-015):** Claude Haiku 5.5 costs 0.50 / 2.50 USD (input /
  output) instead of 0.10 / 0.50 for prompts over 100 000 tokens, and the format has one price per
  model, so the table carries the base tier. The format cannot mark a model that rejects
  `thinking: disabled` (Opus 5.5, Sonnet 5.5, the Fable models; Opus 5 and Haiku 5.5 above effort
  `high`).
- **Thinking:** `adaptive` marks the models that offer adaptive thinking (C001-REQ-0217);
  `enabled` marks the models that still accept `{type: "enabled", budget_tokens}` (Opus 4.6,
  Sonnet 4.6, Haiku 4.5).
- **Prior read:** `required` for Opus 4.6, Sonnet 4.6 and Haiku 4.5 (RC-12: "Opus 4.6, Haiku 4.5 and
  older models"); `relaxed` for the later models.
