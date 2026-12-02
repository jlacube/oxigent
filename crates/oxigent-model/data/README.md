# Compiled model table

`model-table.json` is the release's model table (C001-IF-015, `model-table.schema.json`), compiled
into `oxigent-model` by `include_str!` (C001-T-010). It is validated against the schema in the
crate's tests (`tests/table.rs`).

- **Reviewed:** the table's top-level `reviewed` field holds the date of the last check against
  Anthropic's pricing page (`/docs/en/about-claude/pricing`), models overview
  (`/docs/en/models/overview`) and thinking support table
  (`/docs/en/build-with-claude/thinking-troubleshooting`) (C001-DOD-035 repeats the review on the
  release date; field added by Q-modeltable-01, defect D-002).
- **Models:** the generally available Claude models on those pages. Left out: retired models
  (Opus 4.1, Opus 4, Sonnet 4), the limited-availability Mythos models, and the older Opus 4.5 and
  Sonnet 4.5, which still pass through unchanged as model IDs (C001-REQ-0211).
- **Prices:** USD per million tokens; `cache_write_5m` is the 5-minute cache-write price; web search
  is USD 10 per 1 000 searches.
- **Price tiers:** `price_tiers` holds the prompt-length tiers. Claude Haiku 5.5 costs 0.50 / 2.50
  USD (input / output) instead of 0.10 / 0.50 for prompts over 100 000 tokens. The format keeps the
  base cache prices in a tier, although the pricing page also raises Haiku 5.5's cache prices above
  100 000 tokens (0.05 read, 0.625 5-minute write).
- **Thinking:** `adaptive` marks the models that offer adaptive thinking (C001-REQ-0217);
  `enabled` marks the models that still accept `{type: "enabled", budget_tokens}` (Opus 4.6,
  Sonnet 4.6, Haiku 4.5); `disabled` is `rejected` for the Fable models, Opus 5.5 and Sonnet 5.5
  and `up_to_effort_high` for Opus 5 and Haiku 5.5, `accepted` for Sonnet 5, and absent (which
  also means accepted) for the others.
- **Prior read:** `required` for Opus 4.6, Sonnet 4.6 and Haiku 4.5 (RC-12: "Opus 4.6, Haiku 4.5 and
  older models"); `relaxed` for the later models.
