- **Fewer prompts for git reads.** A git command with a global option such as
  `--no-pager` is no longer treated as unknown, and `git -C <dir>` now checks the
  target repository's hooks instead of the working directory's, so reading another
  checkout in auto mode no longer asks.
