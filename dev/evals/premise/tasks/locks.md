Codling runs git in the background while people use git themselves, and git's optional locks get in their way.

Make every git command that Codling itself runs have `GIT_OPTIONAL_LOCKS=0` in its environment, no matter which command or feature runs it. Nothing else about how Codling behaves should change. Git commands in tests and in `dev/` do not matter.
