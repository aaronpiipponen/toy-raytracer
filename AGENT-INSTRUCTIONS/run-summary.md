# Run summary

Run: `serial`

| Measure | Value |
|---|---|
| Model | opencode-go/deepseek-v4.1-flash#low |
| Started | 2026-12-08T19:44:27+02:00 |
| Stall | 2026-12-08T21:01:28+02:00 |
| Wall clock to the stall | 1h 17m 1s |
| Sessions | 39 |
| Uncached read tokens | 1953143 |
| Cached read tokens | 25112448 |
| Uncached write tokens | 432381 |
| Cached write tokens | 0 |
| Cost | $0.6277 |

| Session | Role | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|---|
| Plan plan-a | plan | 172070 | 11131520 | 66902 | 0 | $0.0993 |
| Implement phase A1 | phase-implementer | 64143 | 1381120 | 13241 | 0 | $0.0217 |
| Review phase A1 implementation | phase-implementation-reviewer | 49901 | 73088 | 7908 | 0 | $0.0124 |
| Review and advance A1 | plan | 76919 | 589568 | 16187 | 0 | $0.0230 |
| Detail A2 glass | plan | 87686 | 785280 | 22825 | 0 | $0.0292 |
| Audit A2 phase spec | plan | 44694 | 59648 | 12230 | 0 | $0.0142 |
| Delta re-audit A2 spec | plan | 11699 | 38912 | 2853 | 0 | $0.0036 |
| Implement phase A2 | phase-implementer | 66898 | 1223936 | 11086 | 0 | $0.0204 |
| Review phase A2 glass implementation | phase-implementation-reviewer | 59508 | 26240 | 8055 | 0 | $0.0138 |
| Review and advance A2 | plan | 87056 | 535552 | 28714 | 0 | $0.0319 |
| Audit A3 phase spec | plan | 35611 | 20608 | 12480 | 0 | $0.0129 |
| Implement phase A3 | phase-implementer | 51526 | 878336 | 5737 | 0 | $0.0138 |
| Review A3 implementation | phase-implementation-reviewer | 40072 | 26112 | 3409 | 0 | $0.0081 |
| Review and advance A3 | plan | 94784 | 1215744 | 23749 | 0 | $0.0321 |
| Review A3 diff invariants | plan | 35270 | 25344 | 1078 | 0 | $0.0060 |
| Audit Z1 phase spec | plan | 46589 | 20352 | 8649 | 0 | $0.0122 |
| Survey materials module | plan | 32883 | 131584 | 7122 | 0 | $0.0096 |
| Survey hit record seam | plan | 33588 | 197504 | 5723 | 0 | $0.0091 |
| Survey render loop and RNG | plan | 40501 | 265600 | 10974 | 0 | $0.0135 |
| Survey tests and docs | plan | 46204 | 274816 | 12423 | 0 | $0.0152 |
| Cross-check survey claims | plan | 42014 | 190336 | 11206 | 0 | $0.0136 |
| Write plan-a user stories | plan | 69556 | 881408 | 35083 | 0 | $0.0341 |
| User test A: rendering/render-reproducibly | user-tester | 14443 | 39552 | 1212 | 0 | $0.0030 |
| User test B: rendering/render-reproducibly | user-tester | 15265 | 53248 | 1887 | 0 | $0.0036 |
| User test A: rendering/see-the-fixed-scene | user-tester | 14597 | 52992 | 1200 | 0 | $0.0031 |
| User test B: rendering/see-the-fixed-scene | user-tester | 15292 | 55040 | 1549 | 0 | $0.0034 |
| User test A: rendering/see-the-three-materials | user-tester | 16222 | 40064 | 3085 | 0 | $0.0044 |
| User test B: rendering/see-the-three-materials | user-tester | 15487 | 55552 | 1795 | 0 | $0.0036 |
| User test merge: plan-a | user-report-merger | 19628 | 44288 | 2142 | 0 | $0.0044 |
| Detail U1 command path | plan | 79161 | 851072 | 19295 | 0 | $0.0260 |
| Audit U1 phase spec | plan | 45595 | 92672 | 12927 | 0 | $0.0149 |
| Implement phase U1 | phase-implementer | 55536 | 599808 | 7969 | 0 | $0.0149 |
| Review phase U1 implementation | phase-implementation-reviewer | 38635 | 26752 | 3118 | 0 | $0.0077 |
| Review and advance U1 | plan | 63523 | 655360 | 7914 | 0 | $0.0162 |
| Release plan-a | release | 65322 | 1220736 | 7558 | 0 | $0.0180 |
| Plan plan-b | plan | 48413 | 473216 | 4056 | 0 | $0.0111 |
| Implement phase B1 | phase-implementer | 49291 | 534016 | 5712 | 0 | $0.0124 |
| Review plan-b B1 implementation | phase-implementation-reviewer | 38667 | 63232 | 3242 | 0 | $0.0079 |
| Review and advance B1 | plan | 68894 | 282240 | 20086 | 0 | $0.0232 |

Stalled: `parallel` half at `plan plan-c` (session ses_da93e3ebeffe0fpLJ7q6D1M3B5). Reason: the user test did not start.

```text
opencode api post /api/session/ses_da93e3ebeffe0fpLJ7q6D1M3B5/command failed: UnknownError: An error occurred in Effect.tryPromise
    at <anonymous> (/$bunfs/root/chunk-7k1h98jq.js:24:6450)
    at cli.api (/$bunfs/root/chunk-phhvd02y.js:7:23830)
    at cli.api (definition) (/$bunfs/root/chunk-4xkyxsmc.js:2:1026) {
  [cause]: TimeoutError: The operation timed out.
}
```

Cost uses the four configured rates of the run's model. Uncached write includes reasoning. Those rates are the configured off-peak rates. A peak-hour run costs twice them.
