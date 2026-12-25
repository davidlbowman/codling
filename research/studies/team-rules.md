# Do written rules fail in codebases with many authors, and do enforced ones do better?

From the history of 24 public codebases with 124 to 2,931 authors in the last year, on 2026-12-24. We followed 33 written rules and 16 enforced ones, month by month, from six months before each began.

**Short answer.** Written rules work better than we thought, and then stop short. New places that go against one fall to about a third. For enforced rules they fall to about a twentieth. Only enforcement reliably made the old places go away. But outdated and contradicting rules, which we expected to be the big problem, are rare. And the teams that enforce something do it with linters and short scripts already.

| | Written only | Enforced | No rule at all |
| --- | --- | --- | --- |
| Rules compared (codebases) | 29 (16) | 15 (12) | 9 (9) |
| New places per 1,000 added lines, after ÷ before, median | **0.31** | **0.05** | 0.68 |
| Range of that median when codebases are drawn again | 0.17 to 0.60 | 0.02 to 0.11 | 0.33 to 2.09 |
| Share of commits with a new place, after ÷ before, median | 0.57 | 0.11 | 0.93 |
| Fell to half or less | 18 | 14 | 2 |
| Fell to a tenth or less | 4 | 11 | 0 |
| Did not fall | 2 | 0 | 3 |
| Still a new place in the last 3 months | 24 | 9 | |
| More places now than when the rule began | **16** | **1** | |
| The same number before anything happened (placebo) | 0.80 | 0.96 | 0.97 |

Only rules with 10 or more new places in the 6 months before are in this table. The placebo compares the last 3 months before the rule with the months before those. It shows that written rules often began when the problem was already shrinking.

- **Written and enforced differ** more than chance would give (0.8% by lines, 0.2% by commits, when the labels are shuffled between rules). These figures treat rules in one codebase as independent, which they are not quite.
- **Written and no rule at all** differ less surely: chance gives as much in 10% of shuffles. We have only 9 comparisons without a rule. So a part of the fall to a third is a trend that would have come anyway.
- **In the same codebase**, 9 have rules of both kinds. The enforced ones fell further in 7, not in next.js (one month of data) and supabase (its written rules nearly stopped the problem too).

## Written rules

They do not fail. They leak. The 29 rules let in 23,225 new places in about 6,200 commits, though litellm alone has 10,097 of them.

| Rule | Since | New per 1,000 added lines, before | After | After ÷ before | First 3 months | Last 3 months | New places after | Places then | Now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| supabase: `waitForTimeout` - never use | 2025-12-11 | 16.58 | 0.46 | 0.03 | 0.71 | 0.00 | 7 | 55 | 25 |
| next.js: Do NOT use `check()` - it is deprecated | 2026-01-07 | 0.50 | 0.03 | 0.06 | 0.02 | 0.05 | 15 | 1,184 | 677 |
| core: Do not add section or divider comments (e.g. `# --- XYZ Triggers ---`) | 2026-06-23 | 0.28 | 0.02 | 0.07 | 0.04 | 0.01 | 29 | 236 | 266 |
| supabase: avoid introducing new `useSendEventMutation` usage | 2026-03-18 | 0.16 | 0.01 | 0.09 | 0.05 | 0.00 | 4 | 82 | 0 |
| twenty: Named exports only | 2024-12-31 | 0.03 | 0.00 | 0.09 (few) | 0.00 | 0.00 | 7 | 8 | 6 |
| litellm: Do not introduce new imports from `@tremor/react` | 2026-04-13 | 1.55 | 0.17 | 0.11 | 0.17 | 0.17 | 1 | 244 | 0 |
| sentry: always use `pytest` instead of `unittest` | 2025-07-16 | 0.19 | 0.02 | 0.12 | 0.01 | 0.02 | 21 | 121 | 122 |
| zed: Never create files with `mod.rs` paths | 2025-04-21 | 1.61 | 0.19 | 0.12 (few) | 26.32 | 0.00 | 3 | 5 | 5 |
| airflow: Do not add `useMemo` or `useCallback` | 2026-04-06 | 5.83 | 0.74 | 0.13 | 0.57 | 1.07 | 35 | 15 | 39 |
| sentry: use Flex, Grid ... as opposed to styled components with `display: grid` | 2025-10-09 | 2.54 | 0.36 | 0.14 | 0.69 | 0.06 | 331 | 2,694 | 831 |
| twenty: Use type over interface | 2024-12-31 | 0.43 | 0.06 | 0.15 | 0.09 | 0.01 | 162 | 149 | 126 |
| twenty: AVOID JSDoc blocks - use short comments instead | 2025-09-08 | 0.25 | 0.04 | 0.17 | 0.12 | 0.00 | 90 | 227 | 21 |
| opencode: AVOID using `any` type | 2025-06-14 | 7.55 | 1.32 | 0.17 | 5.68 | 0.92 | 739 | 24 | 116 |
| aspire: Use `Directory.CreateTempSubdirectory()` instead of `Path.Combine(Path.GetTempPath(), ...)` | 2026-03-31 | 0.54 | 0.11 | 0.20 | 0.23 | 0.04 | 134 | 137 | 127 |
| opencode: AVOID `let` statements | 2025-06-16 | 16.93 | 3.54 | 0.21 | 10.91 | 3.93 | 1,985 | 39 | 829 |
| cal.com: Never use `as any` | 2025-12-08 | 0.14 | 0.03 | 0.23 | 0.04 | 0.00 | 6 | 67 | 35 |
| next.js: Avoid adding new `super::` imports | 2026-06-15 | 0.27 | 0.09 | 0.31 | 0.22 | 0.02 | 12 | 61 | 51 |
| opencode: AVOID `else` statements | 2025-06-14 | 2.97 | 0.97 | 0.33 | 2.53 | 0.78 | 546 | 13 | 166 |
| superset: NO `any` types | 2025-07-22 | 4.94 | 1.69 | 0.34 | 6.69 | 0.54 | 622 | 818 | 986 |
| aspire: Always use `is null` or `is not null` instead of `== null` or `!= null` | 2025-05-07 | 2.91 | 1.11 | 0.38 | 2.74 | 0.24 | 816 | 417 | 777 |
| n8n: NEVER use `any` type | 2025-08-14 | 0.21 | 0.11 | 0.51 | 0.19 | 0.02 | 305 | 1,037 | 1,140 |
| codex: Never use `#[serde(skip_serializing_if = "Option::is_none")]` for v2 API payload fields | 2026-02-03 | 5.81 | 3.46 | 0.60 | 3.52 | 7.22 | 112 | 18 | 118 |
| gutenberg: Avoid adding new APIs prefixed with `__experimental` or `__unstable` | 2026-05-27 | 0.19 | 0.11 | 0.61 | 0.12 | 0.11 | 54 | 273 | 255 |
| cal.com: Use `select` instead of `include` in Prisma queries | 2025-12-08 | 0.33 | 0.20 | 0.62 | 0.27 | 0.00 | 22 | 287 | 147 |
| sentry: NEVER directly call `Model.objects.create` | 2025-10-01 | 5.70 | 4.15 | 0.73 | 8.98 | 2.23 | 3,233 | 5,130 | 6,053 |
| litellm: Avoid imports within methods | 2026-02-06 | 12.04 | 8.83 | 0.73 | 9.03 | 8.68 | 10,097 | 3,737 | 10,866 |
| zed: Never silently discard errors with `let _ =` | 2025-06-04 | 0.05 | 0.04 | 0.74 | 0.04 | 0.01 | 73 | 57 | 59 |
| posthog: Don't use `useState` or `useEffect` to store local state | 2025-02-25 | 2.62 | 1.94 | 0.74 | 2.21 | 1.28 | 2,778 | 712 | 1,985 |
| airflow: Do not use `caplog` in tests, later: do not assert on raw log text | 2026-04-15 | 0.66 | 0.53 | 0.81 | 0.33 | 0.57 | 297 | 343 | 573 |
| n8n: Don't use `ApplicationError` class in CLI and nodes | 2025-08-14 | 0.06 | 0.06 | 1.07 (few) | 0.20 | 0.00 | 15 | 70 | 0 |
| next.js: Use `retry()` ... instead of `setTimeout` for waiting | 2026-01-07 | 0.49 | 0.64 | 1.31 | 1.18 | 0.14 | 175 | 410 | 224 |
| litellm: Do not write raw SQL for proxy DB operations | 2026-03-03 | 0.17 | 1.10 | 6.37 | 0.63 | 1.06 | 524 | 85 | 286 |
| superset: Do NOT import `Optional` from typing | 2025-10-31 | - | 0.04 | - | 0.00 | 0.00 | 4 | 0 | 5 |

"Few" means too few before the rule to compare, so it is not in the medians.

- **Often best where the rule bans one name.** `waitForTimeout`, `check()`, `useSendEventMutation`: nearly gone without any check.
- **Worst where the banned thing is the easy one.** Imports inside functions in litellm: 29% of commits still add one, 26% before. `Model.objects.create` in sentry's tests: 3,233 new ones since a rule that says NEVER. Raw SQL in litellm went up sixfold, perhaps because the work moved there.
- **They do not fade much.** The last 3 months are below the first 3 in 23 of 29. Rules got better with time, or the code moved on.
- **Strict words made no visible difference.** With "never", "always" and the like: 0.34. Without: 0.26.
- **Old code stays.** In 16 of 29 there are more places now than when the rule was written.

## Enforced rules

| Rule | Since | New per 1,000 added lines, before | After | After ÷ before | First 3 months | Last 3 months | New places after | Places then | Now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| dify: Deprecated: use ... instead, for old select, tooltip, dialog and modal (old places listed) | 2026-03-03 | 0.53 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 383 | 0 |
| core: `from __future__ import annotations` is banned | 2026-05-05 | 3.82 | 0.00 | 0.00 | 0.00 | 0.00 | 0 | 1 | 0 |
| n8n: Do not import `ApplicationError` (own eslint rule) | 2026-06-30 | 0.02 | 0.00 | 0.00 (few) | 0.00 | 0.00 | 0 | 83 | 0 |
| twenty: Relative parent imports are not allowed. Use @/ alias | 2025-12-23 | 2.73 | 0.01 | 0.00 | 0.00 | 0.00 | 7 | 897 | 6 |
| grafana: Direct usage of localStorage is not allowed (old places listed) | 2025-05-07 | 0.18 | 0.00 | 0.01 | 0.00 | 0.00 | 1 | 45 | 3 |
| codex: When using format! and you can inline variables into {}, always do that (written 08-11, clippy denies 08-28) | 2025-08-28 | 0.55 | 0.01 | 0.03 | 0.14 | 0.00 | 57 | 4 | 6 |
| vscode: no-explicit-any, with a list of old files | 2025-10-03 | 2.04 | 0.08 | 0.04 | 0.41 | 0.03 | 149 | 3,293 | 1,677 |
| dify: no-new-getattr net-new getattr() in added code (script, only new code) | 2026-07-02 | 1.24 | 0.05 | 0.04 | 0.11 | 0.02 | 26 | 313 | 183 |
| posthog: Use parseJSON instead of JSON.parse | 2025-03-17 | 0.80 | 0.04 | 0.05 | 0.00 | 0.03 | 15 | 50 | 16 |
| litellm: Do not introduce new imports from `@tremor/react` (written 04-13, error with old places listed 06-06) | 2026-06-06 | 0.65 | 0.04 | 0.06 | 0.06 | 0.00 | 21 | 232 | 0 |
| dify: 'ts/no-explicit-any': 'error', with old places listed | 2026-01-17 | 6.77 | 0.64 | 0.09 | 1.29 | 0.13 | 405 | 1,710 | 561 |
| airflow: check-no-new-airflow-exceptions (old places counted per file) | 2026-04-09 | 2.03 | 0.19 | 0.09 | 0.13 | 0.18 | 49 | 1,601 | 1,500 |
| supabase: no-explicit-any may only go down (ratchet) | 2025-12-02 | 3.59 | 0.44 | 0.12 | 0.45 | 0.21 | 161 | 1,229 | 619 |
| dify: no new SQLAlchemy in controllers (script, only new code) | 2026-07-10 | 3.47 | 0.76 | 0.22 | 0.86 | 0.50 | 54 | 98 | 52 |
| cal.com: lib package should not import from features | 2025-10-13 | 1.91 | 0.52 | 0.27 | 0.41 | 0.00 | 5 | 91 | 3 |
| next.js: @next/internal/no-as-any: error (old places marked) | 2026-11-16 | 0.66 | 0.36 | 0.55 | 0.36 | 0.36 | 7 | 355 | 347 |

- **At least 10 of 16 began with old code still in place**, listed, counted or marked, and only new code was stopped. All 10 then shrank, though we found no deadline: `any` in dify 1,710 to 561, in vscode 3,293 to 1,677, in supabase 1,229 to 619. In airflow it hardly moved: 1,601 to 1,500.
- **They leak too.** Some of what is new has a written exception: 2 of 4 `getattr` we read in dify. Some is moved code.
- **The same mistake both ways.** `any` when written: 0.17 in opencode, 0.23 in cal.com, 0.34 in superset, 0.51 in n8n. With a ratchet: 0.04 in vscode, 0.09 in dify, 0.12 in supabase.
- **From written to enforced.** litellm's ban on `@tremor/react` had already fallen to 0.11 in the 6 weeks when it was only written. The check then let in 21 more places while the move was finished, and none in the last 3 months. In n8n, `ApplicationError` went on for 10 months as a written rule (15 new places) and there were none after the check. Both are small.
- **Enforcement is changed as well.** litellm replaced its budget files with a comparison against the main branch in October. PostHog took out a rule about its persons database after the move was done. dify's `check_no_new_*` scripts grew from 2 to about 12 in half a year. That is the strongest sign of demand we found, and also a sign that a team can write them itself.

## No rule at all

| Rule | Since | New per 1,000 added lines, before | After | After ÷ before | First 3 months | Last 3 months | New places after | Places then | Now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| sentry: any | 2025-09-01 | 2.65 | 0.79 | 0.30 | 0.96 | 0.40 | 850 | 2,235 | 1,185 |
| gutenberg: any | 2025-09-01 | 2.02 | 0.66 | 0.33 | 2.61 | 0.09 | 405 | 166 | 421 |
| dify: inline import | 2026-02-06 | 4.20 | 2.23 | 0.53 | 2.55 | 2.57 | 1,556 | 601 | 1,359 |
| mattermost: any | 2025-09-01 | 1.69 | 1.12 | 0.66 | 2.59 | 0.33 | 195 | 633 | 731 |
| superset: inline import | 2026-02-06 | 9.80 | 6.69 | 0.68 | 8.53 | 5.60 | 2,077 | 753 | 2,559 |
| codex: let _ = send | 2026-02-06 | 0.52 | 0.42 | 0.82 | 0.34 | 0.48 | 1,475 | 158 | 1,197 |
| vllm: inline import | 2026-02-06 | 4.13 | 4.65 | 1.13 | 4.35 | 4.85 | 7,540 | 1,421 | 7,132 |
| n8n: interface | 2025-09-01 | 1.46 | 3.06 | 2.09 | 1.30 | 2.88 | 6,537 | 1,207 | 6,679 |
| posthog: any | 2025-09-01 | 4.11 | 8.97 | 2.18 | 23.46 | 3.47 | 10,998 | 1,465 | 7,231 |


The date is that of a similar rule elsewhere. `any` fell to a third in sentry and gutenberg without a rule that we found, as much as with a written one.

## Agents

Commits that say an agent helped add slightly fewer such places per line than others: 0.79 times as many for written rules (fewer in 18 of 24), 0.26 for enforced ones (8 of 10), 0.85 without a rule (5 of 9). They add more lines, so more of their commits have one (4.9% against 4.0%). So there is **no sign that agents ignore written rules more than people do**, and none that they follow them well. elasticsearch, twenty, airflow, litellm and next.js forbid such notes in commits, so many agents are counted as people.

## The files

| Codebase | People, last year | Files | Lines | Changes to them | People who changed them | Names that do not exist | Commits marked as made with an agent |
| --- | --- | --- | --- | --- | --- | --- | --- |
| PostHog/posthog | 334 | 99 | 11,274 | 1,466 | 103 | 69 of 4,374 (1.6%) | 24% |
| microsoft/vscode | 411 | 46 | 5,441 | 454 | 57 | 51 of 1,369 (3.7%) | 49% |
| BerriAI/litellm | 490 | 142 | 4,012 | 383 | 30 | 32 of 2,072 (1.5%) | 41% |
| n8n-io/n8n | 454 | 32 | 2,173 | 354 | 68 | 6 of 407 (1.5%) | 38% |
| DataDog/datadog-agent | 436 | 47 | 9,013 | 341 | 70 | 52 of 1,271 (4.1%) | 9% |
| grafana/grafana | 624 | 17 | 2,518 | 203 | 43 | 27 of 570 (4.7%) | 14% |
| sst/opencode | 708 | 18 | 889 | 170 | 21 | 20 of 392 (5.1%) | 2% |
| getsentry/sentry | 283 | 8 | 711 | 138 | 35 | 6 of 182 (3.3%) | 20% |
| langgenius/dify | 693 | 13 | 692 | 137 | 25 | 6 of 188 (3.2%) | 7% |
| apache/airflow | 1,059 | 18 | 1,995 | 126 | 30 | 13 of 287 (4.5%) | 9% |
| vercel/next.js | 252 | 11 | 825 | 83 | 22 | 6 of 124 (4.8%) | 6% |
| dotnet/aspire | 171 | 17 | 2,574 | 73 | 18 | 11 of 167 (6.6%) | 68% |
| elastic/elasticsearch | 416 | 18 | 1,249 | 65 | 33 | 12 of 444 (2.7%) | 1% |
| vllm-project/vllm | 2,931 | 12 | 1,083 | 61 | 31 | 2 of 284 (0.7%) | 32% |
| twentyhq/twenty | 289 | 22 | 1,581 | 54 | 16 | 0 of 268 (0.0%) | 14% |
| supabase/supabase | 592 | 5 | 386 | 47 | 16 | 3 of 128 (2.3%) | 12% |
| home-assistant/core | 1,889 | 3 | 115 | 43 | 20 | 0 of 17 (0.0%) | 24% |
| apache/superset | 628 | 4 | 1,923 | 41 | 13 | 1 of 138 (0.7%) | 38% |
| WordPress/gutenberg | 386 | 7 | 188 | 40 | 13 | 2 of 59 (3.4%) | 9% |
| mattermost/mattermost | 124 | 10 | 814 | 36 | 12 | 4 of 117 (3.4%) | 52% |
| ray-project/ray | 516 | 34 | 1,054 | 34 | 11 | 0 of 161 (0.0%) | 31% |
| calcom/cal.com | 173 | 5 | 4,786 | 20 | 6 | 17 of 56 (30.4%) | 43% |
| openai/codex | 539 | 5 | 107 | 20 | 6 | 0 of 5 (0.0%) | 4% |
| zed-industries/zed | 1,196 | 3 | 407 | 11 | 7 | 6 of 42 (14.3%) | 3% |

Links from one file to another are left out. litellm has many short files, one per part. cal.com's lines are mostly a copied guide, and so are its missing names.

**They are looked after.** Most change every week or month. In 15 of 24, one person makes less than a third of the changes. In the others it is one owner, up to 55%.

**Outdated: rare.** Of 13,122 paths, commands, names and packages they mention, 346 (2.6%) do not exist. We read 45 of those: only a quarter to a third are really outdated. The others are examples, build output, names from other projects, or sentences like "there is no `X`". So **about 1 in 100**. Of the paths they name, 1.2% to 3.9% had been deleted at the end of any month since July 2025, and 28 of the 49 were fixed within two months. Real ones: `tests/mcp_tests/` in litellm, `AI_CUSTOMIZATION_STORAGE_ID` in vscode, `stackDiscoveryEntryOverhead` in grafana.

This only finds names that are gone. A rule that describes how things were done last year, with names that still exist, is not found.

**Contradicting: rare, and we cannot count them well.** We listed every name that one rule forbids and another recommends (64) and read them. Three are real:

- PostHog: "[Never use `flox activate` in interactive sessions (it hangs if you try)](https://github.com/PostHog/posthog/blob/91bf421c3992a75773e7b2a5194978f76b57fa22/AGENTS.md#L32)" against "[you must activate the dev environment with `flox activate`](https://github.com/PostHog/posthog/blob/91bf421c3992a75773e7b2a5194978f76b57fa22/.cursor/rules/django-python.mdc#L89)".
- PostHog: "[Don't use `useState` or `useEffect` to store local state ... change it to a `logic`](https://github.com/PostHog/posthog/blob/91bf421c3992a75773e7b2a5194978f76b57fa22/.cursor/rules/react-typescript.mdc#L24)", for everything in `products/`, against "[View state lives in `@posthog/ui` with `zustand`](https://github.com/PostHog/posthog/blob/91bf421c3992a75773e7b2a5194978f76b57fa22/products/desktop/AGENTS.md#L51)".
- opencode: "[Avoid using the `any` type](https://github.com/sst/opencode/blob/b1bb6ba41f926619750a446c864d70b92dbdc26c/AGENTS.md#L67)" against "[Use `any` at this internal boundary](https://github.com/sst/opencode/blob/b1bb6ba41f926619750a446c864d70b92dbdc26c/packages/core/src/tool/AGENTS.md#L8)". This one is an exception on purpose.

**Rules that change their mind** are more common. twenty asked for "JSDoc for public APIs" until September 2025, then for "NOT JSDoc blocks". litellm wrote "Always use `antd`" in April 2026, its linter said "antd is being phased out" in July, and that line was gone in August.

## How much of it can be checked

Of 3,775 lines that look like a rule we drew 4 per codebase and read all 96. About 14 could be checked exactly from the code, and 2 of those already are. About 6 more could be in part. **The other 8 in 10 are about judgment, process, or explain how something works.** They were read once, by the agent that wrote this, so take it as roughly 1 in 7.

## What this shows

**For a tool like Codling**
- Enforcement leaves about a sixth of the new places that a written rule does, in most codebases and for the same mistake.
- Old places shrink when they are counted and new ones are stopped. When it is only written, they grow in half the cases.
- Teams build this by hand: dify, airflow, supabase, vscode, grafana, litellm.

**Against it**
- A written rule costs one line and already does most of the work.
- Existing linters, sometimes with a rule of their own, or a short script did all 16. Nothing here shows that they needed another tool, nor that Codling would do as well. We measured enforcement, not Codling.
- What a team would come to us for, outdated and contradicting files, is hardly there. Most rules cannot be checked at all.
- We counted places, not harm. Nothing here says that a codebase with fewer of them has fewer bugs or is cheaper to change.

## What it cannot show

- **Nobody drew lots.** Teams enforce what is easy to check and what they care about. A rule that many still broke may never have become a check. This makes enforcement look better.
- **A rule is written when a problem is at its worst or already ending.** Both make the fall after it look larger. The placebo shows some of this (0.80).
- **Enforced rules often come with a cleanup in the same week**, and with someone who cares.
- **A check that blocks merging makes its own count low.** That it works is no surprise. How much is left, and that old code shrinks, is what we learned.
- **Added lines are a rough measure.** Generated code and large moves change it. By commits the difference is the same way.
- **Patterns, not types.** The counts come from regular expressions.
- **Open source is not a company.** These have public review, and they are the ones that keep such files with care. Private codebases may be worse. We cannot see them.
- **Few rules.** One to four per codebase, chosen by hand because they could be counted. Some have less than 6 months after the start.

## How we counted

Each commit on the main branch is compared with the one before it. A place that only moved within a commit is not new. The month in which a rule began is left out. Before means the 6 months before it, after means all months since. "Written" means that we found no linter setting or script for it.

**Checks.** For each rule, the sum of what came and went equals a fresh count of today's code, except for one that is off by 3 of 573 and the vllm comparison, off by 4 of 7,132. We read 4 new places per rule, about 185: nearly all are real. The worst are next.js `check()` (2 of 4 are another function with that name), gutenberg (3 of 4 are old names kept or moved) and aspire's temporary paths (3 of 4 never create anything).

**Changed after the first count**, so nobody has to trust us. The first list of rules was fixed before counting (49 rules). We then dropped two, because a linter already enforced them (airflow's `assert`, PostHog's persons), left a copied library out of n8n, moved litellm's imports from enforced to written because no check covers them, split two rules that were first written and later enforced, and added the comparisons without a rule. One of these was dropped, because n8n turned out to have that rule. None of it changes the direction.

## To repeat it

The scripts, the rules with their patterns and the results are not in this repo yet. They are in `~/.cache/codling-new/teams` on the computer that ran this, and the clones they need take 7 GB.
