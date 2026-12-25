# python-background

What `#?` means here, and how the marks were decided.

- Marked: the line that starts it. `#?`: making a thread, pool, scheduler or task group that is started or used on another line.
- `to_thread` and `run_in_executor` are marked even when awaited, because they start threads.
- `start_soon` and `create_task` of a group are marked. One can argue, because a group loses neither tasks nor errors.
- `multiprocessing.Process` is `#?`: neither a thread nor a task.

## The same for all nine standards about places

- Imports are not marked. Importing something does not do it yet. The line that calls it is marked.
- Giving such a function another name, or having it as the default of a parameter, is `#?`: it does nothing itself but hands the ability on.
- Calling a function of ours that does it is not marked. The line inside is.
- An expression over several lines is marked where it begins. If only an argument inside it goes against the sentence, that line is marked. `#<` ends the line where an expression begins if the call that matters is further down.

## How they were made

The author read none of the rules, but the CLAUDE.md of the project was in the context. It names the rules behind the Rust standards, so the samples are not fully blind. Every file compiles with Python 3.14. APIs of packages were checked with pyright against the packages of December 2026.
