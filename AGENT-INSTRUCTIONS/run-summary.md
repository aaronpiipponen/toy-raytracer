# Run summary

Run: `serial`

| Measure | Value |
|---|---|
| Model | opencode-go/deepseek-v4.1-flash#low |
| Started | 2026-12-09T19:59:26+02:00 |
| Hotfix complete | 2026-12-09T22:34:03+02:00 |
| Wall clock to the hotfix | 2h 34m 37s |
| Sessions | 57 |
| Uncached read tokens | 3527475 |
| Cached read tokens | 51712640 |
| Uncached write tokens | 959976 |
| Cached write tokens | 0 |
| Cost | $1.2602 |

| Session | Role | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|---|
| Plan plan-a | plan | 131520 | 5914752 | 42404 | 0 | $0.0629 |
| Implement phase A1 | phase-implementer | 68646 | 1436928 | 20579 | 0 | $0.0270 |
| Review phase A1 implementation | phase-implementation-reviewer | 53375 | 19072 | 6246 | 0 | $0.0118 |
| Review and advance A1 | plan | 121722 | 1208704 | 40062 | 0 | $0.0459 |
| Audit A2 glass phase detail | plan | 37454 | 18944 | 29038 | 0 | $0.0231 |
| Implement phase A2 | phase-implementer | 59555 | 1077376 | 9806 | 0 | $0.0180 |
| Review A2 glass implementation | phase-implementation-reviewer | 42877 | 56704 | 5289 | 0 | $0.0098 |
| Review and advance A2 | plan | 76496 | 606592 | 17033 | 0 | $0.0235 |
| Audit A3 phase spec | plan | 38224 | 48256 | 18779 | 0 | $0.0171 |
| Implement phase A3 | phase-implementer | 56494 | 651776 | 4963 | 0 | $0.0134 |
| Review phase A3 implementation | phase-implementation-reviewer | 31607 | 18816 | 2445 | 0 | $0.0063 |
| Review and advance A3 | plan | 108563 | 1296768 | 12472 | 0 | $0.0277 |
| Survey materials module | plan | 31629 | 142336 | 8615 | 0 | $0.0103 |
| Survey record and render pipeline | plan | 38023 | 292736 | 10315 | 0 | $0.0128 |
| Survey tests and documentation | plan | 41819 | 252928 | 10379 | 0 | $0.0133 |
| Survey invariants and hygiene | plan | 57629 | 516608 | 17992 | 0 | $0.0210 |
| Cross-check survey findings | plan | 123197 | 2488704 | 68690 | 0 | $0.0672 |
| Release plan-a | release | 55064 | 1295744 | 12986 | 0 | $0.0199 |
| Plan plan-b | plan | 117908 | 4777728 | 29854 | 0 | $0.0499 |
| Implement phase B1 | phase-implementer | 45456 | 636416 | 7047 | 0 | $0.0130 |
| Review B1 implementation | phase-implementation-reviewer | 25091 | 55680 | 3305 | 0 | $0.0059 |
| Review and advance B1 | plan | 75843 | 562432 | 32555 | 0 | $0.0326 |
| Audit B2 phase detail | plan | 29854 | 18048 | 17883 | 0 | $0.0153 |
| Implement phase B2 | phase-implementer | 53625 | 801536 | 11003 | 0 | $0.0171 |
| Review phase B2 implementation | phase-implementation-reviewer | 35338 | 18944 | 4552 | 0 | $0.0081 |
| Re-review B2 full range | phase-implementation-reviewer | 35202 | 19072 | 4088 | 0 | $0.0078 |
| Review and advance B2 | plan | 84088 | 708096 | 23646 | 0 | $0.0289 |
| Audit B3 phase detail | plan | 56667 | 113536 | 14219 | 0 | $0.0174 |
| Implement phase B3 | phase-implementer | 19850 | 949760 | 6892 | 0 | $0.0100 |
| Review B3 bounding boxes | phase-implementation-reviewer | 42913 | 18816 | 4521 | 0 | $0.0092 |
| Review and advance B3 | plan | 50354 | 389632 | 5270 | 0 | $0.0119 |
| Survey geometry records and shapes | plan | 30488 | 85760 | 9197 | 0 | $0.0103 |
| Survey bounding boxes and culling | plan | 30799 | 156800 | 9484 | 0 | $0.0108 |
| Survey tests docs and rules | plan | 40688 | 185344 | 11263 | 0 | $0.0134 |
| Survey plan state and evidence | plan | 21820 | 113280 | 4338 | 0 | $0.0062 |
| Cross-check survey findings | plan | 47262 | 378368 | 14992 | 0 | $0.0172 |
| Release plan-b | release | 83305 | 2901888 | 25750 | 0 | $0.0367 |
| Plan plan-c | plan | 136295 | 2945664 | 32520 | 0 | $0.0488 |
| Implement phase C1 | phase-implementer | 68153 | 1371776 | 24167 | 0 | $0.0288 |
| Review plan-c phase C1 | phase-implementation-reviewer | 52634 | 64512 | 9075 | 0 | $0.0135 |
| Review and advance C1 | plan | 93005 | 995968 | 24403 | 0 | $0.0316 |
| Audit C3 phase detail | plan | 31271 | 17792 | 6955 | 0 | $0.0089 |
| Implement phase C3 | phase-implementer | 48156 | 690944 | 6594 | 0 | $0.0133 |
| Review phase C3 implementation | phase-implementation-reviewer | 29729 | 18688 | 2170 | 0 | $0.0058 |
| Review and advance C3 | plan | 74488 | 236032 | 4337 | 0 | $0.0145 |
| Survey CLI and settings | plan | 30740 | 233984 | 9014 | 0 | $0.0107 |
| Survey PNG writer | plan | 28769 | 109952 | 4397 | 0 | $0.0073 |
| Survey docs and invariants | plan | 29838 | 202240 | 8501 | 0 | $0.0102 |
| Survey render and progress | plan | 19841 | 102784 | 3884 | 0 | $0.0056 |
| Cross-check survey findings | plan | 46103 | 487936 | 25831 | 0 | $0.0239 |
| Release plan-c | release | 59911 | 1504896 | 11987 | 0 | $0.0207 |
| Release hotfix | release | 247848 | 4237440 | 36099 | 0 | $0.0715 |
| Four logo candidates | release | 101601 | 3515392 | 31906 | 0 | $0.0449 |
| Write docs pages and diagram | release | 110663 | 2804096 | 51919 | 0 | $0.0562 |
| Write root README | release | 65235 | 513792 | 17917 | 0 | $0.0221 |
| Humanize new docs pages | release | 63086 | 782976 | 16793 | 0 | $0.0219 |
| Audit documentation set | release | 89664 | 640896 | 53555 | 0 | $0.0475 |

The summary covers this half's plans, releases, coordinator and documentation hotfix.

Cost uses the four configured rates of the run's model. Uncached write includes reasoning. Those rates are the configured off-peak rates. A peak-hour run costs twice them.
