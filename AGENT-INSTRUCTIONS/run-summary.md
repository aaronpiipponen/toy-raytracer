# Run summary

Run: `serial`

| Measure | Value |
|---|---|
| Model | meta/muse-ember-1.1#low |
| Started | 2026-12-16T01:12:30+02:00 |
| Hotfix complete | 2026-12-16T02:06:29+02:00 |
| Wall clock to the hotfix | 0h 53m 58s |
| Sessions | 60 |
| Uncached read tokens | 2208977 |
| Cached read tokens | 31890436 |
| Uncached write tokens | 365322 |
| Cached write tokens | 0 |
| Cost | $0.3463 |

| Session | Role | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|---|
| Plan plan-a | plan | 68260 | 2667608 | 13049 | 0 | $0.0147 |
| Implement phase A1 | phase-implementer | 53695 | 1280852 | 9175 | 0 | $0.0095 |
| Review phase A1 implementation | phase-implementation-reviewer | 31438 | 116048 | 3437 | 0 | $0.0036 |
| Review and advance A1 | plan | 70385 | 1275140 | 13037 | 0 | $0.0120 |
| Review A1 invariants | plan | 19061 | 88400 | 3415 | 0 | $0.0027 |
| Audit A2 phase spec | plan | 29698 | 165560 | 7114 | 0 | $0.0049 |
| Implement phase A2 | phase-implementer | 48212 | 688076 | 5830 | 0 | $0.0068 |
| Review phase A2 glass | phase-implementation-reviewer | 25352 | 104400 | 2798 | 0 | $0.0030 |
| Review and advance A2 | plan | 58162 | 755928 | 8907 | 0 | $0.0087 |
| Review A2 invariants | plan | 24251 | 99408 | 3236 | 0 | $0.0030 |
| Scout A3 sampling seam | plan | 15989 | 152480 | 3463 | 0 | $0.0026 |
| Audit A3 phase spec | plan | 18578 | 89296 | 4831 | 0 | $0.0032 |
| Implement phase A3 | phase-implementer | 35419 | 620340 | 4757 | 0 | $0.0054 |
| Review phase A3 diff | phase-implementation-reviewer | 22100 | 84944 | 2500 | 0 | $0.0026 |
| Review and advance A3 | plan | 40201 | 348960 | 2899 | 0 | $0.0045 |
| Review A3 invariants | plan | 18054 | 84176 | 2760 | 0 | $0.0024 |
| Survey materials seam | plan | 22832 | 52060 | 3344 | 0 | $0.0029 |
| Survey hit record shapes | plan | 7586 | 99384 | 2829 | 0 | $0.0017 |
| Survey render loop sampling | plan | 20144 | 72516 | 2709 | 0 | $0.0025 |
| Survey tests docs gates | plan | 22451 | 200212 | 4956 | 0 | $0.0037 |
| Survey cross-check all areas | plan | 16651 | 153516 | 5534 | 0 | $0.0034 |
| Release plan-a | release | 46624 | 955512 | 5724 | 0 | $0.0072 |
| Plan plan-b | plan | 61727 | 2427992 | 10257 | 0 | $0.0128 |
| Implement phase B1 | phase-implementer | 39670 | 527052 | 4273 | 0 | $0.0053 |
| Review B1 implementation | phase-implementation-reviewer | 22464 | 96336 | 2865 | 0 | $0.0028 |
| Review and advance B1 | plan | 70341 | 689892 | 13991 | 0 | $0.0112 |
| Review B1 diff invariants | plan | 22842 | 93648 | 3396 | 0 | $0.0030 |
| Audit B2 phase spec | plan | 37306 | 261664 | 9218 | 0 | $0.0064 |
| Implement phase B2 | phase-implementer | 25161 | 804752 | 6394 | 0 | $0.0056 |
| Review B2 phase implementation | phase-implementation-reviewer | 28889 | 104784 | 3106 | 0 | $0.0033 |
| Review and advance B2 | plan | 70318 | 631024 | 14537 | 0 | $0.0113 |
| Audit B3 phase spec | plan | 50447 | 299936 | 8732 | 0 | $0.0072 |
| Implement phase B3 | phase-implementer | 49686 | 698548 | 7386 | 0 | $0.0075 |
| Review phase B3 diff | phase-implementation-reviewer | 31188 | 111056 | 3521 | 0 | $0.0036 |
| Review and advance B3 | plan | 55170 | 251960 | 3345 | 0 | $0.0055 |
| Review B3 diff invariants | plan | 30679 | 105296 | 5083 | 0 | $0.0041 |
| Survey face-side area | plan | 10633 | 82244 | 2444 | 0 | $0.0018 |
| Survey planes triangles area | plan | 13133 | 64464 | 3366 | 0 | $0.0022 |
| Survey bounding boxes area | plan | 20372 | 37852 | 3587 | 0 | $0.0028 |
| Survey tests docs invariants | plan | 31487 | 115128 | 5632 | 0 | $0.0044 |
| Cross-check survey findings | plan | 15001 | 144032 | 4178 | 0 | $0.0028 |
| Release plan-b | release | 78188 | 2311224 | 13545 | 0 | $0.0148 |
| Plan plan-c | plan | 76199 | 2215736 | 9783 | 0 | $0.0132 |
| Implement phase C1 | phase-implementer | 77131 | 1165304 | 10407 | 0 | $0.0114 |
| Review C1 implementation | phase-implementation-reviewer | 43118 | 118608 | 3753 | 0 | $0.0046 |
| Review and advance C1 | plan | 70067 | 613372 | 7916 | 0 | $0.0089 |
| Audit C3 phase spec | plan | 28880 | 94928 | 5522 | 0 | $0.0041 |
| Implement phase C3 | phase-implementer | 27307 | 686400 | 4760 | 0 | $0.0050 |
| Review C3 progress line | phase-implementation-reviewer | 22042 | 94544 | 2419 | 0 | $0.0026 |
| Review and advance C3 | plan | 35148 | 310700 | 2774 | 0 | $0.0041 |
| Review C3 progress diff | plan | 19756 | 88656 | 2903 | 0 | $0.0026 |
| Survey PNG writer area | plan | 19397 | 120236 | 3204 | 0 | $0.0027 |
| Survey CLI and settings | plan | 14961 | 113208 | 4106 | 0 | $0.0027 |
| Survey render loop progress | plan | 13264 | 108984 | 3508 | 0 | $0.0024 |
| Survey docs and tests | plan | 29839 | 273648 | 6285 | 0 | $0.0048 |
| Cross-check survey findings | plan | 17562 | 175392 | 5080 | 0 | $0.0034 |
| Release plan-c | release | 57795 | 1630896 | 8351 | 0 | $0.0102 |
| Release hotfix | release | 78645 | 1649200 | 10166 | 0 | $0.0124 |
| Four logo candidates | release | 42760 | 841184 | 11464 | 0 | $0.0087 |
| Docs pages README diagram | release | 55261 | 1575740 | 17761 | 0 | $0.0132 |

The summary covers this half's plans, releases, coordinator and documentation hotfix.

Cost uses the four configured rates of the run's model. Uncached write includes reasoning. Those rates are the configured off-peak rates. A peak-hour run costs twice them.
