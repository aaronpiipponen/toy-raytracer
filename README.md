<h1 align="center">toy-raytracer</h1>

<p align="center">
  A small Rust raytracer that three AI plan orchestrators built in parallel, as the test project of
  my-workflow.
</p>

---

**Contents**

- [Why it exists](#why-it-exists)
- [What is in the repository](#what-is-in-the-repository)
- [The runs](#the-runs)
- [Run your own copy](#run-your-own-copy)

## Why it exists

[my-workflow](https://github.com/aaronpiipponen/my-workflow) can run several plan orchestrators at
once. Each one is an AI chat session that owns one plan, and each plan works on its own git branch.
A coordinator watches the plans. When two of them are about to change the same code, it stops both
and has them agree on one design first, so their branches merge without surprises.

To test that, the workflow needs a real project that a run can finish in a few hours and in which
three plans edit the same files. This repository is that project. It is a raytracer described by
the fourteen requirements in `docs/requirements.md`. Three plans extend a small starting program:
one adds materials, one adds geometry and one adds the output. AI agents write every phase.

## What is in the repository

- `src/` holds the raytracer: the camera and ray, the hit record, spheres, planes and triangles,
  three materials, a seeded random generator, a hand-written PNG writer, a PPM writer and the
  command line.
- `docs/` holds `requirements.md`, which states what the program does, and the other pages that
  document it as the latest run wrote them.
- `README-RUN.md` is the program's own README, with its logo, as the latest run left it.
- The runs and the starting state they begin from are branches, listed below.

## The runs

Each run is recorded as a set of branches:

| Run | Code | The run's README |
|---|---|---|
| rt-baseline-deepseek-v4.1-flash-001 | [rt-baseline-deepseek-v4.1-flash-001/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-deepseek-v4.1-flash-001/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-deepseek-v4.1-flash-001/main/README.md) |
| rt-baseline-muse-ember-1.1-001 | [rt-baseline-muse-ember-1.1-001/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-001/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-001/main/README.md) |
| rt-baseline-muse-ember-1.1-002 | [rt-baseline-muse-ember-1.1-002/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-002/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-002/main/README.md) |
| rt-baseline-muse-ember-1.1-003 | [rt-baseline-muse-ember-1.1-003/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-003/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-003/main/README.md) |
| rt-baseline-muse-ember-1.1-004 | [rt-baseline-muse-ember-1.1-004/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-004/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-004/main/README.md) |
| rt-baseline-muse-ember-1.1-005 | [rt-baseline-muse-ember-1.1-005/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-005/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-005/main/README.md) |
| rt-baseline-muse-ember-1.1-006 | [rt-baseline-muse-ember-1.1-006/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-006/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-006/main/README.md) |
| rt-baseline-muse-ember-1.1-007 | [rt-baseline-muse-ember-1.1-007/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-007/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-007/main/README.md) |
| rt-baseline-muse-ember-1.1-008 | [rt-baseline-muse-ember-1.1-008/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-008/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-008/main/README.md) |
| rt-baseline-muse-ember-1.1-009 | [rt-baseline-muse-ember-1.1-009/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-009/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-009/main/README.md) |
| rt-baseline-muse-ember-1.1-010 | [rt-baseline-muse-ember-1.1-010/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-010/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-010/main/README.md) |
| rt-baseline-muse-ember-1.1-011 | [rt-baseline-muse-ember-1.1-011/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-011/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-011/main/README.md) |
| rt-baseline-muse-ember-1.1-012 | [rt-baseline-muse-ember-1.1-012/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-012/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-012/main/README.md) |
| rt-baseline-muse-ember-1.1-013 | [rt-baseline-muse-ember-1.1-013/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-013/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-013/main/README.md) |
| rt-baseline-muse-ember-1.1-014 | [rt-baseline-muse-ember-1.1-014/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-014/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-014/main/README.md) |
| rt-baseline-muse-ember-1.1-015 | [rt-baseline-muse-ember-1.1-015/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-015/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-015/main/README.md) |
| rt-baseline-muse-ember-1.1-016 | [rt-baseline-muse-ember-1.1-016/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-016/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-016/main/README.md) |
| rt-baseline-muse-ember-1.1-017 | [rt-baseline-muse-ember-1.1-017/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-017/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-017/main/README.md) |
| rt-baseline-muse-ember-1.1-018 | [rt-baseline-muse-ember-1.1-018/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-baseline-muse-ember-1.1-018/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-baseline-muse-ember-1.1-018/main/README.md) |
| rt-deepseek-v4.1-flash-001 | [rt-deepseek-v4.1-flash-001/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-001/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-deepseek-v4.1-flash-001/main/README.md) |
| rt-deepseek-v4.1-flash-002 | [rt-deepseek-v4.1-flash-002/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-002/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-deepseek-v4.1-flash-002/main/README.md) |
| rt-deepseek-v4.1-flash-003 | [rt-deepseek-v4.1-flash-003/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-003/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-deepseek-v4.1-flash-003/main/README.md) |
| rt-deepseek-v4.1-flash-004 | [rt-deepseek-v4.1-flash-004/main](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-004/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-deepseek-v4.1-flash-004/main/README.md) |
| rt-deepseek-v4.1-flash-005 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-005/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-005/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-deepseek-v4.1-flash-005/parallel/main/README.md) |
| rt-deepseek-v4.1-flash-006 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-006/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-006/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-deepseek-v4.1-flash-006/parallel/main/README.md) |
| rt-deepseek-v4.1-flash-007 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-007/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-007/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-deepseek-v4.1-flash-007/parallel/main/README.md) |
| rt-deepseek-v4.1-flash-008 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-008/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-008/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-deepseek-v4.1-flash-008/parallel/main/README.md) |
| rt-deepseek-v4.1-flash-009 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-009/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-deepseek-v4.1-flash-009/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-deepseek-v4.1-flash-009/parallel/main/README.md) |
| rt-muse-ember-1.1-001 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-001/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-001/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-001/parallel/main/README.md) |
| rt-muse-ember-1.1-002 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-002/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-002/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-002/parallel/main/README.md) |
| rt-muse-ember-1.1-003 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-003/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-003/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-003/parallel/main/README.md) |
| rt-muse-ember-1.1-004 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-004/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-004/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-004/parallel/main/README.md) |
| rt-muse-ember-1.1-005 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-005/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-005/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-005/parallel/main/README.md) |
| rt-muse-ember-1.1-006 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-006/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-006/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-006/parallel/main/README.md) |
| rt-muse-ember-1.1-007 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-007/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-007/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-007/parallel/main/README.md) |
| rt-muse-ember-1.1-008 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-008/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-008/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-008/parallel/main/README.md) |
| rt-muse-ember-1.1-009 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-009/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-009/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-009/parallel/main/README.md) |
| rt-muse-ember-1.1-010 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-010/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-010/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-010/parallel/main/README.md) |
| rt-muse-ember-1.1-011 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-011/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-011/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-011/parallel/main/README.md) |
| rt-muse-ember-1.1-012 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-012/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-012/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-012/parallel/main/README.md) |
| rt-muse-ember-1.1-013 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-013/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-013/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-013/parallel/main/README.md) |
| rt-muse-ember-1.1-014 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-014/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-014/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-014/parallel/main/README.md) |
| rt-muse-ember-1.1-015 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-015/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-015/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-015/parallel/main/README.md) |
| rt-muse-ember-1.1-016 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-016/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-016/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-016/parallel/main/README.md) |
| rt-muse-ember-1.1-017 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-017/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-017/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-017/parallel/main/README.md) |
| rt-muse-ember-1.1-018 | [serial](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-018/serial/main) and [parallel](https://github.com/aaronpiipponen/toy-raytracer/tree/rt-muse-ember-1.1-018/parallel/main) | [README](https://github.com/aaronpiipponen/toy-raytracer/blob/rt-muse-ember-1.1-018/parallel/main/README.md) |

`main` holds the latest run's code, this README and `README-RUN.md`. Each baseline is recorded under
its own number as `rt-baseline-<model>-<n>/main`, listed first in the runs table, and never becomes `main`.

- **baseline** is one plain session with no workflow plugin that works through the whole job from
  `toy/baseline/plans.md`.
- **run001** tested the connections with two plain chat sessions instead of real orchestrators:
  linking them to the coordinator, holding both at an overlap and settling it in a channel between
  them.
- **run002** ran three real plan orchestrators and the coordinator. One pair of plans was held and
  settled on one shared design, and three releases merged into `main`.
- **run003** was the full test: three plan orchestrators, three releases and a hotfix release that
  wrote the program's documentation and README. The orchestrators ran in autonomous mode, which
  means they decided inside their plan's scope without waiting for a person, and a driving agent
  answered their questions. The coordinator settled three held pairs, and a lock on a shared
  resource was tested by hand.
- **run004** repeated the full test with `toy/drive.py` starting the sessions, so a person only
  answered their questions. It found four defects in the workflow, which the report on the runs in
  [my-workflow](https://github.com/aaronpiipponen/my-workflow) describes. It ended with three
  releases merged and a documentation hotfix.
- **run005** was the first pair: a serial and a parallel half started together, with only the run
  command answering the sessions. It stalled after 19 minutes, when a held plan used up its replies
  while it waited for its partner, so no release ran.
- **run006** was the second pair and completed both halves with the same seed. Each half merged
  three releases and a documentation hotfix, and the parallel half finished 43 minutes sooner.

The work in every run used DeepSeek V4.1 Flash on its `low` variant. The coordinator of run004
started on `max` and was switched to `low`.

### Branches

```text
main                         the latest run's code, this README and README-RUN.md
rt-baseline-<model>-<n>/main  a baseline run
rt-<model>-001/*             the first run, branch by branch
rt-<model>-002/*             the second run, branch by branch
rt-<model>-003/*             the third run, branch by branch
rt-<model>-004/*             the fourth run, branch by branch
rt-<model>-<n>/serial/*      a pair's serial half, branch by branch (run005 and run006)
rt-<model>-<n>/parallel/*    a pair's parallel half, branch by branch (run005 and run006)
seed/*                       the starting state every run begins from
```

Each half of a pair holds its `main`, `plan-a`, `plan-b`, `plan-c` and `workflow` branches. The
`workflow` branch is that half's workspace root: the three plans, their scoping, the coordinator's
state and the shared designs. The transcripts of the top-level sessions, the coordinator's included,
are on `main` with the project, and each plan worktree's transcripts are on that plan's branch. The
first four runs hold their branches directly under the run number. The baseline holds `main` with
its project and transcripts. The `seed/*` branches hold the same branches for the start: the project
before any plan ran, and the workspace with the three plans scoped and each plan's first phase
detailed and audited.

### How a run works

1. One pair of workspaces is created. Each half is a fresh workspace cloned from `seed/workflow`,
   and a bare repository built from `seed/main`, `seed/plan-a`, `seed/plan-b` and `seed/plan-c`,
   each with its own worktree.
2. The run command starts both halves in two threads so their sessions start in the same minute.
   The serial half starts one plan orchestrator at a time with no coordinator. The parallel half
   starts three plan orchestrators with `/plan`, each in its plan's worktree in autonomous mode, and
   links each to the coordinator. When two plans may touch the same code, the coordinator starts a
   conflict investigator and holds both plans before the overlapping phase.
3. Each held pair agrees on one shared design. Each plan writes its own resolution phase from it,
   and both plans continue. A plan takes a lock when its work needs a shared resource.
4. A half starts each plan's release in turn, in the order plan-c, plan-b, plan-a in the parallel
   half and plan-a, plan-b, plan-c in the serial half. A release merges its branch into the half's
   `main`, settles conflicts with the shared designs and runs the checks. Each release archives its
   own plan.
5. The run command starts a hotfix release in each half's `main`, which writes the program's
   documentation and its README with a logo, and ends with the line `HOTFIX COMPLETE`.
6. The run's branches are recorded as `rt-<model>-<n>/serial/*` and `rt-<model>-<n>/parallel/*`, and `main` is
   rebuilt from the parallel half with this README, and the program README renamed to
   `README-RUN.md`. A stalled pair leaves `main` as it was.

`toy/run.py` drives both halves through `toy/drive.py`, its internal helper. It types everything a
person would, answers a session from the state on disk once every session below it has stopped, and
stops both halves when a session reaches its reply limit. The requirements, the toy harness and the report on the runs live in
[my-workflow](https://github.com/aaronpiipponen/my-workflow).

## Run your own copy

```bash
git clone --branch main https://github.com/aaronpiipponen/toy-raytracer
cd toy-raytracer
cargo run --release
```

The default run writes `render.png` beside the program. The command-line options and their defaults
are in [README-RUN.md](README-RUN.md).
