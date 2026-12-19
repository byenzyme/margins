# Margins

<img width="530" height="360" margin="0 auto" alt="margins_demo_x_rightcrop" src="https://github.com/user-attachments/assets/4423babc-e9bf-4ea4-bfa4-3a404e48c107" />

Margins is a framework for building meeting capture UX into wherever your agents already do their work. Tell an agent to adapt it to BB, T3, Orca, Claude, and Codex.

It offers a local meeting notepad that's built to make sense of the stray words you just happened to write down. Using context from other meetings and documents, it enriches those brush strokes to paint the full picture, empowering agentic workflows with the context they need most.

And because it picks up the conversation's thread, it produces something that you'll actually find rewarding to read.

Most meeting summaries help humans keep record, but agents need something more batteries-included, otherwise they lose track of the context. Margins does one better than raw transcripts, using deep context to better notice why the other person pushed back on your ideas.

**So your agents can leverage the way that your knowledge base already compounds.**

Use a home server as your agents' dev machine? Margins allows you to tunnel into your agent workspace, run local transcription on that machine, and distill your note to it as well.

---

## Getting started

**1. Install.**

    brew install byenzyme/margins/margins

Building from source: see [CONTRIBUTING.md](CONTRIBUTING.md).

**2. Point Margins at your notes.** Run this in your notes folder (or name it: `margins init ~/notes`). It makes your Workspace from the Margins meetings preset and indexes your notes right away, so search works with no download. In a terminal it asks once whether to add catalysts, either hosted (no download) or a small local model (its size is shown first).

    cd ~/notes
    margins init

`margins status` shows what Margins learns about; `margins edit` changes it; `margins sync` refreshes it and says what changed.

**3. Record, in the folder where your notes live.** Recordings go to the Workspace that covers that folder, or to your default Workspace; if there is none yet, `margins new` asks you to run `margins init` there first.

    margins new

A recorder opens: a bordered pane titled `margins`, a running clock, your mic and the other side's audio both captured. Type into a memo pad with timestamped lines. Hit `^C` to stop the session.

**4. Turn it into a note.** `margins setup` sets everything up at once, including the writing skill for Claude Code, Codex, or Cursor (you can customize its templates) and the speech model:

    /margins latest

It finishes transcribing the recording, lines your jottings up against what was actually said, and writes a Markdown note into `~/notes/` — reviewing it with you first.

---

## Compilation for your knowledge base

Margins is built on Enzyme, a local-first compile step for your knowledge base that's extremely token efficient (sublinear with corpus size) and designed around the way that it compounds.

It indexes your notes for local hybrid search (keyword and meaning together, with no model call at query time) and generates "catalysts" by temporally sampling content in markdown (e.g. folders, frontmatter fields representing people, or interleaved tags and wikilinks) and SQLite tables. Catalysts are learned questions about what you decided, changed, or left open; they annotate search results as hints at why a note matters, while search itself works from the index alone.

Your Workspace is one editable program, `~/.margins/configs/<id>.enzyme`. `margins init` starts it from the Margins meetings preset; it looks like this:

```enzyme
workspace "notes" {
  source markdown "home" { path "/Users/me/notes" }

  learn questions from folder "Meetings"
    about operational
  learn questions from folder "People"
    including linked pages
    about relationships
  learn questions automatically

  leave out folders ["Templates", "Attachments"]

  remember in folder "Meetings" create note
}
```

See what it learns about with `margins status` (add `--explain` for why some notes yield no catalysts), and change it with `margins edit`, which shows the change and its effect in plain language before applying it. `margins guide glossary` explains the words. Margins ships its own copy of the engine, separate from any `enzyme` you install, and keeps its data in `~/.margins`.

Using this, Enzyme then periodically refreshes its index with new content and directions.

---

## More ways to import

Point it at any audio you already have:

    margins transcribe memo.m4a --speakers 2

A voice memo, a call you recorded elsewhere, a debrief you talk through alone — it transcribes the same way and lands in the same folder. Already have a pile of meetings in Granola? Bring them in, so your first distilled note has a past to reach back to:

    margins import granola <export-file>

Margins converts each meeting into an ordinary note in your vault.

Look at the raw pieces of any recording:

    margins ls                 # your sessions
    margins transcript <id>    # the full transcript + your timed notes

---

## Margins is for people who like to take things apart

Customize how you want your agent to use Margins:

- Fork and version your meeting templates, whether it's a design reviews, a talk you're just listening to.
- Steer the distilled meeting artifact before you finalize it — ask the agent to draw out all sides of an architecture discussion, or analyze an exchange to give feedback, all captured into the note.
- Script against the Markdown and the local SQLite yourself; it's all on disk.
- Grow your personal, simple CRM - because every meeting names its people. See [docs/personal-crm.md](docs/personal-crm.md).

---

## License

Apache 2.0 — see [LICENSE](LICENSE)
