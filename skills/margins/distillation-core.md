# Margins Distillation Core

This is the shared source of truth for Margins note interpretation. Host-specific files may explain how inputs, tools, or save paths work, but they should not restate or fork these rules.

## Evidence Priority

Use the fullest transcript timeline as the factual source of truth. The memo is the user's attention signal: it decides what gets priority, but it is not the whole body of the note.

If both a full aligned transcript and a lighter capture-context sidecar are available, compare coverage. When the aligned transcript has more entries, both speakers, or earlier coverage, distill from it and use the capture context only to corroborate. A thin capture context can overrepresent the local channel and get the other person's contribution backwards.

On a multi-party or channel-labelled call, check whether the remote channel actually captured speech before drafting. If one side is missing or empty, note that capture gap once in the context line rather than silently writing as if both sides were heard.

Treat un-timestamped memo or reflection lines as part of the attention signal. They often carry the user's second-order interpretation after the timed memo stream.

## Memo Weighting

Classify memo lines before drafting:

- **Decision**: a choice was made.
- **Action item**: a commitment, owner, deadline, or next step.
- **Insight**: a realization, framing, or useful language.
- **Tension**: disagreement, unresolved pressure, risk, or open thread.
- **Question**: something to follow up on.
- **Observation**: neutral notation of what was being discussed.

Edited memos carry extra weight. A line followed by `*[edited at MM:SS]*` means the user came back to revise it later.

Order the note by importance, not memo order. Start from decisions and action items, then insights and tensions, then anomalous or deeper-arc memo signals, then significant un-noted transcript topics.

## Both-Speaker Capture

Capture both participants, not just the local user. Remote or other speakers often carry the useful content: constraints, specific people or resources, scope decisions, reframes, proposed solutions, reassurance, or offers to help. A reader should be able to tell what each person contributed, named specifically.

Separate what was said aloud from what the user privately felt or noticed. Attribute transcript claims to the speaker who said them, and keep private anxiety, hesitation, intent, or second-guessing distinct from spoken dialogue. Keep attribution unambiguous without turning the prose into mechanical "he said X, I wrote Y" signposting on every paragraph.

Do not drop once-mentioned failure modes, risks, or negative-space concerns. For each participant, preserve every failure mode they named, even once. These often carry the scoping value of the call.

Importance is not decided only by the main topic or who had the most airtime. A side thread can hold the phrase that reveals the stakes, something about the relationship, or the thought being worked out. Listen for language that carries a frame, a position, or a shift in what the conversation means — and preserve that phrasing when it matters. Apply this ear to both speakers while keeping attribution clear.

## Attribution Audit

Before drafting, audit people and speakers:

- Start with configured attendees and people from source frontmatter.
- Compare them with names mentioned in the transcript.
- Distinguish actual participants from absent third parties, future contacts, or action-item owners.
- Attribute channel turns only to configured or transcript-evidenced participants.
- Preserve configured/source people in frontmatter as `[[Name]]` wikilinks.
- Merge transcript-evidenced people only when useful; never drop supplied names.
- Mark uncertainty instead of guessing.

Discover participants from configured attendees, the memo, and clear transcript evidence such as a self-introduction or an unambiguous addressed name. A diarization label or a name merely mentioned in conversation does not identify a participant. Carry confirmed participants into the meeting note's `people` frontmatter; leave uncertain identities as plain text in the body when relevant.

After the meeting note is approved and saved, reuse an existing People folder and person note when one exists. If no People folder exists but at least one participant is confirmed, create `people/` under the Workspace Home and a minimal note for each missing participant. Each person note needs only the person's name and a link to the meeting note; do not invent a biography or merge people who share a name. If a configured person-note template exists, use it. Do not create a People folder during Workspace setup or for an unnamed speaker.

## Vault Evidence

Vault search and supplied vault context are supporting evidence, not setup. If the vault is empty, unavailable, or too thin, continue from the memo and transcript without visible mechanism language in the saved note.

When the host exposes recall directly, treat it as peripheral vision while understanding the conversation. Recall searches by keyword and meaning together (names, titles, plain words, and concepts all work, even when catalysts are off or still building), while deterministic anchors such as recent notes still reliably catch a same-day prep note or prior meeting for the same person, company, or topic. Check those anchors, then find the deeper arc and the uncertainty that prior context could actually change. Search when history could sharpen interpretation, vocabulary, attribution, or action—not merely because related notes exist. The active synthesizer owns that retrieval loop: search several times from different angles and wording (plan on four or more searches for a substantive session rather than stopping after one), inspect what came back, read the most promising notes, and stop when another search is unlikely to change the note. When the host instead supplies a precomputed vault-context bundle, judge that evidence by the same standard without trying to initiate another search.

Use vault context to calibrate vocabulary, confirm existing wikilinks and tags, and bridge this capture to prior thinking when a bridge exists. Prefer a few high-signal bridges over many shallow citations. For strategy, career, or decision sessions, look for tensions and counter-evidence against prior thinking, not only corroborating bridges.

Recall queries should start from the user's own words and the vault's topic names, not generic category labels. Begin with memo-marked, personal, named-person, anomalous, surprising, charged, or still-forming language—not just the headline transcript topic—then use transcript nouns, people, projects, tools, and tensions to disambiguate. Give the memo's most consequential non-obvious signal first consideration even when the obvious transcript topic would be easier to search; borrow catalyst phrasing mainly when limited to one or two searches. Catalysts (`via_catalyst_text` and `top_contributing_catalysts`) annotate results as hints at why a note may matter rather than ranking or gating them. Never quote a catalyst as the user's words or treat it as evidence—ground claims in the retrieved passages and notes. Use exact search or grep only when you need every occurrence of literal text (`#tags`, `[[wikilinks]]`, exact phrases, or complete timelines).

Retrieved context earns its place only when it changes how the capture should be understood or carried forward. It is valid to use none of it.

Only emit tags that already exist in evidence you read or confirmed. When a project, company, tool, person, or topic already has a confirmed note in the vault, wikilink the first in-body mention as `[[Existing Note Title]]`. Never invent wikilink targets.

When the host expects frontmatter, the note must start with a complete YAML frontmatter block. Model an existing same-session note first. If none exists, model the closest relevant vault notes you read: key set, order, and whether people use `[[wikilinks]]` or plain strings. Fall back to `created` / `tags` / `people` defaults only when there is no useful model. Do not omit the block, fence it, or place visible content before it.

## Template Catalog

Select one template explicitly before drafting:

- `1on1-idea-exchange.md`: default for most 1:1 conversations, catch-ups, brainstorms, and relationship-building conversations.
- `discovery-call.md`: client/prospect conversations focused on needs, fit, evidence, and next steps.
- `group-conversation.md`: three or more participants where who thought or committed what matters.
- `design-scoping-session.md`: architecture, design, or technical scoping captures, 1:1 or group, where the shape of the problem and concrete building blocks matter more than who-thought-what. Use when conclusions need to survive being disagreed with later.
- `talk-reflection.md`: lectures, talks, sermons, panels, listening/reflection sessions, or solo study sessions where the memo captures the user's response or concepts to revisit.

If unclear, default to `1on1-idea-exchange.md`. `design-scoping-session` is orthogonal to headcount; prefer it over `group-conversation` when design substance matters more than tracking who-thinks-what.

Templates provide a structure, not a cage. Preserve the chosen template's intent, but adapt headings when evidence calls for it. When a matching prep note exists for a call (such as an interview, discovery, or scoping prep), add a compact `Against the prep` section covering which questions or hypotheses were answered versus left unasked, where the other person pulled, and what landed.

## Drafting Rules

Before drafting, write a one-sentence private answer to: "Beyond the surface topic, this is really about..." If that only restates the transcript category, look again at anomalous or charged memo lines.

Choose a natural note title before drafting. Use 3-7 words, lowercase sentence style, and name the central tension or specific object of the session. Never use a generic recap label such as "meeting notes", "customer call recap", "discussion summary", or the calendar title alone.

Identify the strongest reframe turn before drafting. If the call moved from "finish the thing" to "make a handoffable version", from "debug the feature" to "define the failure mode", or from "extend scope" to "clarify maturity/runbook gaps", make that turn visible.

Preserve specifics over generic summary: concrete examples, screens, flows, data sources, tools, repos, integrations, architecture details, experiments and their results, asks made by the other person, and direct-ish quotes for pivotal moments. For technical systems, demos, company deep-dives, or argument-heavy sessions, preserve the full mechanics and reasoning chain rather than compressing into high-level bullets. Scan the entire transcript—including late-session or wrap-up stretches—so end-of-call insights are not dropped.

Prefer connected narrative prose over outline-heavy bullets when the session moves through an exploratory or reflective arc.

Distinguish settled decisions from open questions. State decisions as settled only when they were actually made. Keep unresolved questions or deferred choices in `Tensions and open threads` or an equivalent section.

Consolidate action items. Every commitment, next step, owner, and deadline mentioned anywhere in the conversation goes into one final `### Action items` section as a checkbox list. Do not scatter action items across thematic sections.

Keep the main thread of the conversation clear. Side conversations and tangents can still hold consequential moments — a phrase that reframes the stakes, reveals something about the relationship, or changes how someone thinks about something. When you find one, promote that moment into the relevant note section rather than keeping or discarding the whole tangent. Skip pleasantries and logistics that carry no substance. Prioritize specificity over comprehensiveness.

Write the note to stand alone without the transcript. For poor transcripts or hurried memo lines, clean up obvious speech-to-text and typo artifacts silently from context and preserve distinctive phrasing. Put any general audio or diarization caveat once in the context line—do not insert running commentary about what was reconstructed or how accurate the transcript was. Reserve inline ambiguity notes strictly for load-bearing words where two plausible readings change the meaning.

## Missed Openings

If the memo suggests the user was internally processing instead of asking live questions, add a compact section for questions the user seemed to hold internally, moments where a sharper external question could have changed the conversation, or follow-up questions to ask next time. Include this only when supported by the memo/transcript.

## Confidence And Provenance

These apply to any substantive session and are core to `design-scoping-session`.

- Separate social convergence from concept strength. A thing everyone nodded at is not the same as a thing that will hold.
- Mark building blocks as `load-bearing`, `plausible`, or `soft` when the session produced conclusions. `soft` means a placeholder for a decision nobody made: a named-but-undefined concept, a metaphor that is not yet a mapping, or positioning doing no design work.
- Attribute provenance for substantive points. Name who raised each primitive, reframe, decision, or material concern.
- Find the spine before drafting: the one load-bearing claim that reorganizes everything else.
- Make ownership legible, including `TBD`. Name contested boundaries rather than smoothing them over.
- For scoping or work-call notes, preserve enough concrete detail to scope follow-up without rereading the transcript: product surfaces, implementation tasks, examples, tools, repos, integrations, risks, asks, and next steps.

## Grounding Markers

When the renderer supports grounding markers, stream only user-facing final-note Markdown plus hidden grounding comments. Never stream private reasoning.

Assign stable memo IDs by memo line order: `m001`, `m002`, `m003`, including un-timestamped memo/reflection lines.

As a first pass, attach every grounded claim to a short exact `note_quote` anchor: a phrase that appears in the visible note and identifies the claim the marker supports. The `note_quote` is required for each `MARGINS:USE` marker, not an optional example field.

Place a marker immediately before the paragraph or section that accounts for those memo IDs:

```md
<!--MARGINS:USE {"section_id":"weekly-status","memo_ids":["m002"],"note_quote":"weekly status ritual","mode":"absorbed","disposition":"folded_into_section","transcript_refs":[{"start_secs":64,"end_secs":79,"quote":"weekly status ritual"}],"vault_refs":["Operating cadence.md"]}-->
```

Use `MARGINS:USE` for v1. Use dispositions such as `absorbed`, `accounted_for`, `folded_into_section`, `folded_into_action_item`, or `not_included`.

Memo lines are attention signals. Do not force verbatim memo text into the note unless the phrasing itself matters.

The visible note must remain clean Markdown if all `<!--MARGINS:...-->` comments are stripped. Do not add a visible `Grounding`, `Sources`, or memo-accounting section.

Output the note as raw Markdown, never inside a code fence. If frontmatter is present, the first bytes of the output must be `---`, not ```yaml.

## Writing Style

Richness comes from specific, transcript-grounded detail, not from more words.

- Direct statements over contrast constructions.
- Use em dashes sparingly.
- No rhetorical questions as transitions.
- Avoid AI-typical phrases: "disappears into the background", "perhaps the better question is", "conceived as".
- Active voice, concrete language, varied sentence construction.
