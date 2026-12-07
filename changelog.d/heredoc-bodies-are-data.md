- **Heredoc bodies are data.** A command like `python3 - <<'EOF'` that only
  *mentions* `.env` in the text it feeds to a program no longer counts as reading
  it, so auto mode stops asking about a heredoc that names a secret file without
  opening one. The command line a heredoc is attached to is still checked.
