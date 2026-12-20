# Design

## Context

See proposal.md for motivation. `openspec/specs/` is empty. The desktop window and four apps already behave as described in the delta specs. The app interfaces match the copies in the Cloud OS repo, and this suite keeps its own data and license settings. OpenSpec skills currently live only in the machine home folder, which this Cursor checkout does not load.

## Goals / Non-Goals

**Goals:**
- Land current suite behavior as main specs, without changing the running product.
- Make the skill files part of the repository so Cursor can invoke them from this checkout.
- Give later proposals a short set of constraints that the code does not state by itself.

**Non-Goals:**
- Adding the Cloud OS panel, Docker hosting, or remote sync.
- Rewriting the suite or the apps.
- Recording every historical commit as its own archived change.

## Decisions

- Specify current behavior, not the longer product vision. Alternatives considered: leave specs empty until the next feature, or copy `CONTEXT.md` into specs. This change backfills because the request asked for the existing system to be specified, and unbuilt ideas stay out.
- Use one flat capability per user-facing area. The four apps use the same capability names as the Cloud OS specs, because the behavior is the same even though each repository keeps its own copy.
- Install skills with project scope for Cursor, so a checkout carries the skill files the browser session can load.
- Keep `config.yaml` context short: plain shadcn preset `buFzo9A`, Geist type and colors, square corners, no icons unless a control cannot be named, vim-style interaction, local data by default, and specs that describe behavior rather than file names.
- Apply does not edit product code. It checks each scenario against the current code and tests, installs the project skills, updates config, and stops. Archive then copies the deltas into `openspec/specs/`.

## Risks / Trade-offs

- [A baseline can freeze a bug as if it were intended] → Specs describe observed behavior. A later change modifies the requirement when the behavior should change.
- [The two app copies drift later] → Each repo's specs describe that repo. A shared change updates both.
- [Project skills drift from the installed CLI] → `openspec update` refreshes the committed skill files after a CLI upgrade.
