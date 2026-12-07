- **`cd` to the project or /tmp is a known-safe step.** Auto mode no longer sends
  `cd /tmp/build && cargo test` or `cd src && git status` to the model classifier:
  `cd` goes wherever a path argument may, so it stays allowed into the project and
  `/tmp` and still asks for `~`, `$`, `..` and an outside directory.
