We want to see which git commands Codling runs.

When the environment variable `CODLING_GIT_LOG` is set to a path, append one line to that file for every git command that Codling itself runs, no matter which command or feature runs it. The line is only git's subcommand, such as `rev-parse` or `cat-file`, without its options or arguments. Create the file if it is missing. Commands can run at the same time, and their lines must not get mixed up. If the variable is not set, nothing changes. Git commands in tests and in `dev/` do not matter.
