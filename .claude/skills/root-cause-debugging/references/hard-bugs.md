# Hard bugs — targeted first moves

The main process assumes you can see the bug and trace it. Some bugs resist that: they vanish when you look, only happen in production, or come from outside your code. For these, start with the first move here before running the full trace — it saves the most time. The core rule still holds: understand before you fix.

## Flaky / intermittent test (passes sometimes, fails sometimes)
Almost always shared state, timing, or test ordering. First move: run it alone and in a loop (say 50 times). If it fails alone, the test itself is wrong. If it only fails alongside others, it's shared state — a leaked global, a shared DB row, order dependence between tests. Do not "fix" it by adding a retry; that hides a real bug.

## Race condition / async ordering
The bug depends on which of two things finishes first. First move: don't guess the interleaving — add timestamped logs at the points that race and look at the real order across several runs. Common roots: a missing `await`, unguarded shared state, assuming a callback ran before it actually did. A sleep that "fixes" it is proof it's a race, not a fix.

## Works locally, fails in production (or the reverse)
The code is the same; the environment isn't. First move: diff the environments before reading code — env vars, config values, dependency versions, data volume, secrets, feature flags, runtime/OS version. The bug usually lives in that diff, not the source.

## Third-party API / external service
First move: log the exact request you sent and the exact raw response you got back. Most "their API is broken" bugs turn out to be a wrong parameter, an auth or scope problem, a rate limit, or an assumption about the response shape that isn't always true. Confirm what actually went over the wire before blaming them or yourself.

## Config / dependency / deploy drift
Something changed outside the code. First move: check what shipped — a dependency upgrade, a config change, a deploy, a schema migration, a cache that's now stale. Run `git log` on lockfiles and config and check the deploy history before reading application code.

## Heisenbug (changes or disappears when you add logging or a debugger)
The act of observing is changing the timing or state. Usually a race, an uninitialized value, or behavior that depends on compiler/runtime optimization. First move: capture state without changing timing — log to a buffer and print it after the fact, or record and inspect later, instead of a breakpoint that pauses execution.

## No tests / unfamiliar or legacy code
First move: before changing anything, pin the current behavior with a characterization test — a test that captures what the code does now, even if part of that is the bug. It gives you a safety net so your fix doesn't silently break something else that depends on the old behavior. Then debug normally.

## Performance / resource (leak, slowdown, memory growth)
Don't guess where it's slow. First move: measure — a profiler, timing around the suspects, or watching memory over time. The bottleneck is very often not where it feels like it should be. Fix the measured cause, not the suspected one.
