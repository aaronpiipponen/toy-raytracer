# Run summary

Run: `serial`

| Measure | Value |
|---|---|
| Model | opencode-go/deepseek-v4.1-flash#low |
| Started | 2026-12-06T03:05:14+02:00 |
| Stall | 2026-12-06T03:24:55+02:00 |
| Wall clock to the stall | 0h 19m 41s |
| Sessions | 8 |
| Uncached read tokens | 550192 |
| Cached read tokens | 5030016 |
| Uncached write tokens | 136874 |
| Cached write tokens | 0 |
| Cost | $0.1797 |

| Session | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|
| Plan plan-a | 76406 | 1130624 | 13862 | 0 | $0.0232 |
| Implement phase A1 | 74569 | 1591552 | 21936 | 0 | $0.0291 |
| Review phase A1 implementation | 59579 | 27264 | 12568 | 0 | $0.0166 |
| Second review of phase A1 | 42252 | 34304 | 7882 | 0 | $0.0112 |
| Review and advance phase A1 | 82246 | 615552 | 18853 | 0 | $0.0255 |
| Detail active phase A2 | 96299 | 1408000 | 26595 | 0 | $0.0346 |
| Audit A2 glass phase spec | 88322 | 222720 | 35028 | 0 | $0.0349 |
| Implement phase A2 | 30519 | 0 | 150 | 0 | $0.0047 |

Stalled: `parallel` half at `plan plan-a` (session ses_db71dc99dffeCpsR2YVMekkO8h)

```text
The shared design is in place; plan-b's advancer is now writing the A2r resolution phase, and its handoff hasn't changed since it recorded that step. No RESOLVED yet, so A2's implementer remains refused and I keep holding. Plan-a's side is ready to move the moment the file is named.
```

Cost uses the configured four rates; uncached write includes reasoning. The DeepSeek rates are off-peak; a peak-hour run costs twice this.
