# Run summary

Run: `parallel`

| Measure | Value |
|---|---|
| Model | opencode-go/deepseek-v4.1-flash#low |
| Started | 2026-12-08T19:44:27+02:00 |
| Stall | 2026-12-08T21:01:28+02:00 |
| Wall clock to the stall | 1h 17m 1s |
| Sessions | 83 |
| Uncached read tokens | 4126463 |
| Cached read tokens | 55820544 |
| Uncached write tokens | 1094294 |
| Cached write tokens | 0 |
| Cost | $1.4430 |

| Session | Role | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|---|
| Plan plan-a | plan | 155332 | 4835840 | 63034 | 0 | $0.0756 |
| Plan plan-b | plan | 196643 | 7098496 | 72188 | 0 | $0.0941 |
| Plan plan-c | plan | 158833 | 11725440 | 47264 | 0 | $0.0874 |
| Coordinator | coordinator | 62375 | 2145664 | 17703 | 0 | $0.0264 |
| Investigate plan-a vs plan-b | conflict-investigator | 34045 | 198912 | 6165 | 0 | $0.0094 |
| Investigate plan-a vs plan-c | conflict-investigator | 35838 | 83328 | 3137 | 0 | $0.0075 |
| Implement phase B1 | phase-implementer | 58201 | 806912 | 7124 | 0 | $0.0154 |
| Implement phase C1 | phase-implementer | 72041 | 1335296 | 19821 | 0 | $0.0267 |
| Implement phase A1 | phase-implementer | 81316 | 2463232 | 16819 | 0 | $0.0297 |
| Review plan-b phase B1 | phase-implementation-reviewer | 45310 | 26240 | 5492 | 0 | $0.0102 |
| Review and advance B1 | plan | 134340 | 1921792 | 46544 | 0 | $0.0538 |
| Review phase C1 | phase-implementation-reviewer | 44684 | 33152 | 9753 | 0 | $0.0127 |
| Review phase A1 implementation | phase-implementation-reviewer | 58201 | 77440 | 10279 | 0 | $0.0151 |
| Review and advance C1 | plan | 126660 | 2139648 | 42216 | 0 | $0.0507 |
| Review and advance A1 | plan | 61571 | 568064 | 9768 | 0 | $0.0168 |
| Audit B2 phase spec | plan | 35902 | 20992 | 28790 | 0 | $0.0227 |
| Audit C3 phase spec | plan | 50740 | 65920 | 11328 | 0 | $0.0146 |
| Review C1 diff invariants | plan | 42839 | 25472 | 12056 | 0 | $0.0137 |
| Re-audit C3 delta | plan | 44379 | 133888 | 23288 | 0 | $0.0210 |
| Delta re-audit of B2 wording fix | plan | 28240 | 19840 | 5068 | 0 | $0.0073 |
| Implement phase B2 | phase-implementer | 58984 | 848000 | 9009 | 0 | $0.0168 |
| Review B2 phase implementation | phase-implementation-reviewer | 45368 | 26368 | 10152 | 0 | $0.0130 |
| Confirm C3 scope fix | plan | 31580 | 19840 | 3827 | 0 | $0.0071 |
| Review and advance B2 | plan | 107324 | 1201280 | 40346 | 0 | $0.0439 |
| Audit B3 phase spec | plan | 49211 | 20352 | 14387 | 0 | $0.0161 |
| Detail resolution phases | plan | 148761 | 3313152 | 58208 | 0 | $0.0672 |
| Delta re-audit B3 acceptance | plan | 27991 | 19712 | 3643 | 0 | $0.0064 |
| Delta re-audit B3 acceptance 2 | plan | 8577 | 38784 | 7091 | 0 | $0.0057 |
| Implement phase B3 | phase-implementer | 64691 | 1169408 | 9394 | 0 | $0.0188 |
| Review plan-b B3 implementation | phase-implementation-reviewer | 44640 | 26368 | 4128 | 0 | $0.0093 |
| Review and advance B3 | plan | 92635 | 1416704 | 20393 | 0 | $0.0304 |
| Audit A3r phase file | plan | 45022 | 59776 | 10800 | 0 | $0.0134 |
| Audit C3r phase file | plan | 68110 | 141696 | 21358 | 0 | $0.0235 |
| Audit phase Z1 spec | plan | 51383 | 28544 | 17568 | 0 | $0.0183 |
| Delta re-audit of Z1 dependencies | plan | 15756 | 39040 | 1971 | 0 | $0.0037 |
| Delta re-audit phase Z1 | plan | 40620 | 19968 | 9908 | 0 | $0.0121 |
| Final delta audit Z1 checklist | plan | 26732 | 19584 | 1112 | 0 | $0.0047 |
| Implement phase A2r | phase-implementer | 52881 | 870016 | 5673 | 0 | $0.0139 |
| Implement phase C3r | phase-implementer | 58215 | 883584 | 6609 | 0 | $0.0153 |
| Survey area 2 planes triangles | plan | 58363 | 358400 | 21191 | 0 | $0.0225 |
| Survey area 1 hit record sphere | plan | 32805 | 137728 | 8391 | 0 | $0.0104 |
| Survey area 3 bounding boxes | plan | 29554 | 84864 | 6309 | 0 | $0.0085 |
| Survey area 4 tests docs drift | plan | 48234 | 339584 | 16085 | 0 | $0.0179 |
| Investigate plan-a vs plan-b | conflict-investigator | 31242 | 114176 | 3031 | 0 | $0.0068 |
| Investigate plan-b vs plan-c | conflict-investigator | 36997 | 119296 | 5030 | 0 | $0.0089 |
| Review A2r implementation | phase-implementation-reviewer | 38956 | 26368 | 4271 | 0 | $0.0085 |
| Review phase C3r implementation | phase-implementation-reviewer | 39437 | 34688 | 4320 | 0 | $0.0086 |
| Review and advance C3r | plan | 103962 | 1256064 | 19975 | 0 | $0.0313 |
| Audit Z1 phase spec | plan | 65140 | 73216 | 13723 | 0 | $0.0182 |
| Detail pair resolution phases | plan | 169417 | 2875264 | 57322 | 0 | $0.0684 |
| Survey PNG writer | plan | 32255 | 125568 | 7243 | 0 | $0.0096 |
| Survey command line | plan | 42320 | 249856 | 10883 | 0 | $0.0136 |
| Survey render and progress | plan | 38896 | 170112 | 12040 | 0 | $0.0136 |
| Survey tests docs drift | plan | 70620 | 878208 | 24046 | 0 | $0.0277 |
| Cross-check survey findings | plan | 46937 | 357376 | 10976 | 0 | $0.0147 |
| Audit Z1r phase detail | plan | 60360 | 67840 | 29075 | 0 | $0.0267 |
| Audit A2g phase detail | plan | 55757 | 108416 | 29011 | 0 | $0.0261 |
| Write plan-c user stories | plan | 40043 | 303616 | 11034 | 0 | $0.0135 |
| Delta re-audit Z1r fixes | plan | 36951 | 19584 | 19735 | 0 | $0.0174 |
| Delta re-audit A2g fixes | plan | 38357 | 19584 | 2139 | 0 | $0.0071 |
| Fix story cargo paths | plan | 21469 | 420224 | 4612 | 0 | $0.0072 |
| User test A: choose-the-output-format/override-the-format | user-tester | 25150 | 164608 | 9239 | 0 | $0.0098 |
| User test B: choose-the-output-format/override-the-format | user-tester | 16924 | 72576 | 2459 | 0 | $0.0042 |
| User test A: choose-the-output-format/write-a-ppm | user-tester | 15732 | 42112 | 1656 | 0 | $0.0035 |
| User test B: choose-the-output-format/write-a-ppm | user-tester | 20586 | 77824 | 6350 | 0 | $0.0071 |
| User test A: render-an-image/render-with-defaults | user-tester | 18679 | 76928 | 3225 | 0 | $0.0050 |
| User test B: render-an-image/render-with-defaults | user-tester | 16345 | 43136 | 1884 | 0 | $0.0037 |
| User test A: render-an-image/set-the-sample-count | user-tester | 18210 | 44544 | 2800 | 0 | $0.0045 |
| User test B: render-an-image/set-the-sample-count | user-tester | 16858 | 73472 | 2038 | 0 | $0.0040 |
| User test A: render-an-image/set-the-size-and-output-path | user-tester | 9203 | 146816 | 4533 | 0 | $0.0045 |
| User test B: render-an-image/set-the-size-and-output-path | user-tester | 16110 | 56960 | 1681 | 0 | $0.0036 |
| User test A: understand-errors-and-progress/reject-bad-options | user-tester | 11679 | 61952 | 1780 | 0 | $0.0030 |
| User test B: understand-errors-and-progress/reject-bad-options | user-tester | 17677 | 136576 | 2464 | 0 | $0.0045 |
| User test A: understand-errors-and-progress/report-an-unwritable-path | user-tester | 15561 | 41600 | 1427 | 0 | $0.0033 |
| User test B: understand-errors-and-progress/report-an-unwritable-path | user-tester | 15319 | 27648 | 1452 | 0 | $0.0033 |
| User test A: understand-errors-and-progress/watch-the-progress-line | user-tester | 5289 | 119296 | 2605 | 0 | $0.0027 |
| User test B: understand-errors-and-progress/watch-the-progress-line | user-tester | 15789 | 42240 | 1512 | 0 | $0.0034 |
| User test merge: plan-c | user-report-merger | 31035 | 157952 | 2982 | 0 | $0.0069 |
| Z1r survey area 1 hit record sphere | plan | 31249 | 105984 | 2378 | 0 | $0.0064 |
| Z1r survey area 2 planes triangles | plan | 36286 | 150912 | 4174 | 0 | $0.0084 |
| Z1r survey area 3 bounding boxes | plan | 26457 | 98432 | 1662 | 0 | $0.0053 |
| Z1r survey area 4 tests docs drift | plan | 27831 | 51200 | 1937 | 0 | $0.0055 |
| Z1r survey area 4 tests docs drift | plan | 14451 | 0 | 200 | 0 | $0.0023 |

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
