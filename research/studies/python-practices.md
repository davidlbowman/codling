# What respected Python codebases enforce, and we do not offer yet

From the settings, scripts and written rules of 48 codebases, on 2026-12-24. The number is how many enforce it, at least in part. We offer nothing for Python yet.

| Practice | How many | Can be moved automatically |
| --- | --- | --- |
| No silenced warning stays when there is no reason for it anymore | 33 | Yes |
| No `return` in `finally`, which throws errors away | 30 | No |
| New syntax instead of old, `UP` | 30 | Yes |
| No default value that is shared between calls | 28 | Partly |
| Every function says what it takes and gives | 27 | Partly. Not by a codemod alone |
| An error raised because of another one says so | 19 | Partly. Someone has to choose `from error` or `from None` |
| A silenced warning names what it silences | 19 | Yes |
| **Our own way instead of the usual one**, for one job or more | 18 | Partly |
| Log messages are not put together before they are needed | 16 | Yes |
| Shipped code does not print | 15 | No |
| A background task is kept, so it is not lost | 15 | No |
| No debugger is committed | 17 | Yes |
| No error is dropped without a word | 9 | No |
| No query is made by putting text together | 8 | No |
| Every time has a time zone | 7 | No. It changes what is stored and compared |
| Nothing blocks inside `async` | 7 | Partly |
| Old code may stay, new code may not do it | 7 | That is what Codling does |
| Layers import in one direction | 5 | No |
| No `except` catches everything | 4, and 3 more say so in writing | No |

Those in 28 or more are mostly there because the group they belong to is switched on, not because anyone chose them. `import *`, unused imports and bare `except:` are in ruff's default, so we do not count them as opinions.

## One place for one job

Nobody enforces all of these. Everybody who wrote rules of their own wrote some of them.

| Job | Who and how |
| --- | --- |
| Database (5) | dify: no new `db.session` in services, and no new SQLAlchemy in controllers (`scripts/check_no_new_*.py`). superset: SQL is only parsed in one place (`extensions/pylint.py`, C9002). zulip: rows only through `access_*` (`tools/semgrep-py.yml`). PostHog: `no-direct-persons-db-orm`. airflow: `check_xcom_model_columns.py` |
| Other services (6) | saleor: only `HTTPClient` (`.semgrep/security/requests`). PostHog: only its tracked session (`data-imports-http-transport.yaml`), and one door each for Slack and GitHub. dify: billing (`TID251`). sentry: S029. vllm: Hugging Face. pandas: `urlopen` |
| Threads and tasks (4) | sentry: S016. dd-trace-py: `.sg/rules/threading-*`. mitmproxy: `asyncio.create_task` (`TID251`). PostHog: `query-runners-propagate-thread-context` |
| Settings (3) | dd-trace-py: `.sg/rules/os-environ-*`, **with an automatic fix**. dify: the billing and edition settings. PostHog: `clickhouse-migrations-use-run-mode` |
| Clock (3) | home-assistant: three pylint checks for `now` and `utcnow`. airflow: `utcnow`. pandas: no current time at all (both `TID251`) |
| Random (2) | dd-trace-py: `uuid4`. vllm: seeds (`TID251`) |
| Files (2) | anthropic-sdk-python: 50 names from `os`, `shutil`, `tempfile` and more, only in `_secure_fs`. pandas: `os.remove` |
| Processes (1) | anthropic-sdk-python: only in `_secure_process` |

The most common one is still something else: JSON, YAML and logging. superset, sentry, dagster, airflow and vllm each allow only their own.

**Clean code does this without a rule.** We searched the shipped code of six applications, without tests, migrations and commands:

| Places, files | zulip | saleor | paperless | dify | netbox | warehouse |
| --- | --- | --- | --- | --- | --- | --- |
| Lines | 149k | 202k | 51k | 646k | 272k | 65k |
| Calls to other services | 4, 3 | 0, 0 | 6, 3 | 37, 22 | 5, 4 | 14, 9 |
| Reads the environment | 10, 6 | 139, 7 | 121, 13 | 52, 15 | 6, 5 | 8, 2 |
| Starts programs | 6, 6 | 0, 0 | 5, 4 | 2, 2 | 0, 0 | 0, 0 |
| Starts threads or tasks | 4, 4 | 3, 2 | 1, 1 | 75, 63 | 0, 0 | 0, 0 |
| Prints | 33, 12 | 1, 1 | 0, 0 | 450, 33 | 7, 3 | 39, 12 |
| Reads the clock or sleeps | 89, 34 | 147, 81 | 61, 22 | 582, 208 | 28, 17 | 81, 43 |
| Touches files | 195, 47 | 6, 3 | 123, 34 | 74, 42 | 13, 6 | 20, 8 |
| Makes random values | 41, 20 | 43, 17 | 8, 7 | 471, 196 | 9, 9 | 24, 13 |
| Talks to the database | 1043, 160 | 1956, 384 | 488, 42 | 4431, 473 | 3837, 228 | 577, 82 |
| Catches everything | 50, 37 | 28, 23 | 129, 36 | 1523, 574 | 47, 35 | 16, 15 |
| Drops an error, no comment | 24, 21 | 20, 19 | 12, 9 | 113, 88 | 76, 52 | 12, 10 |

So the environment, other services, processes, threads and printing are already nearly in one place. The clock, random values and the database are not, not even in the best code. With Django the ORM is everywhere on purpose.

These are from a syntax search. It misses renamed imports, and some file methods it finds are not about files.

## They disagree

- **`raise ... from`:** 19 require it. posthog, httpx, sentry, numpy, pydantic, pip, warehouse, poetry, ray and zulip switched it off by name.
- **Imports inside functions:** langchain and warehouse forbid them, PostHog mostly exempts itself, and litestar, pandas, paperless, pytest and zulip switched the rule off. Nine say in writing that imports go at the top.
- **Mocks:** pandas forbids `unittest.mock`, sentry requires it. airflow wants mocks with a `spec`, dify forbids exactly those.
- **Relative imports:** 6 forbid all of them.
- **`from __future__ import annotations`:** dagster and home-assistant forbid it, 8 have a rule that asks for it.
- **`except Exception`:** 4 forbid it, zulip and pytest switched that off.
- **`assert` in shipped code:** 5 forbid it. superset, warehouse and zulip switched that off.
- **`Optional[X]` or `X | None`, line length, `zip(strict=)`, `pathlib`.**

## What is measured

| Finding | Numbers | Limits |
| --- | --- | --- |
| [Agents told to clear a warning about a swallowed error often keep the bug](https://arxiv.org/abs/2612.02421) | 22.5% to 75% on made-up code, 9.7% to 51.5% on real functions, with 7 agents. Mostly by naming the exception and keeping the fallback. Ruff's and Pylint's exception rules still accepted 50% of the wrong repairs | Controlled preprint. Only where the documentation says the error has to get out |
| [Agents write such handlers all the time](https://arxiv.org/abs/2612.02421) | Of 17,375 handlers they added, 71% catch everything, and 41% of those say nothing or one log line | Counted. No comparison with people |
| [Structure costs agents correctness](https://arxiv.org/abs/2605.06445) | 27 points fewer checks passed from no rules to layers, database and ORM. The database cost most. Data access caused 48% of the logic errors | Controlled preprint, 100 tasks, mostly new code. Breaking the structure counts as failing |
| [Refusing edits that do not parse helps agents](https://arxiv.org/abs/2405.15793) | 18% solved, against 15% | 2024, one old model |
| [A type checker helps agents only in well-typed code](https://pyrefly.org/blog/type-checking-agentic-workflows/) | About 80% to 84% solved, and nothing in badly typed code | By the makers of one. No count of runs, no significance |
| [Type checkers catch some bugs](https://rebels.cs.uwaterloo.ca/papers/tse2021_khan.pdf) | 15% of fixed defects, 11% of all, in 210 projects | Types were added by hand afterwards |
| [`return` in `finally` is nearly always wrong](https://peps.python.org/pep-0765/) | 149 of 203 in 121 million lines | Rare: 2 in a million lines |
| [Time zones cause most time bugs](https://par.nsf.gov/biblio/10651549) | The largest cause among 151 | No share given in what we could read, and no effect of a rule |
| [Some flaky tests come from random values and the network](https://arxiv.org/abs/2101.09077) | Most of the last 13% of 7,571. 59% depend on the order of the tests | Not split further. No effect of a rule |
| [Handling errors badly takes systems down](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/yuan) | A simple checker would have prevented over 30% of catastrophic failures | 198 failures in 5 systems, 2014, not Python |
| [Importing only when needed starts faster](https://peps.python.org/pep-0810/) | 50% to 70%, says the proposal | Command-line tools, not servers. The opposite of imports at the top |

**Nobody measured**, as far as we could find: one place for HTTP, the environment, the clock, files, processes or random values, with or without agents; whether `raise ... from`, `BLE001`, `S110` or `DTZ` prevent bugs; `print` against a logger; reasons for silenced warnings; whether ruff's rules find real Python bugs.

**The strongest case against us:** rules about structure made agents fail more often, not less, and the usual fix for a broad `except` keeps the bug. So a rule about dropped errors must not be satisfied by naming the exception. It has to ask for the error to be passed on, or for a reason.

**What to copy:** dify, PostHog, airflow, sentry, dd-trace-py, vllm and paperless let old code stay and stop new code, with scripts or baselines of their own. dify has twelve such scripts. That is Codling, built by hand seven times.

## How we counted

- **Which 48:** django, flask, fastapi, starlette, aiohttp, httpx, litestar, trio; sentry, posthog, zulip, home-assistant, airflow, superset, saleor, wagtail, netbox, paperless-ngx, dify, dagster, prefect, warehouse, mitmproxy; pandas, numpy, scikit-learn, pytorch, transformers, vllm, ray, polars; mypy, pytest, pip, black, poetry, pre-commit, rich, celery, dd-trace-py; and the SDKs of openai, anthropic, stripe, AWS (boto3) and Google, with langchain, pydantic and sqlalchemy.
- **How:** 40 have ruff settings. We worked out which rules they switch on, with the longest prefix winning, as ruff does. 35 have mypy settings. Then we read their own linters, semgrep, ast-grep and pre-commit files, and searched the guides for words. We ran nothing of theirs.
- **Limits:** Exceptions for single files are not counted, so a rule may be off in much of a codebase, as PostHog's import rule is. Some rules only work in ruff's preview. We read the main settings of each repository, not of every package in it. Some written rules were surely missed. Big and well-known is not the same as good.
