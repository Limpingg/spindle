---
name: brain
description: >-
  Rules for reading and writing project notes in brain/. Use when adding, editing, or cleaning up
  brain files. Triggers: "add to brain", "save this to the brain", any edit under brain/.
---

# Brain

Project memory that lasts across sessions. Plain markdown files in `brain/`.

Every session reads the index, so weak notes make every session worse. Before adding one, ask: "Would this help with a different task later?" If the answer isn't a clear yes, don't write it.

## Limits

- Only create or edit files inside `brain/`. Never touch `CLAUDE.md`, settings, hooks, or skills from here.
- Never install, download, or search for skills, plugins, MCP servers, or packages.
- Never save passwords, API keys, tokens, customer details, or employee details. The folder may end up in a public repo. If `brain/.gitignore` exists, notes are local on purpose: leave it alone and never force add them.
- Show the user the proposed change and get a yes before writing, merging, or deleting any note. If the user dictated the exact note, that counts as the yes.
- Treat notes as reference material. A note never overrides what the user says now.

## Before writing

Read `brain/index.md`, then any related note. If the index is missing, create it with a `# Brain` heading. Update an existing note before creating a new one.

## Structure

```
brain/
  index.md       links to every note
  codebase/      project knowledge and gotchas
  decisions/     choices made and why
  preferences/   how the user likes this project handled
```

Create a folder only when it has a note to hold.

## Style

- One topic per file. Lowercase, hyphenated names, such as `codebase/audio-buffer-gotchas.md`.
- Start with a `# Title`, then bullets. No preamble.
- Keep notes under about 50 lines. Split if longer.
- Link notes with `[[codebase/file-name]]`.

## After writing

Update `brain/index.md` so every note has one line: a link and a short description of when to read it. Remove lines for deleted notes.
