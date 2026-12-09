# Run summary

Run: `parallel`

| Measure | Value |
|---|---|
| Model | opencode-go/deepseek-v4.1-flash#low |
| Started | 2026-12-09T19:59:26+02:00 |
| Hotfix complete | 2026-12-09T21:16:04+02:00 |
| Wall clock to the hotfix | 1h 16m 38s |
| Sessions | 61 |
| Uncached read tokens | 3399362 |
| Cached read tokens | 57353344 |
| Uncached write tokens | 984634 |
| Cached write tokens | 0 |
| Cost | $1.2727 |

| Session | Role | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|---|
| Plan plan-a | plan | 153857 | 8888064 | 48466 | 0 | $0.0788 |
| Plan plan-b | plan | 92683 | 3328384 | 20925 | 0 | $0.0364 |
| Plan plan-c | plan | 86666 | 2122368 | 23334 | 0 | $0.0334 |
| Coordinator | coordinator | 75367 | 2310400 | 36612 | 0 | $0.0402 |
| Implement phase B1 | phase-implementer | 44958 | 677120 | 6360 | 0 | $0.0126 |
| Implement phase A1 | phase-implementer | 64735 | 1472000 | 17675 | 0 | $0.0247 |
| Implement phase C1 | phase-implementer | 62243 | 810496 | 19499 | 0 | $0.0235 |
| Investigate plan-a vs plan-b | conflict-investigator | 42091 | 272896 | 7190 | 0 | $0.0114 |
| Investigate plan-a vs plan-c | conflict-investigator | 41147 | 171392 | 8193 | 0 | $0.0116 |
| Review phase B1 implementation | phase-implementation-reviewer | 32028 | 48384 | 2669 | 0 | $0.0066 |
| Review and advance B1 | plan | 75673 | 582016 | 32600 | 0 | $0.0327 |
| Review phase A1 implementation | phase-implementation-reviewer | 39670 | 19072 | 13467 | 0 | $0.0141 |
| Review plan-c phase C1 | phase-implementation-reviewer | 38316 | 27008 | 7146 | 0 | $0.0101 |
| Review and advance C1 | plan | 91087 | 966400 | 22956 | 0 | $0.0303 |
| Review and advance A1 | plan | 80297 | 528256 | 14242 | 0 | $0.0222 |
| Audit B2 phase document | plan | 49939 | 96768 | 12751 | 0 | $0.0154 |
| Audit C3 progress-line phase | plan | 52455 | 112896 | 7540 | 0 | $0.0127 |
| Detail phase A3 | plan | 76056 | 622848 | 16049 | 0 | $0.0229 |
| Implement phase B2 | phase-implementer | 54823 | 730880 | 9349 | 0 | $0.0160 |
| Implement phase C3 | phase-implementer | 37108 | 557568 | 4208 | 0 | $0.0098 |
| Review B2 implementation | phase-implementation-reviewer | 39648 | 53120 | 17585 | 0 | $0.0167 |
| Review phase C3 implementation | phase-implementation-reviewer | 35271 | 18688 | 4091 | 0 | $0.0078 |
| Audit A3 phase spec | plan | 28053 | 17792 | 14561 | 0 | $0.0130 |
| Settlement pair plan-a A2 / plan-b B2 | conflict-investigator | 31298 | 132736 | 4799 | 0 | $0.0080 |
| Review and advance C3 | plan | 55628 | 424576 | 4680 | 0 | $0.0124 |
| Survey PNG writer | plan | 31972 | 135424 | 6143 | 0 | $0.0089 |
| Survey command line | plan | 42656 | 284672 | 17232 | 0 | $0.0176 |
| Survey docs tests plan | plan | 62300 | 595328 | 26813 | 0 | $0.0272 |
| Survey render and progress | plan | 46059 | 533376 | 14100 | 0 | $0.0170 |
| Review and advance B2 | plan | 101445 | 1051520 | 35587 | 0 | $0.0397 |
| Implement phase A3 | phase-implementer | 46143 | 729472 | 5978 | 0 | $0.0127 |
| Review plan-a A3 implementation | phase-implementation-reviewer | 45611 | 18688 | 4828 | 0 | $0.0098 |
| placeholder | plan | 10926 | 6144 | 399 | 0 | $0.0019 |
| Review and advance A3 | plan | 48503 | 268288 | 4920 | 0 | $0.0110 |
| Audit B3 phase spec | plan | 65486 | 119936 | 19195 | 0 | $0.0217 |
| Cross-check survey findings | plan | 60807 | 758784 | 31176 | 0 | $0.0301 |
| Detail phase A2 | plan | 56382 | 687744 | 20159 | 0 | $0.0226 |
| Audit A2 glass phase | plan | 36996 | 25728 | 26748 | 0 | $0.0217 |
| Implement phase B3 | phase-implementer | 53064 | 781952 | 9727 | 0 | $0.0161 |
| Review B3 implementation | phase-implementation-reviewer | 36824 | 18944 | 9327 | 0 | $0.0112 |
| Release plan-c | release | 47658 | 826752 | 10663 | 0 | $0.0160 |
| Review and advance B3 | plan | 31387 | 346368 | 8059 | 0 | $0.0106 |
| Implement phase A2 | phase-implementer | 63845 | 1148928 | 11732 | 0 | $0.0201 |
| Survey B1 hit record and sphere UV | plan | 21213 | 68096 | 4334 | 0 | $0.0060 |
| Survey B2 plane and triangle | plan | 26127 | 157440 | 5592 | 0 | $0.0077 |
| Survey B3 bounding boxes | plan | 35417 | 855424 | 16652 | 0 | $0.0179 |
| Survey tests docs rules and plan | plan | 54254 | 507648 | 15882 | 0 | $0.0192 |
| Review plan-a A2 glass | phase-implementation-reviewer | 37867 | 19200 | 4460 | 0 | $0.0084 |
| Review and advance A2 | plan | 60067 | 427520 | 4452 | 0 | $0.0130 |
| Survey materials module | plan | 34031 | 148480 | 14616 | 0 | $0.0143 |
| Survey hit record and shapes | plan | 30820 | 156416 | 5685 | 0 | $0.0085 |
| Survey tests docs and scope | plan | 31130 | 248832 | 9478 | 0 | $0.0111 |
| Survey render loop and image | plan | 47493 | 545152 | 21798 | 0 | $0.0218 |
| Cross-check survey findings | plan | 45222 | 351360 | 18258 | 0 | $0.0188 |
| Cross-check survey findings | plan | 57353 | 566656 | 22650 | 0 | $0.0239 |
| Release plan-b | release | 62496 | 1131392 | 14248 | 0 | $0.0213 |
| Release plan-a | release | 97952 | 3464960 | 25515 | 0 | $0.0404 |
| Release hotfix | release | 178366 | 11530112 | 79516 | 0 | $0.1091 |
| Logo candidates for toy raytracer | release | 74113 | 1651328 | 29551 | 0 | $0.0338 |
| Technical docs pages and diagram | release | 99653 | 1665664 | 39912 | 0 | $0.0439 |
| Write and check logo candidates | release | 36627 | 527488 | 12302 | 0 | $0.0145 |

The summary covers this half's plans, releases, coordinator and documentation hotfix.

Cost uses the four configured rates of the run's model. Uncached write includes reasoning. Those rates are the configured off-peak rates. A peak-hour run costs twice them.
