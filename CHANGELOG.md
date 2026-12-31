# Changelog

## Unreleased

## v0.1.31 (December 31, 2026)

- **Attachments:** mentioning a PDF with `@path` now attaches its extracted text, the same extraction `Read` uses, instead of failing with "stream did not contain valid UTF-8". Other non-text files now say plainly that they aren't UTF-8 text.
- **Command Code provider.** The built-in `commandcode` provider speaks Command Code's Provider API at `https://api.commandcode.ai/provider/v1` with a `CMD_API_KEY` (or `chanto login commandcode`) and sends the per-conversation `CommandCode-Session-Id` header the API requires. Zero data retention is opt-in with `zdr = true` in the config or `CMD_ZDR=1` in the environment, which sends `x-cmd-zdr: 1`. GOAT, Pro, Max and Team plans include API access; the Go plan works only in Command Code.
- **Custom provider headers.** A `[providers.<name>]` section takes a `headers` table of extra HTTP headers sent with every model request to that provider, so an API that needs a header Chanto doesn't send itself can be used without native support. A custom header replaces Chanto's own of the same name.
- **Vercel Token Pass.** The built-in `vercel` provider accepts a standard AI Gateway key (`AI_GATEWAY_API_KEY`), a Token Pass-scoped key (`TOKEN_PASS_API_KEY`) or a Vercel OIDC token (`VERCEL_OIDC_TOKEN`, re-read on every request), so Token Pass's featured models work as `vercel/<model-id>` such as `vercel/zai/glm-5.3`.
- **Custom provider wizard.** `chanto setup` offers a Custom provider choice that asks for a name, the API kind (`openai`, `anthropic` or `openai-responses`), the endpoint base URL, an optional API key and extra headers, and a default model, then writes the `[providers.<name>]` section and selects `<name>/<model>` as the default.
- **Auto mode: read-only GitHub polling no longer prompts to leave the sandbox.** `gh pr view|checks|status|…` and the other read-only `gh` polling commands now run outside the sandbox without asking when that is the only way to reach the login (the macOS keychain or `~/.config/gh/hosts.yml`), as they already did inside it. Other sandbox escapes, and `gh` commands that write or print a token, still ask.

## v0.1.30 (December 20, 2026)

- **Security:** Shell commands whose heredoc body names a protected secret file now need approval again, just like commands on the command line. Upgrade.
- **Auto mode:** read-only `sed -n` line-range prints and git plumbing (`merge-base`, `rev-list`, `cat-file`, `for-each-ref`, `show-ref`, `ls-tree`, `diff-tree` and similar) no longer reach the model classifier.
- **Artifacts:** a new `Artifact` tool lets the model show you a self-contained HTML page — a chart, a diagram, a report or a small interactive app — in the web UI's preview pane, and in a run's viewer. The page renders in a sandboxed frame with no network access, so it carries its CSS, scripts and data inline.
- **Auto mode:** fewer prompts. An action the classifier already allowed for the current prompt is not sent to it again (the same `cargo test` twice no longer costs two classifier calls or risks flipping into a prompt); "Always allow" on an edit prompt in auto or accept-edits mode now remembers that path for the session instead of doing nothing; and the permission dialog shows its keys under the options while the highlight moves to "No" when you type a reason.
- **Status line:** the session cost reads `$0.0271+` rather than `$0.0271?` when some calls had no known price, so it says "at least this much" instead of asking a question. A spend-guard marker now names the command that explains it (`$ context · /cost`), and `mcp 0/2` stays out of the footer while no server is up and none needs anything, since no MCP tool can work in that state.
- **The model's meter:** on a new prompt, once half the context window is in use (or four fifths of a set spend budget is gone), the model is told how much of both is left, in the same `<system-reminder>` the rest of the per-turn context uses. It can then summarise to a file or finish up instead of being compacted without warning. Below those thresholds nothing is added.
- **Shortcuts overlay:** `?` now ends with a legend of the status line's symbols — what `⎇`, `$0.0271+`, `$ context · /cost`, `5% ctx`, `mcp 1/2`, `↻ next 14:05`, `⚠ 5h 10% left`, `awake` and `⧗ queued:` mean — and its descriptions wrap under the key instead of being cut at the panel's edge (on a narrow terminal the description moves below the key).
- **Status line:** at a narrow width the spinner's detail (`1m 5s · esc to interrupt · ctrl+enter sends now`) no longer ends in half a word. Whole parts drop instead, keeping the way out (`1m 5s · esc`), and the elapsed time is shortened only after that.
- **Prompt:** while a turn runs, the empty prompt says `Type a message…` and nothing more. The keys it used to repeat (`ctrl+enter sends now`, `enter waits for its next step`) are on the status line directly above it and in `?`.
- **TUI fixes:** `/rewind` (and `esc esc`) after `/clear` in the TUI now restores the conversation you cleared instead of opening an empty picker; the `?` shortcuts overlay scrolls with ↑/↓ and pgup/pgdn and shows "rows a–b of n" instead of cutting the list; search pickers say "type to search" rather than claiming 1–9 picks options; and the key hint under a permission or question dialog uses a short form on narrow terminals instead of being clipped mid-word.
- **Print mode:** `-p --verbose` prints a failed turn's error to stderr instead of exiting 1 silently; cancelling setup exits 130 instead of 0; a model whose provider has no credentials names the login it needs (`chanto login groq`) instead of falling back to the local server at `localhost:11434`.
- **`--plain`:** permission prompts wrap the command or diff instead of truncating it at 100 columns.
- **Interrupting and modes:** Ctrl+C stops a running turn even when there is a draft in the prompt (the draft stays); interrupting says when queued messages were dropped; the busy line names what `esc` does right now (`esc to latest` when scrolled up, `esc to main` in a subagent view); a message typed mid-turn says it reaches the model at its next step; and the `?` overlay explains what each permission mode does.
- **Tool summaries:** a saved memory's summary is readable again. It dimmed itself twice, reading at about a third of the contrast of the tools around it.

## v0.1.29 (December 7, 2026)

- **`chanto providers` lists your own providers.** Providers defined under
  `[providers.*]` in `config.toml` now appear with their kind and endpoint, so a model
  like `fast/…` no longer looks unknown. A model whose prefix is not a configured
  provider now says so, and points at `[providers.<id>]` plus a restart, instead of
  suggesting `ollama pull`.
- **`cd` to the project or /tmp is a known-safe step.** Auto mode no longer sends
  `cd /tmp/build && cargo test` or `cd src && git status` to the model classifier:
  `cd` goes wherever a path argument may, so it stays allowed into the project and
  `/tmp` and still asks for `~`, `$`, `..` and an outside directory.
- **Heredoc bodies are data.** A command like `python3 - <<'EOF'` that only
  *mentions* `.env` in the text it feeds to a program no longer counts as reading
  it, so auto mode stops asking about a heredoc that names a secret file without
  opening one. The command line a heredoc is attached to is still checked.
- **Fewer prompts for git reads.** A git command with a global option such as
  `--no-pager` is no longer treated as unknown, and `git -C <dir>` now checks the
  target repository's hooks instead of the working directory's, so reading another
  checkout in auto mode no longer asks.
- **A silent provider no longer hangs the turn.** Hosted providers get a 120 s
  response-header timeout, and a stream that sends headers and then nothing fails with a
  first-byte timeout instead of waiting forever. A 429 whose body names a usage limit,
  quota or budget is reported as an exhausted plan limit, with when it resets, instead
  of being retried four times.

## v0.1.28 (November 24, 2026)

- **The installer makes `chanto` runnable.** When the install prefix (default
  `~/.local`) is not already on `PATH`, `install.sh` now adds one guarded line to the
  shell's rc file (`~/.zshrc`, `~/.bashrc` or `~/.bash_profile`, or the fish config)
  instead of only printing a hint. It is idempotent, and `CHANTO_NO_MODIFY_PATH=1`
  leaves the file untouched.

## v0.1.27 (November 24, 2026)

- **Readable secondary text.** The default dark and light themes raise the contrast of
  tool-result lines, the footer and hints such as "(ctrl+o to expand)": `dim` goes from
  #808080 to #a0a0a0 on dark and to #5f5f5f on light, and `faint` from #5a5a5a to #7d7d7d
  on dark and from #969696 to #767676 on light.
- **Leaner context.** Two new tools keep bulk work out of the prompt: `Index`
  returns a tree-sitter skeleton of a file (imports, type definitions and function
  signatures with line ranges) for Rust, Python, JavaScript, TypeScript and Go, with a
  regex outline for other languages, and `Exec` runs a short Python script in which
  `read`, `glob` and `grep` are functions, so only what the script prints enters the
  context. `Exec` is only offered when `python3` (or `python`) is on `PATH`.
- **Rare tools behind `ToolSearch`.** Browser, Computer, ChantoCloud, Monitor,
  NotebookEdit, RepoMap and SemanticSearch can be deferred from the prompt and loaded
  on demand with `optimize.defer_tools`.

## v0.1.26 (November 23, 2026)

- **The send-now hint works on every terminal.** The status line and prompt now show `ctrl+x ctrl+s` (or `ctrl+x enter` to queue), since macOS Terminal.app can't report `ctrl+enter`; it still works where the terminal sends it. `esc` still interrupts.
- **Security:** Background-run and webhook-trigger requests are parsed into typed, size-limited structs with unknown fields refused, so a malformed or oversized body can't make the daemon deserialize an arbitrary document.
- **Cloud runners as a service.** `chanto runner connect --register-only` registers a machine and saves its runner token without taking a job, so a launchd agent or systemd unit can start the runner without the registration token on every restart. `scripts/runner-service.sh` installs that service on macOS and Linux.
- **Security:** `cookie` is updated to 0.18.3, which takes private-cookie nonces from the operating system's random generator instead of the thread-local one, so a process that forks can't reuse them (RUSTSEC-2026-0594). The desktop app never forks, so no released build was exposed.
- **Setup after logging in to opencode-go.** `chanto login opencode-go` followed by `chanto setup` now offers the plan with its default model, instead of failing with "candidate has no model". A provider whose default isn't known lists its own models and asks which one to use, rather than disappearing from the picker.
- **Requests that change what a test checks.** Asking Chanto to change behaviour an existing test pins (a new error message, a different return value) no longer ends with it undoing the fix. Updating that test's expectation now gets a single note asking it to say why the old one no longer holds, instead of a demand to restore the test and a refusal to finish, and a test pinning text your request quotes may change freely. Deleting, skipping or loosening a test is still sent back.

## v0.1.25 (November 22, 2026)

- **OpenCode Go.** `/models` now lists the Go plan's models: its list endpoint answers in OpenAI's `data` shape, which Chanto read as empty.
- **Security:** `url` is updated to 2.5.9, which fixes a stack overflow in `Url::origin()` on nested `blob:` URLs (RUSTSEC-2026-0592). Upgrade.

## v0.1.24 (November 21, 2026)

- **Security:** A sandboxed command that changes a file which runs code outside the sandbox (`.git/hooks`, `.git/config`, agent or editor settings) has the change undone even when the command times out and keeps running in the background, and Windows now guards the same files. Upgrade.
- **OpenCode Zen is now `opencode-zen`.** The built-in provider id changed from `opencode`, so use `chanto login opencode-zen` and `opencode-zen/<model>`; the display name and `OPENCODE_API_KEY` are unchanged.
- **OpenCode Go.** `chanto login opencode-go` (or `OPENCODE_API_KEY`) uses an OpenCode Go subscription at its own endpoint, sending the per-conversation session id Go requires.

## v0.1.23 (November 21, 2026)

- **The docs quote the current overhead numbers.** The homepage's speed line now matches the published benchmark — 1.8–2.8 ms of CPU per turn, 11–14 ms to start and 17–23 MB of peak memory on GitHub's macOS and Linux runners — instead of the 0.1.15 figures. The release's SDK publish check also retries npm's attestation lookup, so a release no longer needs a manual re-run.

## v0.1.22 (November 19, 2026)

- **The busy prompt names how to interrupt.** While a turn runs, the prompt and status line now show `ctrl+enter` (send now: cut the turn short and run the message next). `enter` still hands the message over at the model's next step, and `ctrl+x enter` queues it for after the turn.
- **Security:** **A search could read a credential file without asking.** `Grep`, `Glob` and semantic search now skip env files, private keys and cloud credential stores, and a search whose glob names one asks first; `Read` still asks before reading them. The Docker, Maven, Gradle, Vault and Terraform credential stores outside the project are covered too. Upgrade to get the fix.

## v0.1.21 (November 19, 2026)

- **More read-only `gh` commands run without asking.** `gh pr status`, `gh issue status`, `gh workflow view|list`, `gh repo list`, `gh release view|list`, `gh search …` and `gh auth status` join the `gh pr`/`issue`/`run` reads Chanto already ran without a prompt. `gh api`, `gh auth token`, `gh alias`, `gh extension`, `gh pr checkout|merge|comment|review`, `gh repo clone`, `gh release download|create`, `gh workflow run`, `gh secret` and `gh variable` still go to the classifier: they write, run a command or print a credential.
- **No leftover files after a crash mid-save.** A Chanto process killed while saving a session left a temporary file next to it for good. The session's next save now removes temporary files whose writer is no longer running.

## v0.1.20 (November 12, 2026)

- **Less CPU per turn.** Two changes each cut the CPU of a model request on the benchmarks' 40-turn session (by about 4% and 5%, measured separately), and by more in longer sessions: unchanged messages are recognised without re-hashing the whole conversation for secret masking, and tool definitions are written into OpenAI-style requests directly instead of being copied first.

## v0.1.19 (November 12, 2026)

- **Faster start on Linux.** Chanto read and parsed the system's whole certificate store each time it set up an HTTP client, and twice before the first model request. It now does that at most once per run, and not at all for a model server on this machine over plain HTTP (Ollama, LM Studio, llama.cpp), where no certificate is used.
- **One keychain read per login.** With logins saved in the macOS keychain, looking up any one of them read every saved login's keychain entry, and refreshing a sign-in read them all twice. Chanto now reads only the entry it needs, which is quicker and asks macOS for fewer keychain items, so fewer access prompts after an upgrade.

## v0.1.18 (November 11, 2026)

- **Rewind undoes parallel subagents' edits.** When the model started two subagents at once, the second could edit files before the turn's snapshot was taken, so `/rewind`, `/undo` and `/edit-prompt` reported success but kept its changes. Every subagent now waits for the snapshot before its first edit.
- **`chanto team resume` merges only finished work.** A team stopped while it waited for a sub-task it had re-delegated after a conflict could, on resume, merge that sub-task's half-done work while its agent was still running, and never merge the rest. Resume now waits for the run and reviews it first, and a run that stopped unfinished is reported as failed instead of merged.
- **Safer `chanto upgrade`.** The new binary is written to disk and then renamed over the old one in a single step, so an interrupted or failed upgrade can no longer leave you without a `chanto` binary. On Windows, if the new binary can't be put in place, the old one is moved back.
- **Notebook edits no longer hit the wrong cell.** A `NotebookEdit` with a negative, fractional or missing `cell_index` used to act on the first cell, so asking to delete cell `-1` deleted cell 0. It is now refused with the valid range and the number of cells.
- **Valid notebooks after changing a cell's type.** Turning a code cell into markdown now drops its outputs and execution count, which nbformat allows only on code cells.
- **`apply_patch` won't overwrite a file that isn't UTF-8.** `*** Add File:` refused to replace an existing text file but silently overwrote a Latin-1, UTF-16 or binary one. Any existing file is now refused.
- **Cut-off replies from Claude, Responses and Bedrock models.** A reply whose connection closed before the model finished (no end-of-message event from Anthropic, the OpenAI Responses API or Bedrock) now fails with the dropped-connection message instead of being taken as complete, so a half-received tool call no longer runs with empty or truncated arguments and cut-off text is no longer the final answer. Chanto also no longer runs any tool other than a read-only one with arguments it had to repair.
- **Edits no longer change text around them.** When an edit's `old_string` matched only after ignoring whitespace, the replacement was pasted in as written: a first line could lose its indentation (breaking Python), a blank line could appear, and tabs or CRLF line endings were replaced with spaces and LF. The replacement is now fitted to the file's indentation and line endings, and when its indentation can't be placed for certain the edit is refused with the matched lines so the model can retry exactly.
- **Verified mode no longer trusts a stale test run.** A passing test run you made earlier no longer counts as verification once a subagent or an external (MCP) tool has changed files since; Chanto runs the checks again instead.
- **A test run in a subfolder no longer verifies the whole project.** Running the tests from inside one package (for example after `cd crates/a`) no longer counts for the project-wide check, so Chanto runs that check itself.
- **One host for background runs.** Only one Chanto process at a time hosts background runs and scheduled jobs. A `chanto web` or `chanto serve` started while the daemon is up now serves sessions only, instead of marking the daemon's live runs interrupted, starting its queued runs a second time, firing scheduled jobs twice and taking over the daemon's connection file. Two `chanto run --bg` commands started together share one daemon instead of each starting their own.
- **Unpushed runner work is kept.** When `chanto runner connect` can't push a finished run's branch, the run's worktree and branch now survive the runner's next start, instead of being deleted with the only copy of its commits. The runner says where they are when it starts.
- **Faster start and turns.** A one-shot run uses about 19% less CPU to start and each model turn about 11% less. Secret masking no longer falls back to the regex engine's slowest path on text with a non-ASCII character (one em dash was enough), no longer compiles its costliest patterns for text they can't match, and checks for its two special case-folding characters with a fast search. Chanto also starts at most four async worker threads instead of one per core (`TOKIO_WORKER_THREADS` still sets the count), and `CHANTO_TIMING` now shows the CPU used at each checkpoint.

## v0.1.17 (November 10, 2026)

- **Fewer git prompts in repositories with hooks.** A repository with `core.hooksPath` set (husky, or `git config core.hooksPath .githooks`) made every git command ask, `git log` included, in every permission mode. Now a command asks only if it can run a hook that's actually in that directory: with just a `pre-commit` hook, `git commit` still asks, but `git log`, `show`, `status`, `diff`, `push` and listing tags or branches don't. On this repository's own sessions that cut the git commands asking in auto mode from 131 of 153 to 31. Diff and filter drivers, pagers and fsmonitor still make every git command ask.
- **Readable background command names.** A background command or monitor is named after its description, or its command when it has none (`build-release-binary`, `npm-run-dev`), instead of `bash_2` or `monitor_3`. That's the name the model uses when it tells you what's running, and the one `/bashes` lists. A name is never reused within a session: a second `npm run dev` is `npm-run-dev-2`. The start line reads `Started in background · Build release binary (build-release-binary)`.
- **GitHub Action: projects in subfolders and full scans.** Quality mode takes `working_directory` (check a project inside the repository, for monorepos) and `quality_scope: all` (check every file, e.g. on a schedule, instead of the event's changes), and reports `passed` and `findings` as outputs for later steps.
- **`chanto doctor` paths on Windows.** The report shortened every absolute path to `~/…` on Windows, where `HOME` isn't set, so it showed paths that don't exist. It now finds the profile folder the way the rest of Chanto does, shortens only paths that are really inside it (with either separator), and leaves the rest as they are.

## v0.1.16 (November 10, 2026)

- **A failed voice recording says why more reliably.** When the recorder stopped with an error, such as a busy or missing microphone, the message could read "no audio was captured" instead of the recorder's own reason. Chanto now waits briefly for the recorder's last output before reporting the failure.
- **Quality profile.** `chanto prime` finds a project's checks (tests, lint, format, typecheck), runs each once, and writes `.chanto/quality.toml`, which turns verified mode on with those checks: ones that fail now are written turned off, and slow ones are kept for nightly CI. The profile can also hold pattern rules (a regex, the paths it covers, and whether only new lines count); `chanto quality check` reports the lines that break them and the gate runs it, so a convention fails a change instead of being a suggestion. It also scans the lines a change adds for keys, tokens and passwords (`[secrets] exclude` for fixtures), and `chanto prime --hook` installs a pre-push hook that runs all of it before each push. `[review] no_touch` paths can't be edited. It only applies in trusted folders.
- **Quality checks in CI.** The GitHub Action's `quality: "true"` mode runs `chanto quality check --checks` on what a pull request, push or merge group changes, without a model or API key, so pull requests from forks are checked too. Findings are annotated on their lines (secrets masked) and summarized in the job summary. `chanto github install` now also writes `.github/workflows/chanto-quality.yml`, and the action has a README covering every mode.

## v0.1.15 (November 2, 2026)

- **Security: approving an `.mcp.json` server now covers that server as it was.** A project server that's added or changed later, including by a pull, no longer starts until you approve it with `/mcp enable`, even in a trusted folder. Upgrade recommended.
- **Security: on Linux, sandboxed commands can no longer leave changes to files that run code later.** Changes to `.git/hooks`, `.git/config`, `.chanto`, `.mcp.json` and similar files are put back when the command ends, and reported. A command that really needs this, such as installing git hooks, asks for approval to run outside the sandbox. Upgrade recommended.
- **Upgrade notices name one command.** A newer release now reads `chanto v0.1.13 → v0.1.14 · run chanto upgrade`. Homebrew, npm and Scoop installs are all told to run `chanto upgrade`, instead of a package manager line to paste. The backticks that showed up literally are gone, as is the parenthetical repeating the version already on the banner.
- **`chanto upgrade` upgrades npm and Scoop installs too.** It runs `npm install -g @chanto/cli@latest` or `scoop update chanto` itself and checks the new version arrived, as it already did for Homebrew; it used to only print those commands. cargo builds, source checkouts and installs it can't identify are still told what to run.
- **Tidier hover in the transcript.** Clicking a tool line with nothing more to show no longer leaves it highlighted, and hovering lights only the line a click acts on, leaving the time taken alone.
- **Security: sandboxed commands on macOS can no longer read logins from the keychain.** `gh`, `git push` over HTTPS and other commands that use a saved login now need your approval to run outside the sandbox. Upgrade recommended.
- **Security: text a person can't see no longer reaches the model.** Hidden Unicode tag characters and direction overrides are removed from project instructions, MCP tool descriptions and tool results.
- **A model endpoint reporting absurd token counts can't crash a run.**
- **Background commands read better in the transcript.** Polling or stopping one shows its description, not an internal id like `bash_20`.
- **Security: git commands ask first in a repository whose own config runs programs.** Diff and filter drivers, an fsmonitor or a pager set in `.git/config` no longer run through a read-only `git diff` without approval. Git LFS and ordinary repositories don't change.
- **Security: a prefix allow rule no longer covers flags that run a program or write a file.** `Bash(git log:*)` doesn't allow `git log --output=...`, and `Bash(git grep:*)` doesn't allow `git grep -O...`; those ask.
- **Security: MCP sign-in only opens https addresses in the browser,** or http on your own machine.
- **Security: auto mode asks before sending data out once a session has read from the web or an MCP server.** Uploads such as `curl -d`, `scp` and `nc` need a person from then on; downloads, installs and requests to your own machine don't change. An allow rule of your own still applies.
- **Security: commands that hand out a saved login, such as `gh auth token`, always ask, except in bypass mode.**
- **Easier to limit the network.** `/sandbox network allowlist` lets shell commands reach package registries, language toolchains and GitHub, and asks about anything else. The default is still open network.
- **Security: fixes to the web tools.** Search domain filters match whole domains, so allowing `rust-lang.org` no longer admits `evilrust-lang.org`. A fetched page can't close the marker that labels it as untrusted. Fetches upgrade to HTTPS unless the host really is this machine, not whenever the URL mentions `localhost`.
- **A `!` shell command shows its `!` once.** The prompt drew its own marker in front of the one you typed.
- **Windows: listing a project's sessions through the server works.** `/sessions?cwd=` compared two forms of the same path and found nothing.
- **External agents get no more than you approved.** Allowing an action once no longer becomes "always" when an ACP agent offers only that, and approving an edited version is refused, because the agent would run its own unedited one.

## v0.1.14 (November 1, 2026)

- **SDK:** the TypeScript package can be imported. `@chanto/sdk` 0.1.13 failed on import with `exports is not defined`.

## v0.1.13 (November 1, 2026)

- **The example config no longer turns the sandbox off.** `chanto --example-config` printed `[sandbox] enabled = false`, while the sandbox is on by default, so anyone who copied the template lost it without noticing. It now says `true`.
- **Large pastes aren't lost.** A paste that can't fit the model's context now warns when you paste it. Pressing enter keeps it in the box instead of clearing it, and pressing enter again saves it to a file the model reads from, keeping whatever you typed around it.
- **Stuck on an old version with Homebrew?** If `chanto upgrade` said it upgraded but `chanto --version` didn't change, run `brew update && brew upgrade chanto` once by hand. Upgrades work normally from this version on.
- **`chanto upgrade` tells the truth on Homebrew.** On a stale tap, `brew upgrade` finds nothing to do, and Chanto still said it had upgraded. It now refreshes the tap first and checks the installed version, with an error if the new one didn't arrive. npm and Scoop installs now get their own upgrade command, not the install script.
- **Clickable things light up under the mouse.** In the full-screen TUI, tool and thinking blocks, links, agent rows and the jump-to-latest pill show lighter text on hover, or an underline with `NO_COLOR`. Moving the mouse also no longer redraws the screen unless what's under it changed.
- **More subagents at once, and nesting if you want it.** The default goes from 3 to 6 subagents at a time. `[resources] max_agent_depth` (default 1, up to 3) lets subagents start their own, with at most 20 of those running at once. Nesting spends tokens quickly, so it stays off by default.
- **`chanto batch`.** Runs a prompt once per line of a file, in parallel, saving each result to a JSON Lines file. A rerun skips the lines that already succeeded.
- **SDKs can start Chanto themselves.** `Chanto.start()` in Python and TypeScript runs a private server for your program, and both SDKs now check the server is new enough, with a clear message if it isn't.

## v0.1.12 (October 31, 2026)

- **Faster one-shot runs on Windows.** Each start launched a command to check that the sandbox works, even if the run never used the shell. A one-shot run now checks just before its first shell command, and that command waits for the answer, so the sandbox protects it as before. If the sandbox can't start, the warning now appears at that point too.
- **Shell commands on Windows.** With the sandbox on, which is the default, commands failed wherever Git Bash was installed, because Git Bash can't start inside the sandbox. They now run in PowerShell there, and the model is told so. Without Git Bash, commands failed in PowerShell with a parse error; that's fixed too. With the sandbox off, Git Bash is still used.
- **`ultra` effort, and `max` on recent OpenAI models.** `--effort ultra` (or `/think ultra`) asks for high reasoning and tells the model to delegate to subagents on its own, modelled on what Codex sends for Ultra. `max` now reaches GPT-5.6 and GPT-6 models through the Responses API; it used to be sent as `xhigh`.

## v0.1.11 (October 31, 2026)

- **Chanto's agent for web pages, on npm.** Each release now publishes `@chanto/web`: the agent loop and its file tools as WebAssembly, working on a project held in memory, with the model supplied by the page. It's what runs on chanto.sh/try. It's experimental, and its interface may change in any release. The release also attaches it as `chanto-web-vX.Y.Z.tgz`, covered by the signed checksums and build provenance like the CLI archives.
- **Faster start in big folders.** Before showing its first screen, Chanto looked through the whole folder it started in for env files whose values it masks, which took about half a second in a large folder (a directory of many projects, say). That search now runs in the background: each turn still picks up the files before its first model request, so nothing goes out unmasked. Started in a folder of 100,000 files, the first screen now appears as fast as in an empty one.
- **The right upgrade command on Homebrew.** When Chanto ran through Homebrew's link in its `bin` folder, the upgrade notice could suggest the install script instead of `brew upgrade chanto`. It now goes by where the binary really is.

## v0.1.10 (October 30, 2026)

- **Local models' tool calls.** With `tool_protocol = "text"`, a reply made only of JSON tool calls one after another (bare or in a code fence), as small local models often write them, now runs every call. Only a single bare call ran before, and a reply with several ran none. Any prose around them, or an object that isn't a call to a known tool, still means none run.
- **No login shell in sessions that run no commands.** Since 0.1.9, Chanto started your login shell during each session's first model reply, to capture your shell setup (PATH, aliases, functions) before the first Bash command. It did this even in sessions that never ran a command, and the shell could outlive a short session. It now starts when the model begins a Bash call. Sessions that only read, edit or answer never run your startup files. On GitHub's Ubuntu runner, that shell had raised the published 40-request benchmark's peak memory from 26 MB (0.1.8) to 57 MB. The first command still overlaps the capture with the rest of the model's reply, though no longer with all of it.

## v0.1.9 (October 30, 2026)

- **Long sessions stay fast.** Before every model request Chanto checks that each tool call's results sit right after it, and it used to take every result out and put it back even when they already did, shifting the whole transcript each time. A well-formed transcript is now left in place: a 400-turn session uses about 20% less CPU, and the saving grows with the session.
- **Lighter start on macOS.** Chanto no longer starts a `sandbox-exec` probe on every launch. It asks the kernel whether it already runs inside a sandbox, which is the only case where its own sandbox can fail to start, and runs the probe only then. That saves about 8 ms of CPU per launch.
- **Faster start with hosted models.** Chanto no longer waits for the model provider before showing its screen. It used to ask the provider's model list for the context window on every launch, and DeepSeek's list has none, so nothing was ever cached: about 0.6 s on each start, up to 4 s on a slow network. An answer without a window is now cached like any other, and a provider that doesn't answer quickly is asked in the background, with the first request waiting for it if it's still out. The first screen appears in about 140 ms instead of 770 ms.
- **Less memory and CPU per request.** Each model request used to copy the whole conversation's text several times (the published snapshot, the request, its redacted copy). Messages now share their text, so a copy is a reference count and only a message that changes is copied. On a 40-turn session of file reads, peak memory drops 11% (24.4 to 21.8 MB) and CPU per request 7%; on a 400-turn session, CPU drops 20%.
- **Faster shell commands.** Every Bash command used to define all the shell functions your startup files set up before running, about 20 ms each with nvm installed. They now load the first time a command calls one of them, so a command that doesn't (nearly all of them) skips that work: 47 to 26 ms per command in one measurement.
- **Quicker first shell command.** Chanto captures your shell's setup (PATH, aliases and functions from your startup files) while the model writes its first reply, instead of when the first command needs it. With busy startup files the first command in a session used to wait for that capture, 2.5 s in one measurement; it now waits for whatever the reply didn't cover, 0.5 s there.
- **Waiting on a background command.** `BashOutput` with `wait_secs` returned as soon as a command printed anything, so a test run printing a dot per test ended every wait at once and the model polled again and again: 60 polls and the full 30-minute limit in one benchmark task. It now waits until the output has settled for a few seconds, the command exits, or (with `filter`) a matching line appears.
- **Faster one-shot runs and requests.** A turn that only reads or answers no longer snapshots the project for `/rewind`: the snapshot is taken just before the first tool that can change files, so rewinding works as before. Model requests share one HTTP client instead of building one per provider, a model server on this machine skips the system proxy lookup, the machine is kept awake only once a turn has run for 20 seconds, and secret redaction runs a token pattern only when its prefix appears in the text. With the other changes in this release, against v0.1.8 on an M1 Max: a one-request `-p` run uses 24% less CPU (19.6 to 14.9 ms), 64% less in a project's first session (48.3 to 17.2 ms), and each request in a 40-turn session 41% less (2.9 to 1.7 ms). Chanto's own peak memory drops 13-19%, though the whole process tree's peak in a session without Bash rises about 2 MB: the login shell that captures your shell setup now starts during the first reply.
- **Shell secrets no longer left on disk.** To set up Bash commands, Chanto captures your shell's exported variables. The snapshot it builds from them always left secrets out, but the raw capture, tokens included, stayed next to it under `~/.chanto/shell-snapshots` for two days. It is now deleted as soon as it has been read, and captures left by earlier versions are removed at the next start.
- **Grep without ripgrep matches ripgrep.** On a machine without ripgrep, Grep's built-in search now prints what ripgrep would: no `--` between plain matches, `--` between context groups across files as well as within one, no empty line after a file's final newline, no file name when searching a single file, and a `glob` that overrides ignore files.
- **No waiting for MCP servers.** The full-screen and `--plain` sessions show their prompt without waiting for MCP servers to connect, which could take up to 10 s for an imported server and 30 s for a configured one. `/mcp` lists them as connecting, and the first request waits for any still connecting, so it has their tools. A run started with a prompt, such as `-p`, still waits at launch. The tools for MCP resources now also appear when a server connects later, for example after `/mcp login`.
- **`/model` switches at once.** Switching models no longer waits on a slow or unreachable provider for the new model's details: vision support is assumed until the next request, which waits for the answer. Switching before the first request no longer applies the previous model's context size and vision support afterwards.

## v0.1.8 (October 28, 2026)

- **Smaller install.** The release binary is about 21% smaller (25.7 to 20.3 MB on Apple Silicon): Chanto's own code is now optimized for size, like its dependencies, while the search and text crates stay optimized for speed. Startup and per-request CPU and peak memory are unchanged or slightly lower.
- **Faster file search in big repositories.** Grep's default `files_with_matches` mode lets ripgrep search on every core again and sorts the matching files newest first itself: ripgrep's own `--sortr=modified` made it search on one thread. Listing the files that mention `MODULE_DESCRIPTION` in the Linux kernel (97,000 files) went from 8-21 s to 3.4 s, in the same order.
- **Adaptive effort keeps the prompt cache.** Adaptive effort now changes the reasoning effort at most once a turn: the turn opens at the provider's default, and from the first reply that only called tools every later call in that turn asks for `low`, even after a reply with text. Switching between `low` and the default on every call made providers such as DeepSeek re-read the whole history uncached, 31% of uncached input in SWE benchmark runs.
- **Off-task searching.** Chanto works from the code in the working directory and its own dependencies instead of hunting for a ready-made fix on the disk, in package caches, other checkouts or the project's upstream history. A call that searches outside the project (`find /`, `grep -r ~`, `pip download`, `git fsck --lost-found`) still runs, and its result carries a short note steering back to the project. In benchmark sessions such searches were 18% of all calls.
- **Activated virtualenvs on macOS.** Bash commands run with the venv Chanto was started in first on PATH again. The shell snapshot took PATH's order from the login shell, whose `path_helper` puts the system directories first, so `python3` and `pytest` resolved to `/usr/local/bin` instead of the venv, and test runs failed for missing packages.
- **DeepSeek V4's context window.** `deepseek/deepseek-flash` and the other V4 models are budgeted at their 1M-token window instead of 128K, so long sessions compact far less often. DeepSeek's model list doesn't report a window, so Chanto had fallen back to its default.
- **License notices in every download.** Release archives, the npm packages, Homebrew installs and the container image now include `LICENSE`, `NOTICE` and `THIRD_PARTY_LICENSES.txt`, the license of every open-source crate built into the binary.
- **Language servers in large projects.** In a project with more than 20,000 files, reading a file no longer starts a language server; the first edit does. clangd runs there only with a compilation database (`compile_commands.json`, `compile_flags.txt` or `.clangd`): without one it guessed each file's flags, started one server per directory with a Makefile, and on the Linux kernel used about 500 MB for diagnostics that were mostly noise. Smaller projects are unchanged.
- **Jump to latest.** Scrolled up in full-screen mode, a pill on the transcript's bottom row says how many new lines arrived below (`↓ 12 new lines · click or esc`); a click on it, or esc, jumps back to the latest output.
- **Interrupting a turn stops its command.** A Bash command running when the turn was interrupted (Esc, Ctrl+C, SIGTERM) was left running about half the time, along with everything it started, even after Chanto exited. It is now stopped like a command that times out.

## v0.1.7 (October 27, 2026)

- **Auto-mode approvals.** Approving a file edit no longer switches auto mode into accept-edits mode, which caused subsequent commands to ask again. The safety classifier sees up to 16 recent user messages and is instructed to recognize explicitly authorized publishing, merging and deployment while respecting later restrictions. Static permission prompts explain which boundary needs approval.

- **Startup.** The secret patterns compile on the background warm-up thread while the rest of startup runs, instead of on the first prompt. A one-shot `-p` run against a local model drops from about 24 ms to about 19 ms of CPU, with no change to what is masked.
- **Browser.** Chanto's Chrome no longer tells pages it is automated: `navigator.webdriver` stays false even though Chanto has Chrome choose the debugging port, and a headless session reports the user agent the same build uses with a window. Sites see an ordinary Chrome.
- **Blocked calls.** A summary Chanto writes for a refused call opens with a label (`Blocked:`, `Error:`); only that label is coloured as a failure now, so the advice after it reads as prose instead of a wall of red.
- **Dropped responses.** A reply cut off mid-stream — the server or a proxy resetting the connection — now says so and what to do, instead of ending the turn with the HTTP client's `error decoding response body: … connection reset` chain.
- **Upgrade notices.** A newer release is announced on the startup screen — the cached answer appears immediately, without waiting on the network, and names the command that upgrades this install (`brew upgrade chanto`, `cargo install …`, `chanto upgrade`). A session that outlives a release checks again every half hour and reminds you once when one ships mid-conversation. `--plain` sessions now show the notice at the prompt instead of only once at exit.

## v0.1.6 (October 26, 2026)

- **Clickable links.** In full-screen mode, a click on a visible web link opens it in your browser even when the terminal does not support OSC 8. Wrapped URLs keep their full destination, and links in provider notices, user messages and subagent transcripts work too. Dragging still selects text; non-web schemes and control characters are rejected.
- **Quieter status area.** Background jobs use short descriptions and bounded command previews. The footer avoids repeating the provider and branch, hides healthy MCP connections, and shows `awake` only when idle.
- **Security: an apostrophe inside double quotes could hide command substitutions.** Prefix allow rules such as `Bash(echo:*)` could miss substitutions after quoted text containing an apostrophe. The permission check now keeps single and double quote state separate. Found by fuzzing.
- **UI regression tests.** Deterministic text and style snapshots cover 72 terminal frames across common UI states, widths and themes. CI publishes a PNG/GIF preview gallery for review.

- **Usage limits.** The footer shows the most-used reported quota window, its local reset time and `/usage`, dropping extra details on narrow terminals. A heads-up appears once at 25% and 10% remaining and re-arms after a window resets. Missing quota data is never estimated.

- **Background command status.** Output polls show the originating command’s description alongside its id, explain when they are waiting for new output, distinguish quiet/running/completed/failed jobs, and preview the latest three short lines. Failed background exits are marked as errors.

- **Tool messages.** A blocked call or other summary Chanto wrote shows its inline code styled, the way replies do, instead of literal backticks. Output that carries colour and diffs is still rendered as ANSI.
- **Working.** The status line says "Working…" instead of "Thinking…", and a highlight sweeps across the verb every 1.4s so a slow model call reads as moving before anything streams. Reduced motion and themes without RGB colours keep the flat accent.
- **Todo panel.** A long todo is cut at a word with an ellipsis instead of being clipped mid-word by the frame, the panel says `… N more` when more than eight are hidden, its height reserves every row it draws, a blank row separates the list from a running turn's status line, and the header lines up with the transcript.
- **Provider errors.** An error streamed by the provider now shows its own explanation and code instead of a bare `API error error:`. Providers nest the detail under `error`; a bare string, or an event with no detail, is shown as it arrives.
- **Interrupted sessions.** The notice shown when a session resumes after an interrupted turn lists the calls it was running one per line, instead of joining a batch of long commands into one run-on sentence.
- **Provider safety messages.** Refusal explanations and links now appear in streamed replies and transcripts. A provider safety filter that supplies no explanation shows a clear notice, and filtered turns end without retries or tool execution.
- **Streaming and large requests.** Stream framing borrows complete lines and compacts once per network read, avoiding per-line allocations and repeated buffer shifts. Buffered model request retries share the serialized body instead of copying it. The standard 40-turn overhead benchmark shows no measurable CPU or peak-memory improvement from these changes.

- **Container image.** Each release now publishes `ghcr.io/chanto-sh/chanto:<version>` and `:latest` for linux/amd64 and linux/arm64, built from the release's own signed Linux binaries, with build provenance and a cosign signature. See [Container image](docs/reference.md#container-image).
- **Security: secrets could reach the model through side calls and leave through run logs.** Compaction summaries, prompt and agent hooks, the permission classifier and other side requests sent the conversation unmasked; every model request is now masked in one place. Background runs' event logs, stream-json output, the web UI and `/remote` (including permission prompts, transcripts and the queue) and what a runner sends its server (including script output) are masked too, and on Unix run records and logs under `~/.chanto/runs` are now readable only by you. Background runs also mask their source checkout's `.env` values, sign-in and MCP OAuth tokens are masked once used, and plain `*_KEY` variables are withheld from commands (list one in `[secrets] pass_env` if a tool needs it) and masked when their value looks random. On Linux, Chanto's process is no longer readable through `/proc` by the commands it starts, so `gdb -p` and `strace -p` need root.
- **Security: the auto-mode classifier only counts what you typed as your request.** Prompts that Chanto or another agent wrote were shown to it as yours. This covered subagent tasks, goal, team and outcome steps, background run tasks and reports, slash-command expansions, and files attached to a prompt. A model could write "the user approved this" and get its own action cleared. Those prompts are now labelled as the agent's task. Files, resources and `<system-reminder>` context are cut from what you typed.
- **Security: tighter auto-mode classifier settings.** An untrusted project can no longer set `classifier_model` or `optimize.token_classifier`. The one-token fast path allows an action only when `ALLOW` is the top token with at least 90% probability; a prefix like `All` doesn't count.
- **Security: safe-listed commands could run programs or write files without a prompt.** Examples: `fd -x`, `find -fprint`, `git fetch --upload-pack` or `git fetch <url>`, `git grep -O`, `sort -o`/`--compress-program`, `rg --pre`, `tar --checkpoint-action`/`-I`, `git rebase -x`, `go build -o`, `go env -w`, `cargo --config`. The same was possible with `$'…'` quoting or brace expansion. These options now need approval in default mode and are vetted in auto mode too.
- **Security: shell writes to protected files ask in every mode but bypass.** Writing `.git/`, `.chanto/`, `.claude/` settings, `.mcp.json`, `.husky/` or `.vscode/` from the shell now asks, as an Edit of them does. That includes writes through redirections, `tee`, `cp`, `sed -i`, `curl -o`, `git config`, `sh -c`, a symlink made in the same command, or a target the shell computes (`$var`, `$(…)`). In auto mode, extracting an archive or applying a patch (`tar x`, `unzip`, `patch`, `git apply`) asks, because the input names the files written.
- **Security:** the auto-mode fast path sends inline code (`python -c`, `node -e`), remote packages (`npx owner/repo`, `go run host/x@v`) and option files (`curl -K`) to the classifier. MCP tools marked read-only now ask or go to the classifier like other MCP tools, unless an allow rule covers them.
- **Fix:** the permission check read `$$'…'` (the shell's PID followed by a quote) as `$'…'` quoting, so it could misjudge where a quote ended. Found by fuzzing.
- **Security: a prompt the model scheduled could run a shell command without asking.** A `CronCreate` prompt starting with `!` ran outside the sandbox when it fired, and one starting with `/` ran a slash command. Scheduled prompts, background reports and undelivered messages now always reach the model as plain text (no `!`, `/`, `#` or `@file`), `CronCreate` asks for approval outside bypass mode, and a command's arguments reach its `` !`cmd` `` blocks only as data.
- **Security: an imported session could turn on bypass mode.** `chanto import-session` now drops the file's settings, pull-request links, parent and dates, a resumed session never restores bypass mode, and a managed `defaultMode` wins on resume.
- **Security:** an approved call is refused if an earlier call in the same batch re-pointed its path through a symlink or made its command reach a secret file; the model's saves to user memory (loaded in every project) ask first and show what they store; installing a plugin asks when its skills or commands run `` !`cmd` `` blocks, register hooks or pre-approve tools, and git-cloned plugins with symlinks are refused.
- **Security: checks ran outside the sandbox with your full environment.** Verified-mode, goal, outcome and team checks and formatters run commands the project defines (`npm test`, `pytest`), which the agent or a cloned repository can change. They now run in the sandbox like the agent's Bash commands, without secret-named environment variables; a check that needs a token gets it through `[secrets] pass_env`. Language servers start without secret-named variables, and detecting pytest no longer imports a `pytest.py` from the project.
- **Security: git that Chanto runs itself could run programs a repository's config names.** The startup status and log, the TUI's branch, `/diff`, and git for worktrees, background runs and teams now turn off the fsmonitor hook, hooks, signing, diff, filter and merge drivers the repository defines (Git LFS keeps working) and submodules, and never follow a worktree's `.git` file. File tools ask before writing a `.git` file, as they did for the `.git` directory.
- **Security: runners ran a server's scripts unsandboxed.** `chanto runner connect` now runs the scripts jobs come with only with `--allow-scripts`, sandboxed and without the machine's secrets, and checks the run ids it's given.
- **Security: `chanto runs apply --on` trusted the server's branch and base.** It now only creates the run's own `chanto/run/<id>` branch, never moves an existing one, and requires the base to be a commit your checkout has.

## v0.1.5 (October 25, 2026)

- **Security: the install scripts check the release signature before trusting anything.** `install.sh` read the version for "latest" from an unsigned `SHA256SUMS`, skipped the signature for v0.1.0/v0.1.1, and skipped it entirely without OpenSSL 3 (as on stock macOS); `install.ps1` never checked it. Both now verify the signature first, with OpenSSL 3 or, from this release on, with `ssh-keygen` against a new `SHA256SUMS.sshsig`, and stop if neither tool is available. They refuse releases before v0.1.2, which aren't signed, and refuse a "latest" older than v0.1.5. See [Verifying a release](docs/reference.md#verifying-a-release).
- **Terminal:** fix “The cursor position could not be read within a normal duration” on startup, focus restoration, and return from an external editor. Fullscreen redraws no longer require a cursor-position response from the terminal.

## v0.1.4 (October 23, 2026)

- **Security: commands could slip past the permission check.** A heredoc closed by a marker bash doesn't accept (such as one indented with spaces), or characters that ended a word for Chanto's check but not for bash, let a command after them run without a prompt. Chanto now ends heredocs and words exactly where bash does. Please update: `chanto upgrade`, `brew upgrade chanto`, `npm i -g @chanto/cli` or `cargo install chanto --locked`.
- **Security: the cloud metadata address could skip its approval.** `169.254.169.254` written with a tab, `%`-escapes, a trailing dot or control characters wasn't recognised, so a request to it went through without asking. Chanto now checks the address as the URL parser reads it.
- **Security:** hosts like `localhost.evil.com` no longer count as local for plain HTTP, and GitLab, Slack, Google and SendGrid tokens ending in `-` are now redacted whole. These and the fixes above were found by fuzzing, which now runs on every pull request.
- **Faster and lighter.** About a third less CPU per turn and about 15% less peak memory in our overhead benchmark: Chanto no longer starts helper processes it doesn't need (`defaults`, `caffeinate`, git outside a repository), stops rewriting and re-reading files on every model call, sends requests without building a copy of the conversation first, and skips work whose result hasn't changed.
- **Releases** now carry each build's SLSA provenance as a `.intoto.jsonl` file next to the archive.

## v0.1.3 (October 23, 2026)

- **Windows: unchanged `--worktree` sessions are cleaned up again.** Chanto exited while still inside the worktree, and a file held open for a moment could make the removal fail, so an untouched worktree was kept and reported as having changes. Chanto now leaves the worktree first and retries; if removal still fails, it says so rather than claiming there are changes.
- **`chanto migrate`:** when nothing in the other agent's configuration maps to Chanto's, the empty result is no longer misread as a setting.
- **Release process:** crates.io packages are now published without a stored token (trusted publishing), and each release workflow job gets only the permissions it needs.

## v0.1.2 (October 23, 2026)

- **Signed releases.** From this release on, each release's `SHA256SUMS` is signed with the project's release key. `chanto upgrade` refuses a release whose signature is missing or wrong, and `install.sh` checks it too whenever OpenSSL 3 is available. To verify a download yourself, see [Verifying a release](docs/reference.md#verifying-a-release).

## v0.1.1 (October 23, 2026)

- **Security: commands could be hidden from the permission check.** A quote that bash reads as plain text, in a comment (`# don't`), a heredoc body or after a backslash, made Chanto's safe-command check misjudge where a quote ended, so the commands after it skipped the check and ran without a prompt. The check now reads comments, heredoc bodies and escapes the way bash does. Please update: `chanto upgrade`, `brew upgrade chanto`, `npm i -g @chanto/cli` or `cargo install chanto --locked`.

## v0.1.0 (October 23, 2026)

Initial release.
