# Memory kills while sessions run — in progress

- **status:** in progress (steps 1–3 done 2026-12-24; step 4, a week's check, is due 2026-12-31)
- **goal:** Running out of memory never ends VS Code and the sessions in it, and a command that hits its own cap raises no "Memory Shortage Avoided" popup.
- **non-goals:**
  - Turning KDE's notifier off. It would hide a real shortage in any other app.
  - `systemd-oomd`, `earlyoom` or more swap. Steps 1 and 2 make the kernel's own killer pick well, and swap was already full at all three real kills.
  - A smaller test build for the kit, whose tests are one compiler of up to 7.1 GB. Step 4 says when to try it.
- **files to touch:**
  - Step 1, outside the repo: `~/.config/systemd/user/app-com.microsoft.VSCode-.scope.d/10-oom.conf` and `~/.config/systemd/user/app-com.microsoft.VSCode@.service.d/10-oom.conf` (new).
  - Step 2, outside the repo: `~/.local/bin/rustc-first` and `~/.cargo/config.toml` (new).
  - Step 3, which is Step 1 of Sexton's step 8e: `scripts/capped.py`, `scripts/test-capped.py` (new), `justfile`, `AGENTS.md`, `docs/validation.md`, that step's plan, `ROADMAP.md`.
  - Step 4: this plan (deleted).
- **ordered steps:** (1) VS Code outlives a kill inside it; (2) the kernel takes a compiler first; (3) `just capped` raises no popup and its default fits the builds; (4) a week's check, then close.
- **done-when:** each step's done-when passes, and Step 4 finds no VS Code unit ended for memory.

## Context digest

KDE's notifier (`oom_notifier`, in `plasma-workspace`) shows the same text for every scope or service that systemd marks `oom-kill`, whatever the cause. From 2026-12-01 to 2026-12-24 at 21:35 local time, the journal holds 19 of them, of three kinds:

| Kind | Count | Cause | Harm |
|---|---|---|---|
| A test of the cap tool | 7, all on 12-24 from 21:18 | Step 8e's prototype fills 400 MB under a 64 MB cap on purpose | The popup alone: 11 GB was available two minutes after the last |
| A build over its own cap | 9, 12-13 to 12-23 | One to six compilers needing 5.4–10.5 GB under caps of 4–9 GB | That build failed |
| The machine out of memory | 3: 12-06 02:46, 12-13 15:40 and 18:38 | RAM and all 10 GB of swap full | VS Code and every session in it ended, each time |

Why the third kind took VS Code with it:

- Its units had systemd's default, `OOMPolicy=stop`: one process killed inside one stops the rest. At 15:40 the kernel took a `rustc`, and systemd then stopped VS Code.
- What Claude starts inherits VS Code's `oom_score_adj` of 200, so the kernel takes the largest process of either. At 18:38 that was the extension host, 3.3 GB with its swap against 2.8 GB for the largest `rustc`.
- About 70 % of build commands since 12-18 (677 of 942, matched by pattern in the transcripts) ran with no cap, in VS Code's own scope. A rule that each session must remember does not hold, so Steps 1 and 2 work without one.

## Step 1: VS Code outlives a kill inside it (done)

`OOMPolicy=continue` for both units VS Code runs in: under `[Scope]` for the scope, which holds the editor, its terminals and the agents, and under `[Service]` for the service, which holds its windows, whose score of 300 puts them ahead of anything else their size. Then `systemctl --user daemon-reload`; without it the files do nothing.

The draft named the service `app-code@`. That was its name up to VS Code's update of 2026-12-06; since then it is `app-com.microsoft.VSCode@`, and the old one is not installed.

- **Trade:** a real shortage that kills something inside VS Code raises no popup any more; it shows as a failed build, or as VS Code offering to restart the part it lost.
- **Not covered:** a session run from a terminal, which needs the same file under the terminal's unit name.
- **Undo:** delete both files and reload.

## Step 2: The kernel takes a compiler first (done)

`~/.cargo/config.toml` names `~/.local/bin/rustc-first` as `build.rustc-wrapper`: it sets its own `oom_score_adj` to 1000 and becomes the compiler, whose linker inherits it. It covers every cargo build of this user, capped or not.

- **Not covered:** the doctests, whose compilers `rustdoc` starts itself: 0.7 GB at most, for seconds. A repo that sets a `rustc-wrapper` of its own, as the comment on sccache in this one's `.cargo/config.toml` offers, replaces it.
- **Undo:** delete `~/.cargo/config.toml` first, then the wrapper: cargo finds no compiler while the file names one that is gone.

## Step 3: `just capped` raises no popup, and its default fits the builds (done)

The four changes asked of `just capped`, all in it: the scope under `OOMPolicy=continue`; no pass for a command that lost a process, whatever it says; 12 GB and four cargo jobs by default; and [validation](../validation.md#edit-loop-and-handoff) and `AGENTS.md` sending heavy builds through it.

## Step 4: A week's check, then close

On or after 2026-12-31:

```sh
journalctl --user --since "2026-12-25 01:00" --no-pager -o short-iso --grep "Failed with result 'oom-kill'|OOM killer killed"
```

- **Done-when:** no line says `Failed with result 'oom-kill'`, each of which is a popup, and none says that VS Code ended. This plan is then deleted.
- **A `killed some processes` line** that names a `tungsten-capped-…` scope is a test, or a build whose cap was too low: name its command from `target/capped/`. One that names a VS Code unit is a build that ran outside `just capped` and that Steps 1 and 2 caught.
- **If a scope typed by hand still raises popups** (`run-….scope`): the same `[Scope]` file under `run-.scope.d/` covers them all.
- **If builds still reach 12 GB:** measure the kit's test build with `debug = "line-tables-only"` against today's full debug info, by the scope's `MemoryPeak`, and keep it only for a clear drop. It costs a debugger its variables; backtraces keep their line numbers.

## Evidence log

| Step | Date | Verdict | Key numbers | Paths |
|---|---|---|---|---|
| 1 | 2026-12-24 | done | VS Code's three running units read `continue` after the reload, with no restart. A 400 MB hog in a throwaway scope and in a throwaway service, both under VS Code's own names and a 64 MB cap: the hog was killed, the rest of its unit ran on, no unit failed and no popup reached the notification bus | the two files |
| 2 | 2026-12-24 | done | While `just check` built 22 crates, every compiler and linker cargo started ran at 1000, the editor and its agents at 200 and 300; the five compilers at 200 were the doctests'. `just lint` recompiled nothing after the wrapper went in | the two files |
| 3 | 2026-12-24 | done | `test-capped.py`: 15 cases in 7.6 s, two of them real kills, no popup and no unit failed. `just capped just check` with those 22 crates to build: exit 0 after 234 s, 7,589 tests passed, nothing killed; the scope peaked at 12.0 GB with its page cache, the largest compiler at 3.1 GB, and 7.6 GB of the machine stayed free | `scripts/capped.py`, `target/capped/` |
