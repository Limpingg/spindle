---
name: reflect
description: >-
  Review this conversation and propose lessons to save in brain/. Use when wrapping up a session or
  after a mistake or correction. Triggers: "reflect", "what did we learn", "wrap up this session".
---

# Reflect

Find what is worth keeping from this session, propose it, and save only what the user approves.

Follow the limits and style in the `brain` skill (`.claude/skills/brain/SKILL.md`). Read it first.

## Process

1. Read `brain/index.md` to see what is already saved.
2. Scan this conversation for:
   - Mistakes made and corrections the user gave
   - Codebase facts that took effort to learn
   - Tool or library quirks
   - Decisions and the reason behind them
   - Project preferences the user stated
3. Skip anything trivial, already saved, or true only for today's task.
4. Present a short numbered list. For each item give the lesson, the file it would go in, and whether that file is new or updated. Keep it to the strongest few. If nothing is worth saving, say so and stop.
5. Wait for the user to approve items by number.
6. Write only the approved items, then update `brain/index.md`.

If a lesson would work better as a test, lint rule, or script, say so as a suggestion. Don't build it unless the user asks.

## Finish with

- Files created or updated, one line each
- Anything suggested but not done
