# Run summary

Run: `parallel`

| Measure | Value |
|---|---|
| Model | meta/muse-ember-1.1#low |
| Started | 2026-12-16T01:12:30+02:00 |
| Hotfix complete | 2026-12-16T01:54:13+02:00 |
| Wall clock to the hotfix | 0h 41m 43s |
| Sessions | 86 |
| Uncached read tokens | 3284738 |
| Cached read tokens | 48301284 |
| Uncached write tokens | 507925 |
| Cached write tokens | 0 |
| Cost | $0.5043 |

| Session | Role | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|---|
| Plan plan-a | plan | 178272 | 5384292 | 19195 | 0 | $0.0300 |
| Plan plan-b | plan | 193712 | 4606080 | 16133 | 0 | $0.0284 |
| Plan plan-c | plan | 83629 | 3415300 | 18249 | 0 | $0.0191 |
| Coordinator | coordinator | 64828 | 2959112 | 17067 | 0 | $0.0164 |
| Investigate plan-a plan-b overlap | conflict-investigator | 26895 | 92228 | 4146 | 0 | $0.0035 |
| Investigate plan-a plan-c overlap | conflict-investigator | 28265 | 131640 | 3279 | 0 | $0.0034 |
| Implement phase B1 | phase-implementer | 42337 | 669760 | 4867 | 0 | $0.0060 |
| Implement phase A1 | phase-implementer | 57874 | 1855848 | 10473 | 0 | $0.0114 |
| Implement phase C1 | phase-implementer | 76457 | 1085316 | 9199 | 0 | $0.0107 |
| Review B1 implementation | phase-implementation-reviewer | 30010 | 87376 | 2355 | 0 | $0.0031 |
| Review and advance B1 | plan | 57910 | 966056 | 15251 | 0 | $0.0113 |
| Reinvestigate plan-a plan-b pair | conflict-investigator | 20268 | 97732 | 2903 | 0 | $0.0026 |
| Audit B2 phase spec | plan | 34069 | 88656 | 5214 | 0 | $0.0044 |
| Review phase A1 implementation | phase-implementation-reviewer | 34837 | 114128 | 3429 | 0 | $0.0039 |
| Review phase C1 implementation | phase-implementation-reviewer | 47885 | 105564 | 3853 | 0 | $0.0049 |
| Review and advance A1 | plan | 49512 | 370592 | 3564 | 0 | $0.0055 |
| Review A1 invariant compliance | plan | 31271 | 101712 | 3080 | 0 | $0.0035 |
| Review and advance C1 | plan | 75623 | 625916 | 8894 | 0 | $0.0097 |
| Audit C3 phase spec | plan | 26907 | 96208 | 3751 | 0 | $0.0034 |
| Review C1 diff invariants | plan | 29694 | 100048 | 3636 | 0 | $0.0036 |
| Detail resolution phases B2r A2r | plan | 67093 | 699248 | 14254 | 0 | $0.0111 |
| Implement phase C3 | phase-implementer | 37828 | 450020 | 4056 | 0 | $0.0050 |
| Review C3 progress line | phase-implementation-reviewer | 25624 | 98896 | 2423 | 0 | $0.0028 |
| Audit B2r phase spec | plan | 23133 | 94160 | 3901 | 0 | $0.0032 |
| Audit A2r phase spec | plan | 30786 | 100560 | 5556 | 0 | $0.0043 |
| Review and advance C3 | plan | 32458 | 537072 | 3289 | 0 | $0.0045 |
| Implement phase B2r | phase-implementer | 31052 | 214700 | 2845 | 0 | $0.0036 |
| Investigate plan-c plan-a overlap | conflict-investigator | 12524 | 92996 | 1780 | 0 | $0.0017 |
| Investigate plan-c plan-b overlap | conflict-investigator | 17540 | 115256 | 2634 | 0 | $0.0024 |
| Implement phase A2r | phase-implementer | 47644 | 888720 | 6632 | 0 | $0.0074 |
| Survey PNG writer area | plan | 20897 | 80708 | 2808 | 0 | $0.0026 |
| Survey CLI and settings area | plan | 20021 | 58576 | 3039 | 0 | $0.0026 |
| Survey render loop area | plan | 7829 | 46300 | 2121 | 0 | $0.0014 |
| Survey docs and tests area | plan | 13830 | 70864 | 3280 | 0 | $0.0023 |
| Review B2r confirmation | phase-implementation-reviewer | 19119 | 94288 | 2091 | 0 | $0.0023 |
| Cross-check survey findings | plan | 15464 | 128056 | 5332 | 0 | $0.0032 |
| Review and advance B2r | plan | 54774 | 638448 | 5857 | 0 | $0.0072 |
| Review phase A2r implementation | phase-implementation-reviewer | 28742 | 105552 | 3107 | 0 | $0.0033 |
| Audit refreshed B2 phase | plan | 18343 | 106832 | 5706 | 0 | $0.0035 |
| Review and advance A2r | plan | 57612 | 706788 | 10443 | 0 | $0.0091 |
| Implement phase B2 | phase-implementer | 31791 | 739392 | 6315 | 0 | $0.0059 |
| Audit A2 glass phase | plan | 31907 | 93520 | 5569 | 0 | $0.0044 |
| Review B2 implementation | phase-implementation-reviewer | 26575 | 104528 | 3425 | 0 | $0.0033 |
| Implement phase A2 | phase-implementer | 23209 | 635072 | 5809 | 0 | $0.0049 |
| Review and advance B2 | plan | 57518 | 520840 | 11343 | 0 | $0.0090 |
| Audit B3 phase spec | plan | 30621 | 55260 | 5999 | 0 | $0.0044 |
| Review phase A2 glass | phase-implementation-reviewer | 24892 | 104528 | 2800 | 0 | $0.0029 |
| Implement phase B3 | phase-implementer | 23772 | 763420 | 6732 | 0 | $0.0055 |
| Review and advance A2 | plan | 44772 | 482952 | 3352 | 0 | $0.0053 |
| Review A2 invariants | plan | 36784 | 93648 | 2908 | 0 | $0.0038 |
| Review phase B3 | phase-implementation-reviewer | 25808 | 69340 | 3544 | 0 | $0.0032 |
| Review and advance B3 | plan | 35471 | 293664 | 3404 | 0 | $0.0043 |
| Review B3 invariants | plan | 29890 | 101200 | 2879 | 0 | $0.0033 |
| Survey hit record area | plan | 23160 | 50780 | 3875 | 0 | $0.0031 |
| Survey planes triangles area | plan | 24100 | 106552 | 4601 | 0 | $0.0035 |
| Survey bounding boxes area | plan | 23380 | 35816 | 3416 | 0 | $0.0029 |
| Cross-check survey findings | plan | 57772 | 328524 | 5700 | 0 | $0.0067 |
| Write both resolution phases | plan | 46522 | 405280 | 11096 | 0 | $0.0080 |
| Audit A3r phase spec | plan | 19912 | 88144 | 5214 | 0 | $0.0034 |
| Audit C3r phase spec | plan | 27420 | 99280 | 4503 | 0 | $0.0037 |
| Investigate plan-a plan-b B3 overlap | conflict-investigator | 9120 | 63312 | 2385 | 0 | $0.0016 |
| Investigate plan-b plan-c overlap | conflict-investigator | 11426 | 89284 | 3261 | 0 | $0.0021 |
| Implement phase A3r | phase-implementer | 47793 | 1134200 | 4806 | 0 | $0.0073 |
| Implement phase C3r | phase-implementer | 16488 | 234668 | 3322 | 0 | $0.0028 |
| Review phase C3r recording | phase-implementation-reviewer | 21463 | 92240 | 3034 | 0 | $0.0027 |
| Review and advance C3r | plan | 30875 | 314924 | 2520 | 0 | $0.0037 |
| Release plan-c | release | 46114 | 630104 | 5082 | 0 | $0.0063 |
| Review phase A3r diff | phase-implementation-reviewer | 12662 | 97872 | 2836 | 0 | $0.0021 |
| Review and advance A3r | plan | 43201 | 513928 | 7956 | 0 | $0.0068 |
| Review A3r invariants | plan | 19212 | 87888 | 2537 | 0 | $0.0024 |
| Release plan-b | release | 50401 | 1485860 | 6750 | 0 | $0.0089 |
| Audit A3 phase spec | plan | 28709 | 93904 | 5421 | 0 | $0.0041 |
| Implement phase A3 | phase-implementer | 13425 | 329992 | 3133 | 0 | $0.0027 |
| Review A3 confirmation | phase-implementation-reviewer | 17526 | 88016 | 3192 | 0 | $0.0025 |
| Review and advance A3 | plan | 37587 | 323232 | 3068 | 0 | $0.0044 |
| Review A3 invariants | plan | 24101 | 77392 | 2761 | 0 | $0.0028 |
| Survey render loop sampling | plan | 15476 | 140588 | 4542 | 0 | $0.0030 |
| Survey materials seam | plan | 21125 | 108984 | 4799 | 0 | $0.0034 |
| Survey hit record shapes | plan | 11439 | 101560 | 3200 | 0 | $0.0021 |
| Survey tests and docs | plan | 54147 | 324220 | 6301 | 0 | $0.0066 |
| Cross-check survey findings | plan | 24994 | 337252 | 6021 | 0 | $0.0045 |
| Release plan-a | release | 101483 | 3599576 | 15092 | 0 | $0.0196 |
| Release hotfix | release | 74304 | 1565628 | 10070 | 0 | $0.0119 |
| Create four logo candidates | release | 48023 | 1193204 | 14278 | 0 | $0.0107 |
| Write docs pages and diagram | release | 58481 | 1529020 | 22089 | 0 | $0.0149 |
| Write root README | release | 27319 | 291092 | 7293 | 0 | $0.0050 |

The summary covers this half's plans, releases, coordinator and documentation hotfix.

Cost uses the four configured rates of the run's model. Uncached write includes reasoning. Those rates are the configured off-peak rates. A peak-hour run costs twice them.
