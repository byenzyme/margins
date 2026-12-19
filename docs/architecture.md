# Architecture

The workspace contains two separate workflows:

```text
SETUP
Workspace + Source declarations
  -> init + sync
  -> live read-only lexical recall proof

DISTILLATION
latest or selected Margins session / supplied evidence
  -> source-backed recall through margins.recall.v1
  -> connected-note skill
  -> reviewed note in the Workspace home
```

`workspace plan` and `workspace apply` provide optional deterministic automation
over the same declarations. A CLI build that reports `workspace.preset: true`
starts the program from the Margins meetings preset with `workspace plan --preset
margins-meetings`, which keeps only readings for folders the notes have. Other
desired settings are compiled with `workspace plan --desired`; only the final
reviewed plan is applied unchanged before `init` and `sync`. Declared Sources
still define the full recall boundary.

Distillation starts only after setup is ready. It resolves `transcript latest`
by default, while a session id or supplied transcript, memo, text, or supported
audio can select other evidence. The skill consumes the same `margins.recall.v1`
result contract whether recall reads local Markdown at query time or a CLI build
provides another source-backed retrieval mode.

These extension points reuse the existing Workspace, plan, recall, and note
contracts rather than introducing a second setup protocol. Official builds
bundle the pinned public `enzyme` CLI (running `enzyme catalyze --json` for
local hybrid lexical + dense search with optional catalyst annotations) rather
than linking a private engine crate into the Rust build.
