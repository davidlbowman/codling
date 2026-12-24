#!/usr/bin/env python3
"""Shows what the development platform recorded, as text.

    python3 dev/evals/scores.py          scores for each version of Codling
    python3 dev/evals/scores.py trace    where the time of the last fix went
"""

import json
import os
import sys
import time
import urllib.parse
import urllib.request
from collections import defaultdict

GRAFANA = f"http://127.0.0.1:{os.environ.get('GRAFANA_PORT', '3400')}/api/datasources/proxy/uid"
DAYS = 29
MOST_EVENTS = 5000
VERSIONS_SHOWN = 12
SLOW = 1.0
"""Seconds a step must take to be shown in a trace."""


def get(path, **query):
    request = urllib.request.Request(
        f"{GRAFANA}/{path}?{urllib.parse.urlencode(query)}", headers={"Accept": "application/json"}
    )
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            return json.load(response)
    except OSError as problem:
        raise SystemExit(f"The platform does not answer ({problem}). Start it with `make up`.")


def events(name):
    """Facts of every event with this name, oldest first."""
    found = get(
        "loki/loki/api/v1/query_range",
        query=f'{{service_name="codling"}} |= "{name}"',
        start=int(time.time() - DAYS * 86400) * 10**9,
        limit=MOST_EVENTS,
    )["data"]["result"]
    if sum(len(stream["values"]) for stream in found) == MOST_EVENTS:
        print(f"Warning: only the newest {MOST_EVENTS} of {name} are included.")
    rows = [(int(at), stream["stream"]) for stream in found for at, _ in stream["values"]]
    return [facts for _, facts in sorted(rows, key=lambda row: row[0])]


def version(facts):
    parts = [facts.get("codling_commit"), facts.get("codling_experiment")]
    return " ".join(part for part in parts if part) or "unknown"


def group(rows, key):
    groups = defaultdict(list)
    for row in rows:
        groups[key(row)].append(row)
    return groups


def mean(rows, fact):
    values = [float(row[fact]) for row in rows if fact in row]
    return sum(values) / len(values) if values else float("nan")


def table(title, note, headers, rows):
    print(f"\n{title}\n{note}")
    if not rows:
        print("  nothing recorded yet")
        return
    print(f"  {'version':28}" + "".join(f"{header:>14}" for header in headers))
    for name, cells in rows[-VERSIONS_SHOWN:]:
        print(f"  {name:28}" + "".join(f"{cell:>14}" for cell in cells))


def newest(rows, *facts):
    """The last row for each combination, so that running twice counts once."""
    return list({tuple(row.get(fact) for fact in facts): row for row in rows}.values())


def ranking_scores():
    rows = []
    for name, group_rows in group(events("codling.eval.ranking"), version).items():
        latest = newest(group_rows, "codling_repo", "codling_ranking")
        by_ranking = group(latest, lambda row: row["codling_ranking"])
        codling = by_ranking["codling"]
        rows.append((name, [
            f"{mean(codling, 'codling_skill'):.1f}",
            f"{mean(by_ranking['longest'], 'codling_skill'):.1f}",
            f"{mean(codling, 'codling_catch'):.1f}",
            len(codling),
        ]))
    table("Ranking (make eval)", "  Higher is better. It has to beat `longest`.",
          ["skill", "longest", "catch", "repos"], rows)


def speed_scores():
    rows = []
    for name, group_rows in group(events("codling.eval.speed"), version).items():
        fastest = {}
        for row in group_rows:
            seconds = float(row["codling_seconds"])
            repo = row["codling_repo"]
            fastest[repo] = min(seconds, fastest.get(repo, seconds))
        rows.append((name, [f"{sum(fastest.values()):.2f}s", len(fastest)]))
    table("Speed (make eval)", "  Fastest scan of each repo, added up. Lower is better.",
          ["scan", "repos"], rows)


def agent_scores():
    rows = []
    by_arm = group(events("codling.eval.agent"), lambda row: (version(row), row["codling_arm"]))
    for (name, arm), group_rows in by_arm.items():
        passed = sum(row["codling_tests"] == "passed" for row in group_rows)
        rows.append((f"{name} {arm}", [
            f"{passed}/{len(group_rows)}",
            f"{mean(group_rows, 'codling_removed_share'):.0%}",
            f"${mean(group_rows, 'codling_agent_cost_usd'):.2f}",
            f"{mean(group_rows, 'codling_agent_seconds'):.0f}s",
        ]))
    table("Work orders (make eval-agent)", "  guided has to beat plain.",
          ["tests pass", "removed", "API value", "time"], rows)


def fix_scores():
    fixes = events("codling.fix")
    rows = []
    for name, group_rows in group(fixes, version).items():
        won = sum(row["codling_outcome"] == "won" for row in group_rows)
        rows.append((name, [
            f"{won}/{len(group_rows)}",
            f"${mean(group_rows, 'codling_agent_cost_usd'):.2f}",
            f"{mean(group_rows, 'codling_seconds'):.0f}s",
            f"{mean(group_rows, 'codling_agent_seconds'):.0f}s",
            f"{mean(group_rows, 'codling_debt_beaten'):.1f}",
        ]))
    table("Real fixes (make fix)", "  Averages for each fix.",
          ["won", "API value", "time", "agent", "debt beaten"], rows)
    for row in [row for row in fixes if row["codling_outcome"] != "won"][-5:]:
        print(f"    not won: {row['codling_outcome']}, {row['codling_repo']} "
              f"{row['codling_target']}, trace {row['trace_id']}")


def steer_scores():
    rows = []
    runs = events("codling.steer")
    for (name, mode), group_rows in group(runs, lambda r: (version(r), r["codling_mode"])).items():
        won = sum(row["codling_outcome"] == "won" for row in group_rows)
        rows.append((f"{name} {mode}", [
            f"{won}/{len(group_rows)}",
            f"{mean(group_rows, 'codling_agent_seconds'):.0f}s",
            f"{mean(group_rows, 'codling_agent_turns'):.0f}",
            f"{mean(group_rows, 'codling_agent_tokens_out'):.0f}",
            f"{mean(group_rows, 'codling_files_changed'):.0f}",
        ]))
    table("Steering (make lab DO=steer)", "  Averages for each run.",
          ["counted", "agent", "turns", "tokens", "files"], rows)
    for row in [row for row in runs if row["codling_outcome"] != "won"][-5:]:
        print(f"    did not count: {row['codling_outcome']}, {row['codling_repo']}, "
              f"trace {row['trace_id']}")


def spans_of(trace):
    for batch in trace.get("batches") or trace["trace"]["resourceSpans"]:
        for scope in batch.get("scopeSpans", []):
            yield from scope["spans"]


def label(span):
    facts = {fact["key"]: next(iter(fact["value"].values()), "")
             for fact in span.get("attributes", [])}
    details = [facts.get(key) for key in ("tool_name", "full_command", "file_path", "model")]
    return " ".join([span["name"], *(str(detail)[:70] for detail in details if detail)])


def seconds(span):
    return (int(span["endTimeUnixNano"]) - int(span["startTimeUnixNano"])) / 1e9


def show_trace(identifier):
    if identifier is None:
        runs = events("codling.steer") or events("codling.fix")
        if not runs:
            raise SystemExit("There are no runs yet. Run `make lab` or `make fix`.")
        identifier = runs[-1]["trace_id"]
    spans = list(spans_of(get(f"tempo/api/traces/{identifier}")))
    known = {span["spanId"] for span in spans}
    children = group(spans, lambda s: s.get("parentSpanId") if s.get("parentSpanId") in known else None)

    def show(parent, depth):
        for span in sorted(children[parent], key=lambda s: int(s["startTimeUnixNano"])):
            if seconds(span) >= SLOW or depth == 0:
                print(f"{seconds(span):8.1f}s  {'  ' * depth}{label(span)}")
            show(span["spanId"], depth + 1)

    print(f"Trace {identifier}, steps of at least {SLOW:.0f}s")
    show(None, 0)


def main():
    if sys.argv[1:2] == ["trace"]:
        show_trace(sys.argv[2] if len(sys.argv) > 2 else None)
        return
    ranking_scores()
    speed_scores()
    agent_scores()
    fix_scores()
    steer_scores()


if __name__ == "__main__":
    main()
