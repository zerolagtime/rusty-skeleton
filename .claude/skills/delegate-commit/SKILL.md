---
name: delegate-commit
description: Hand one commit to a cheaper subagent in its own worktree and review what comes back. Use when the plan has a well-specified commit to make and delegating is wanted; do small or exploratory changes directly.
---

# Delegate one commit

## When to delegate

Delegate a commit when its behaviour can be stated exactly. Do it yourself when the change
is a few lines, or when you would be discovering the design while writing it.

## Brief

Fill in `docs/templates/subagent-brief.md`. The agent knows only what the brief says, so:

- give the reason, with the evidence;
- name files, functions and default values;
- list the tests to write and the documentation files to update;
- name files it must not touch if another agent is working there;
- list the checks to run.

Start it in its own worktree. At most two agents at once. Never point a second agent at a
worktree whose first agent has not finished.

## Review

Work through `docs/templates/review-checklist.md`. In short:

1. Read the changed lines of source and tests. Do not rely on the report.
2. Look for loosened assertions, tests changed to match a bug, missing tests, new
   `#[allow]`, skipped documentation, and things nobody asked for.
3. Rebase on main and rerun lint, tests, the pre-push stage and `--smoke-test`.
4. Fix small things yourself and amend. Send large things to a fresh agent with a more
   exact brief.

## Merge

Fast-forward main, remove the worktree and its branch at once (each holds a build
directory of several gigabytes), and report to the person what was built and that it has
been tested in simulation only until a field test says otherwise.
