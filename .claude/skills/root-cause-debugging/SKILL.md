---
name: root-cause-debugging
description: Systematic debugging that finds and removes the root cause of a bug instead of patching the symptom. Use this whenever fixing a bug, chasing an error or stack trace, dealing with a crash, exception, failing test, or unexpected/wrong behavior — any time code isn't doing what it should. Use it even when the fix looks obvious, since the obvious fix is often a band-aid that hides the real cause and creates more bugs later. Triggers on debugging, error fixing, "why is this broken", "this isn't working", "it crashes", regressions, and "it worked before".
---

# Root-Cause Debugging

When an error shows up, the instinct is to make it go away — wrap it in a try/catch, drop in a null check, bump a timeout. The red text disappears and it feels fixed. But the cause is still there. Each patch is tape over a symptom, and tape holds until something shifts — then everything resting on it fails at once, with the real bug buried under the patches that hid it.

This skill exists to break that reflex. The job is not to make the error disappear. The job is to understand why it happens and remove the cause.

**Core rule: understand the bug before you fix it. Fix the root, not the symptom.**

## 1. Triage first

Not every bug needs the full process. Match the effort to the problem.

- Obvious cause you can see directly — a typo, wrong variable, off-by-one, missing import. Fix it and move on. No investigation needed.
- Cause you don't understand — a crash you can't explain, a bug that comes and goes, something that worked before and doesn't now, behavior that makes no sense. These get the full process below, and the checkpoint before any fix.

Not sure which? Treat it as the second kind. Over-investigating a simple bug costs a minute; patching a complex one blind costs a pile of hidden problems.

Some bugs resist even the full process — flaky tests, race conditions, failures only in production, third-party or config issues. For those, read `references/hard-bugs.md` for the fastest first move before starting the trace.

## 2. Understand it — before you touch any code

**Read the whole error message.** All of it. The instinct is to skim the first line and jump to a fix, but the answer is often further down — the "caused by" chain, the real line number, the actual exception under the wrapper.

**Know what it's supposed to do.** A bug is a mismatch between what the code does and what it's meant to do. If you're not clear on the expected behavior, you can burn time chasing the "cause" of something that isn't actually wrong. State the expected result and the actual result before going further.

**Explain why it happens in plain words.** Before writing a single line, say what is actually going wrong and why — the mechanism, not the location. "It crashes on line 40" is not understanding. "The list is empty because the API returned no results, and the code assumes at least one item" is understanding. If you can't explain it clearly, you don't understand it yet, and you're not ready to fix it. This is the most important step in the whole skill.

**Confirm it — don't fix a guess.** It's easy to invent a plausible cause, patch it, and move on while the real bug survives with new code on top. Prove the cause first, with real evidence: reproduce it, add a log/print and read the actual values, step through with a debugger, or check traces and metrics. In a large system where you can't reproduce it locally, instrumentation — logs, traces, a profiler — is often the only way to see what's really happening. Look at the real thing before you touch code.

**It's not always the code.** Many failures come from outside the source — a config value, an env var, a dependency upgrade, a deploy, a stale cache, a version mismatch. Before assuming the code is wrong, check whether the environment is. This is especially likely when nothing in the code changed but the behavior did.

**Check what recently changed.** If it worked before and broke now, something changed to break it. Recent commits are often the fastest path to the cause — `git log` and `git blame` on the failing area, plus lockfiles, config, and deploy history. This step gets skipped almost every time; the reflex is to read code from scratch. Check the history first.

**Trace back to where it started.** Where the code crashes is almost never where the bug is. A crash from a null value is the result; the bug is wherever that value was allowed to become null. Follow the bad state backward to its origin and fix it there — at the source, not where it blew up.

## Checkpoint — write this down before any fix

For anything past triage, put these four in your response before writing code. If you can't fill them in, you don't understand the bug yet — keep going in step 2.

1. **Expected vs actual** — what it should do, what it does instead.
2. **Mechanism** — X becomes Y because Z, in plain words.
3. **Evidence** — how you confirmed it: the repro, the log output, the git blame, the trace. Not "I think."
4. **Fix type** — real fix, needed guard, or band-aid (defined below).

This is the line between describing good debugging and doing it. The tape reflex hits hardest under time pressure, which is exactly when this step gets skipped — so it's not optional.

## 3. Fix it

**Name the fix honestly** — it's one of three:

- **Real fix** — the root cause is gone. The goal.
- **Needed guard** — the state you're handling is genuinely allowed to happen, so handling it is correct, and the real bug was assuming it couldn't. A null check is only a band-aid if the value was *never supposed* to be null there; if missing data is valid, the guard *is* the right fix. The deciding question: is this state supposed to be possible? If yes, guard it. If no, you have a broken invariant — fix the source instead.
- **Band-aid** — you're hiding the symptom without removing the cause.

Naming it forces you to see what you're doing. Most tape gets added by never stopping to ask which of these you're writing.

**If it has to be a band-aid, comment it.** Sometimes it's the right call — a real deadline, a bug in a library you don't control, a root cause that isn't clear yet. When you use one, write a comment saying why and what the real problem is. Tape is invisible until it fails; a commented band-aid can be found and removed later.

**Isolate while investigating, then make the smallest complete fix.** While you're still finding the cause, change one thing at a time — if you change five things and the bug disappears, you don't know which one did it, and the other four might be new bugs. Once you know the cause, make the smallest fix that fully removes it. "Smallest" doesn't mean fewest files: a real fix might touch the schema, the API, the frontend, and their tests together. It means no change wider than the root cause requires.

**Fix the whole class, not just this spot.** If a value can be null here, it can be null everywhere else it's used the same way. Once you understand the cause, find every place it can fire and handle them all — a real fix removes the category, not just the one input that tripped it.

**If a fix doesn't work, undo it before trying the next.** This is how the pile builds: A fails, B goes on top, then C, and now three broken attempts are tangled together. Revert a failed attempt before trying another.

**No lazy tricks.** These hide the error instead of fixing it:

- empty catch blocks that swallow the error
- silencing type errors (`any`, `@ts-ignore`) instead of fixing the type
- adding a sleep to "fix" a race condition
- bumping a timeout to hide something slow or stuck
- blind retries over a real failure
- commenting out or deleting the failing test
- hardcoding a value to make the test pass

Reaching for one of these is the signal you're taping, not fixing.

## 4. Prove it

**Add a test that would have caught this bug.** A real fix comes with proof: a test that fails on the old code and passes on the fixed code. It turns "I think it's fixed" into evidence and stops the bug from quietly coming back.

**Check that nearby working things still work.** A fix can break what's next to it. Make sure the things around your change still do what they did before — not just the one thing that was broken.

## 5. Know when to stop

If you've dug for a while and you're just guessing now, stop. Flailing makes it worse. Say what you found, what you ruled out, and where you think the problem is, then ask. "Here's what I know and here's where I'm stuck" is far more useful than another blind attempt.

## Example: symptom vs root

A function crashes with `cannot read property 'name' of undefined` on `user.name`.

- **Tape:** wrap it — `if (user) { ... }` or `user?.name`. The crash stops, but why was `user` undefined? Still unknown, and the next line that touches it fails too.
- **Root fix:** trace back. `user` came from `findUser(id)`, which returned undefined because the `id` was wrong — built from a mistyped field in the caller. Fix the `id` at the caller. Now `user` is never undefined here, and every other caller of `findUser` with that id is fixed too.
- **Or the guard is the right fix:** if a user genuinely can be missing — deleted account, optional lookup — then handling the absence *is* the fix, and the bug was assuming they'd always be there. Which one applies depends on whether a missing user is supposed to be possible.

Same crash, different roots. The point isn't "never guard" — it's knowing which one you're doing and why.
