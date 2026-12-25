Add a command `codling dirty [PATH]` that prints the files that differ from the last commit: changed, staged, deleted and new ones, but not files that git ignores.

Print one path per line and nothing else, sorted by path, each only once. Only files inside PATH count, and paths are relative to it. PATH is the current directory if left out, as with the other commands. Print names exactly as they are, also with spaces or letters such as é. With no such files, print nothing and succeed. Outside a git repo, fail with an error.
