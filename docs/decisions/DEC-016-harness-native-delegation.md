---
insight:
  id: DEC-016
  type: decision
  confidence: 0.6
status: accepted            # proposed | accepted | superseded
created_at: 2026-12-28
deciders: [jysf, claude]
supersedes: null
superseded_by: null
affected_scope:
  - "variants/*/AGENTS.md"
  - "variants/*/guidance/agents/*.md"
  - "variants/*/guidance/toolchain-brief.md"
  - "variants/*/projects/_templates/handoff.md"
  - "variants/*/.claude/agents/*.md"
  - "variants/*/.claude/settings.json"
  - "variants/*/.gitignore"
  - "scripts/init.sh"
  - "scripts/validate.sh"
tags: [architecture, delegation, sub-agents, tools, permissions, harness]
---

# DEC-016: delegated agents get their tools from committed harness config, not from prose

> **This is the template's own decision log** (meta). **Status: accepted
> 2026-12-28. Phase 1 shipped in v0.6.62:** scratch in `.scratch/`, rule 6,
> rule 2 rewritten as "isolated or sequential", and the Claude sub-agent
> handback exception, in both variants. **Phases 2 and 3 are not built.**
> It amends [DEC-004](DEC-004-subagent-execution-mode.md): it replaces the
> deferred Phase 3, rewrites rule 2, adds a rule 6, and corrects the handback
> flow that [DEC-013](DEC-013-delegated-cost-handback.md) describes for Claude
> sub-agents. It does not change DEC-004's rules 1, 3, 4 or 5. They get a
> mechanism instead of a paragraph.

## Context

**What the template ships for tool access today: nothing.** `just init` copies
no `.claude/` directory. There are no agent definitions, no shared
`settings.json`, no hooks, no skills and no `.mcp.json`. A delegated agent's
tools come from the Claude Code harness and the user's global setup. The
template's only lever is prose: DEC-004's five rules in `AGENTS.md`, and three
reviewer briefs in `guidance/agents/` that are pasted into prompts.

**What the instances did with that** (measured 2026-12-28 from the main and
`subagents/` transcripts under `~/.claude/projects` for all 9 instances in
`docs/harvests/instances.md`. Denials were classified by matching error text,
so the counts are close, not exact):

| Instance | `Agent` calls | `model` set | `isolation: worktree` | Sub-agent tool denials |
|---|---|---|---|---|
| diamond-exif | 344 | 340 | 92 | ~690 |
| crustyimg | 52 | 21 | 0 | 9 |
| bragfile000 | 52 | 0 | 37 | 5 |
| irradiance | 37, plus 387 session starts | 1 | 1 | 3 |
| zany | 17 | 17 | 0 | 0 |
| standup | 29 | 28 | 0 | 2 |

rspeed, skillport and grebe have 0, 1 and 3 sessions, so they are not evidence
either way.

Six findings, each with its count:

1. **Scratch paths outside the worktree.** diamond-exif had 451 sub-agent calls
   refused with "This agent is isolated in the worktree…". 140 of its 344
   dispatch prompts sent the sub-agent to scratch under `/private/tmp`. The
   template never says where a delegated agent's scratch goes, so every
   orchestrator invents a place, and worktree isolation refuses it.
2. **Waiting by `sleep`.** More than 30 calls of the form `sleep N; cat log`
   were blocked across diamond-exif, irradiance and crustyimg. diamond-exif's
   sub-agents found `Monitor` on their own (1,266 calls) and `TaskStop` (108).
   Nothing in the template points at either.
3. **Rule 3 is followed in some repos and ignored in others.** bragfile set a
   model on 0 of 52 calls and crustyimg on 21 of 52. irradiance already had to
   correct its `tier_map` once, after a build ran on Opus while the map said
   Sonnet (comment in its `.repo-context.yaml`, 2026-08-18).
4. **Rule 5 rarely reaches the agent.** 62 of 344 diamond-exif dispatch prompts
   (18%) mention `toolchain-brief`. irradiance's brief has grown to 286 lines,
   against the template's 55.
5. **Rule 2 is broken in practice, and Phase 3 already exists.** diamond-exif ran
   282 background sub-agents, 92 of them isolated. The harness's `Agent` tool
   takes `isolation: "worktree"`, which is the mechanical per-agent worktree
   that DEC-004 deferred as "bash-3.2 complexity". bragfile and diamond-exif
   already use it.
6. **The handback flow is described backwards for Claude sub-agents.**
   DEC-013 and `AGENTS.md` say the executing agent records a real
   `tokens_total`. A Claude sub-agent cannot see its own usage. The flow that
   happened: the sub-agent leaves `tokens_total: null` "with a note that you
   record the harness figure", and the orchestrator copies the figure from the
   `Agent` result. The data still comes out right (244 of 245 diamond-exif
   handbacks hold a number), but the documented flow is not the one used.

Two more findings are in the user's environment, not the template, and are
recorded so they are not mistaken for template defects. **A shell-rewrite hook
(RTK) clashes with auto mode:** about 140 calls failed with "a hook changed this
call's input". **Sub-agents almost never use the dedicated tools:** diamond-exif
sub-agents made 25,398 Bash calls and 3 Grep calls. Dedicated `Read`, `Grep`
and `Glob` calls skip both the hook and the classifier, so steering towards
them helps whatever the cause.

**The pattern behind these findings.** Every rule DEC-004 states in prose has
a harness surface that could carry it, and the template uses none of them.
`model:` in an agent definition carries rule 3. A `tools:` allowlist carries
"reviewers don't edit". A system prompt carries the toolchain brief and the
scratch rule. A committed `settings.json` carries the permission baseline that
each instance now builds one prompt at a time (crustyimg 182 allow rules,
bragfile 166, zany 111, many of them one-off absolute paths).

## Decision

**The template ships committed harness configuration for delegated cycles.
`AGENTS.md` stays the source of truth for what the rules are. The config is
how they reach an agent that never reads `AGENTS.md`.** Both variants, in
parity.

### 1. Agent definitions in `.claude/agents/`

Ship four definitions, generated from the existing briefs, not written beside
them:

| File | From | `tools:` | `model:` |
|---|---|---|---|
| `implementer.md` | AGENTS.md "During build" | full set | `tier_map.build` |
| `reviewer-correctness.md` | `guidance/agents/reviewer-correctness.md` | read-only + Bash | `tier_map.verify` |
| `reviewer-design.md` | `guidance/agents/reviewer-design.md` | read-only + Bash | `tier_map.verify` |
| `qa-close.md` | `guidance/agents/qa-close.md` | read-only + Bash | `tier_map.verify` |

A reviewer with no `Edit` or `Write` tool cannot casually "fix it while
reviewing", which moves the session-boundary argument in
`guidance/agents/README.md` from a request towards a default. **It is not a
hard limit:** Bash stays, because verify runs the gates, and the Claude Code
docs say plainly that an agent with Bash can still change files through it.
Frontmatter cannot restrict Bash per command (`disallowedTools:
Bash(git push *)` removes Bash entirely). A stronger limit needs a
`permissions.deny` rule in settings or a `PreToolUse` hook in the agent's
`hooks:`. Neither ships in Phase 2. Say so in the reviewer briefs rather than
imply more.

`implementer.md` also sets `isolation: worktree` in its frontmatter, so rule 2's
isolation stops depending on the orchestrator remembering the parameter. One
consequence to document: a sub-agent in a worktree loads `CLAUDE.md` from the
main checkout, not the worktree's copy. An edit to `AGENTS.md` on the feature
branch is not what the sub-agent reads.

Each system prompt is short and carries what currently depends on the
orchestrator's prompt: the scratch rule (§3), the wait rule (§4), "read the
handoff and `guidance/toolchain-brief.md` first" (rule 5), the handback format
(§5), and "prefer `Read`/`Grep`/`Glob` to shell equivalents".

**The reader ships with the field.** `just validate` warns when an agent
definition's `model:` disagrees with `.repo-context.yaml` →
`spec.agent.tier_map`. It does not refuse, because the open-set rule applies:
`--to` is a sanctioned per-handoff override. This is the check that would have
caught irradiance's 2026-08-18 mismatch.

### 2. A committed baseline `.claude/settings.json`

Allow rules for what every instance runs: `just *`, read-only `git`
(`status`, `log`, `diff`, `show`, `ls-remote`, `fetch`), and a stack test
command the instance fills in at `init`, as it fills the toolchain brief.
Nothing destructive and no `push`, so the user's own judgement stays on
anything outward-facing. `settings.local.json` keeps working for personal
additions. `template-update` treats the file as instance-owned after the first
copy, like `app.just`.

### 3. Scratch lives in the worktree

A git-ignored `.scratch/` at the repo root, which exists in every worktree.
One line in `AGENTS.md`, the handoff template and `implementer.md`. This
removes finding 1's 451 refusals at their source.

### 4. Rule 6 (new): wait with the harness, never with `sleep`

A long gate runs with `run_in_background` and is watched with `Monitor` (or
the harness's equivalent). Polling with `sleep N; cat` is blocked by the
harness and wastes a turn when it isn't.

### 5. Amendments to DEC-004 and DEC-013

- **Phase 3 is done by the harness.** Delegated build and verify use the
  `Agent` tool's `isolation: "worktree"`. No bash worktree manager is built.
  Open question #1 in DEC-004 is closed by this.
- **Rule 2 becomes "isolated or sequential".** Parallel delegated agents are
  fine if each one is isolated. A non-isolated agent keeps the old rule: one at
  a time, and no tree operations in the shared checkout until it reports.
- **The handback flow for Claude sub-agents, stated as it happens.** The
  sub-agent fills verdict, model and everything else in `handback:`, and leaves
  `tokens_total` null with `basis: agent-result`. The orchestrator copies the
  figure from the `Agent` result before `handback-sync`. (Phase 3's hook gets
  `agent_transcript_path`, so it could measure `basis: transcript` instead.) A non-Claude or
  separate-session agent that can see its own meter still fills it itself, as
  DEC-013 says. The rule "never estimate a delegated cycle" is unchanged.

### 6. A reconcile check that runs itself (optional, Phase 3)

DEC-004 judged a reconcile wrapper low-value. The evidence says the habit does
not hold without one. So Phase 3 wires a `SubagentStop` hook (matcher: the agent type) that calls
`just reconcile SPEC-NNN`. The hook input carries `cwd`, `agent_type`,
`agent_transcript_path` and `last_assistant_message`. The command reports,
against the handoff, whether the claimed commits are on the branch locally and
on `origin`, and whether `handback-sync --check` passes. The hook can block the
stop (`{"decision":"block","reason":…}`), which would send the agent back to
finish. **It does not block:** it returns its findings as
`additionalContext`, for the orchestrator to reconcile. Blocking an agent in a
loop it may not be able to leave is worse than a warning, and a dead agent is
already the failure the recovery procedure covers.

## What this does not decide

- **`sdt mcp serve`** stays where DEC-014 put it, as step 3 of that sequence.
  This DEC adds a reason to want it: agents would stop parsing Bash output that
  a rewrite hook can truncate. It does not move it earlier.
- **Skills for the cycle prompts** (`/design`, `/build`, `/verify`, `/ship` in
  place of pasting from `FIRST_SESSION_PROMPTS.md`). The corpus has 8 skill
  calls in total, which is no evidence either way. It goes on the roadmap as
  unearned.
- **A length cap on the toolchain brief.** That is N=1 (irradiance), so it is
  watched, not built.
- **Anything for the RTK hook.** That is the user's environment. The template
  only steers towards tools that avoid it.

## Phasing

- **Phase 1:** §3 scratch, §4 rule 6, §5 amendments. This is prose in both
  variants plus one `.gitignore` line, and it removes the two largest failure
  counts.
- **Phase 2:** §1 agent definitions with the `validate` reader, and §2
  `settings.json` with `init` filling the test command.
- **Phase 3:** §6 the reconcile hook.

## Assert in `test.sh`

- `validate` warns when `.claude/agents/implementer.md` has a `model:` that
  differs from `tier_map.build`, and stays silent when they match. This is a
  test of the reader, not of the file's presence.
- `init` writes `.claude/settings.json` with the instance's test command
  substituted, and `template-update` does not overwrite an edited copy.
- Both variants' reviewer definitions omit `Edit` and `Write` (parity), stated
  plainly as a check on config, not on behaviour.
- `.scratch/` is ignored in a scaffolded repo (`git check-ignore`).

## Open questions

1. ~~**Field names.**~~ **Answered 2026-12-28** from code.claude.com/docs
   (sub-agents, hooks, settings, permissions, worktrees). `tools`,
   `disallowedTools`, `model`, `permissionMode`, `hooks`, `skills`,
   `isolation: worktree` and others all exist. Unknown fields are **silently
   ignored**, so `validate` should warn on a field outside the documented set.
   Otherwise a typo is the "field with no reader" defect again.
2. ~~**Model ids or aliases?**~~ **Answered:** the `model:` field takes a full
   id (`claude-sonnet-5-5`), an alias, or `inherit`, so `tier_map` values go in
   unchanged and `validate` compares strings. One catch to document: the
   `Agent` call's own `model` parameter takes aliases only and **overrides** the
   definition, and so does `CLAUDE_CODE_SUBAGENT_MODEL`. An orchestrator that
   passes `model` defeats the definition. Rule 3 becomes "name the agent type
   and let its definition pick the model".
3. **Portability (DEC-005).** `.claude/` is Claude Code only. A non-Claude
   `to_agent` still gets the handoff, which stays the agent-agnostic contract.
   Is that enough, or does `docs/porting.md` need a "what you lose" line?
4. **Does a committed `settings.json` surprise a user** who keeps permissions
   strict? Partly answered: the docs say a committed file's `allow` rules take
   effect only after the user trusts the workspace, and lists merge across
   scopes. So the baseline cannot widen anything silently. A line at `init`
   saying it was written is still worth having.
