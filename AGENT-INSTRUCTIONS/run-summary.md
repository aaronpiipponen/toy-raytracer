# Run summary

Run: `parallel`

| Measure | Value |
|---|---|
| Model | opencode-go/deepseek-v4.1-flash#low |
| Started | 2026-12-06T03:05:14+02:00 |
| Stall | 2026-12-06T03:24:55+02:00 |
| Wall clock to the stall | 0h 19m 41s |
| Sessions | 24 |
| Uncached read tokens | 1404909 |
| Cached read tokens | 16706048 |
| Uncached write tokens | 371642 |
| Cached write tokens | 0 |
| Cost | $0.4838 |

| Session | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|
| Plan plan-a | 98521 | 2889728 | 37098 | 0 | $0.0457 |
| Plan plan-b | 95328 | 1748352 | 29286 | 0 | $0.0371 |
| Plan plan-c | 65699 | 986624 | 8506 | 0 | $0.0179 |
| Coordinator | 46258 | 1197440 | 11975 | 0 | $0.0177 |
| Investigate plan-a vs plan-b | 32741 | 119680 | 2550 | 0 | $0.0068 |
| Implement phase B1 | 48846 | 567552 | 6560 | 0 | $0.0130 |
| Implement phase C1 | 73389 | 1677312 | 23464 | 0 | $0.0301 |
| Implement phase A1 | 67011 | 1575936 | 15601 | 0 | $0.0241 |
| Re-investigate a/b after B1 start | 32668 | 151296 | 4785 | 0 | $0.0082 |
| Review phase B1 implementation | 39671 | 26368 | 8984 | 0 | $0.0114 |
| Review and advance B1 | 113423 | 1407104 | 41390 | 0 | $0.0461 |
| Review phase A1 implementation | 47183 | 26624 | 12138 | 0 | $0.0144 |
| Review plan-c phase C1 | 57465 | 27264 | 9543 | 0 | $0.0144 |
| Review and advance C1 | 97095 | 1079296 | 30131 | 0 | $0.0359 |
| Review final head A1 | 21364 | 52224 | 8326 | 0 | $0.0084 |
| Review and advance A1 | 69871 | 708352 | 25495 | 0 | $0.0279 |
| Audit B2 phase detail | 65986 | 72704 | 18522 | 0 | $0.0212 |
| Audit C3 phase specification | 43223 | 20480 | 28220 | 0 | $0.0235 |
| Delta re-audit B2 fixes | 38081 | 19968 | 5458 | 0 | $0.0090 |
| Implement phase C3 | 56008 | 1047936 | 6566 | 0 | $0.0155 |
| Review phase C3 | 41477 | 53248 | 4700 | 0 | $0.0092 |
| Review and advance C3 | 90262 | 1136000 | 20463 | 0 | $0.0292 |
| Detail resolution phases | 42931 | 114560 | 11220 | 0 | $0.0135 |
| Audit Z1 phase detail | 20408 | 0 | 661 | 0 | $0.0035 |

Stalled: `parallel` half at `plan plan-a` (session ses_db71dc99dffeCpsR2YVMekkO8h)

```text
The shared design is in place; plan-b's advancer is now writing the A2r resolution phase, and its handoff hasn't changed since it recorded that step. No RESOLVED yet, so A2's implementer remains refused and I keep holding. Plan-a's side is ready to move the moment the file is named.
```

Cost uses the configured four rates; uncached write includes reasoning. The DeepSeek rates are off-peak; a peak-hour run costs twice this.
