# Run summary

Run: `parallel`

| Measure | Value |
|---|---|
| Model | opencode-go/deepseek-v4.1-flash#low |
| Started | 2026-12-08T21:05:23+02:00 |
| Hotfix complete | 2026-12-08T23:01:12+02:00 |
| Wall clock to the hotfix | 1h 55m 49s |
| Sessions | 110 |
| Uncached read tokens | 6470840 |
| Cached read tokens | 115410816 |
| Uncached write tokens | 1669485 |
| Cached write tokens | 0 |
| Cost | $2.3185 |

| Session | Role | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|---|
| Plan plan-a | plan | 193620 | 10582656 | 93060 | 0 | $0.1166 |
| Plan plan-b | plan | 220296 | 13905280 | 90168 | 0 | $0.1289 |
| Plan plan-c | plan | 202036 | 11330176 | 84788 | 0 | $0.1152 |
| Coordinator | coordinator | 92150 | 5092224 | 21731 | 0 | $0.0421 |
| Investigate plan-a vs plan-b | conflict-investigator | 34290 | 126720 | 5596 | 0 | $0.0089 |
| Investigate plan-c vs plan-a | conflict-investigator | 44426 | 208512 | 9707 | 0 | $0.0131 |
| Implement phase B1 | phase-implementer | 49506 | 664832 | 5493 | 0 | $0.0127 |
| Implement phase C1 | phase-implementer | 64421 | 904960 | 17116 | 0 | $0.0226 |
| Review B1 phase implementation | phase-implementation-reviewer | 39210 | 25984 | 4378 | 0 | $0.0086 |
| Review and advance B1 | plan | 140360 | 2169728 | 51948 | 0 | $0.0587 |
| Review phase C1 implementation | phase-implementation-reviewer | 54989 | 26880 | 12875 | 0 | $0.0161 |
| Review and advance C1 | plan | 99009 | 1854720 | 31781 | 0 | $0.0395 |
| Audit plan-b phase B2 | plan | 64364 | 155904 | 22033 | 0 | $0.0233 |
| Audit C3 phase spec | plan | 67731 | 257024 | 18986 | 0 | $0.0223 |
| Review C1 implementation diff | plan | 59755 | 25472 | 9566 | 0 | $0.0148 |
| Implement phase C3 | phase-implementer | 27064 | 664960 | 5970 | 0 | $0.0096 |
| Review phase C3 implementation | phase-implementation-reviewer | 44809 | 25856 | 5027 | 0 | $0.0098 |
| Review and advance C3 | plan | 115562 | 2264448 | 33409 | 0 | $0.0442 |
| Detail resolution phases A1r/B2r | plan | 127994 | 2240384 | 52702 | 0 | $0.0575 |
| Audit Z1 phase spec | plan | 79883 | 472960 | 18860 | 0 | $0.0247 |
| Survey PNG writer area | plan | 26786 | 144896 | 4676 | 0 | $0.0073 |
| Survey command line area | plan | 30430 | 231680 | 5990 | 0 | $0.0089 |
| Survey render and progress area | plan | 35786 | 199552 | 7943 | 0 | $0.0107 |
| Survey tests and docs area | plan | 64860 | 489344 | 20804 | 0 | $0.0237 |
| Audit B2r phase | plan | 56288 | 131584 | 18836 | 0 | $0.0201 |
| Audit A1r phase | plan | 38434 | 27008 | 29405 | 0 | $0.0235 |
| Cross-check survey findings | plan | 50818 | 229248 | 14032 | 0 | $0.0167 |
| Implement phase B2r | phase-implementer | 60748 | 1050752 | 8700 | 0 | $0.0175 |
| Investigate A1r vs B3 | conflict-investigator | 30958 | 115200 | 9624 | 0 | $0.0108 |
| Implement phase A1r | phase-implementer | 68987 | 1295616 | 13676 | 0 | $0.0224 |
| Review phase B2r implementation | phase-implementation-reviewer | 45938 | 26240 | 5722 | 0 | $0.0104 |
| Review and advance B2r | plan | 102073 | 1052800 | 33020 | 0 | $0.0383 |
| Review phase A1r implementation | phase-implementation-reviewer | 60808 | 26368 | 5920 | 0 | $0.0128 |
| Review and advance A1r | plan | 134696 | 2161024 | 49011 | 0 | $0.0561 |
| Detail R1 follow-ups | plan | 69377 | 741632 | 13975 | 0 | $0.0210 |
| Audit R1 phase spec | plan | 68599 | 161408 | 14808 | 0 | $0.0197 |
| Audit B3 phase spec | plan | 52319 | 20608 | 29835 | 0 | $0.0258 |
| Implement phase R1 | phase-implementer | 58444 | 645376 | 4043 | 0 | $0.0131 |
| Review phase R1 of plan-c | phase-implementation-reviewer | 42838 | 25984 | 3742 | 0 | $0.0087 |
| Review and advance R1 | plan | 37476 | 411136 | 4899 | 0 | $0.0098 |
| Audit A2 glass phase spec | plan | 66736 | 69376 | 25714 | 0 | $0.0256 |
| Write plan-c user stories | plan | 41827 | 447360 | 14718 | 0 | $0.0164 |
| Implement phase B3 | phase-implementer | 63909 | 943872 | 8238 | 0 | $0.0174 |
| Review phase B3 implementation | phase-implementation-reviewer | 45181 | 26112 | 4441 | 0 | $0.0095 |
| Delta re-audit A2 tests | plan | 28686 | 19584 | 2052 | 0 | $0.0056 |
| Review and advance B3 | plan | 108474 | 1856896 | 26930 | 0 | $0.0380 |
| Implement phase A2 | phase-implementer | 57314 | 1396480 | 11068 | 0 | $0.0194 |
| Review A2 glass phase | phase-implementation-reviewer | 41573 | 32768 | 4353 | 0 | $0.0089 |
| Audit Z1 phase spec | plan | 57901 | 71552 | 15983 | 0 | $0.0185 |
| Revise plan-c user stories | plan | 39448 | 411264 | 12555 | 0 | $0.0147 |
| Review and advance A2 | plan | 98051 | 1070720 | 26461 | 0 | $0.0338 |
| Delta re-audit Z1 fixes | plan | 23493 | 27776 | 4814 | 0 | $0.0065 |
| User test A: check-the-program/run-the-automated-checks | user-tester | 14171 | 39552 | 804 | 0 | $0.0027 |
| User test B: check-the-program/run-the-automated-checks | user-tester | 9570 | 44416 | 911 | 0 | $0.0021 |
| User test A: start-the-program/build-the-program | user-tester | 14021 | 39552 | 846 | 0 | $0.0027 |
| User test B: start-the-program/build-the-program | user-tester | 14626 | 53248 | 1134 | 0 | $0.0030 |
| User test A: start-the-program/run-the-default-render | user-tester | 15558 | 66944 | 1909 | 0 | $0.0037 |
| User test B: start-the-program/run-the-default-render | user-tester | 14862 | 66944 | 1408 | 0 | $0.0033 |
| User test merge: plan-c | user-report-merger | 24324 | 115200 | 3349 | 0 | $0.0060 |
| Final delta audit Z1 dedup | plan | 24296 | 19584 | 247 | 0 | $0.0039 |
| Survey record and dispatch | plan | 32461 | 174464 | 9248 | 0 | $0.0109 |
| Survey shape modules | plan | 32764 | 249856 | 14639 | 0 | $0.0144 |
| Survey scene and vector math | plan | 36827 | 209152 | 10694 | 0 | $0.0126 |
| Survey tests and docs | plan | 49000 | 382720 | 12997 | 0 | $0.0163 |
| Audit A3 phase spec | plan | 56448 | 20352 | 9676 | 0 | $0.0143 |
| Detail R2 command path | plan | 70919 | 1195904 | 17689 | 0 | $0.0248 |
| Audit R2 phase spec | plan | 39104 | 20352 | 7689 | 0 | $0.0105 |
| Implement phase A3 | phase-implementer | 50019 | 694656 | 5243 | 0 | $0.0127 |
| Delta re-audit R2 phase | plan | 5857 | 39040 | 1730 | 0 | $0.0020 |
| Cross-check survey findings | plan | 32232 | 124160 | 6784 | 0 | $0.0093 |
| Review plan-a phase A3 | phase-implementation-reviewer | 51618 | 26112 | 3667 | 0 | $0.0100 |
| Review and advance A3 | plan | 81771 | 1176448 | 20496 | 0 | $0.0281 |
| Implement phase R2 | phase-implementer | 59244 | 625280 | 8665 | 0 | $0.0160 |
| Review R2 implementation | phase-implementation-reviewer | 42133 | 26496 | 3780 | 0 | $0.0087 |
| Write plan-b user story suite | plan | 47242 | 277120 | 17889 | 0 | $0.0187 |
| Review and advance R2 | plan | 23475 | 428544 | 6675 | 0 | $0.0088 |
| Audit plan-a Z1 phase spec | plan | 74261 | 217088 | 15599 | 0 | $0.0211 |
| Release plan-c | release | 73803 | 2415232 | 18220 | 0 | $0.0292 |
| User test A: check-the-geometry/run-the-geometry-checks | user-tester | 20711 | 59648 | 1916 | 0 | $0.0044 |
| User test B: check-the-geometry/run-the-geometry-checks | user-tester | 15180 | 27136 | 1446 | 0 | $0.0032 |
| User test A: render-the-fixed-scene/see-the-whole-image | user-tester | 27645 | 71552 | 3553 | 0 | $0.0065 |
| User test B: render-the-fixed-scene/see-the-whole-image | user-tester | 19033 | 72320 | 6455 | 0 | $0.0069 |
| User test merge: plan-b | user-report-merger | 22607 | 54144 | 2988 | 0 | $0.0053 |
| Survey materials area | plan | 29527 | 104320 | 8609 | 0 | $0.0099 |
| Survey record and sphere area | plan | 26263 | 98944 | 5355 | 0 | $0.0074 |
| Survey render and randomness area | plan | 40336 | 164992 | 9886 | 0 | $0.0125 |
| Survey tests and docs area | plan | 61010 | 750208 | 15621 | 0 | $0.0208 |
| Detail R1 remediation phase | plan | 73630 | 491008 | 19269 | 0 | $0.0241 |
| Cross-check closing survey findings | plan | 59660 | 401024 | 18855 | 0 | $0.0215 |
| Audit R1 phase specification | plan | 41325 | 20736 | 14808 | 0 | $0.0151 |
| Complete and compress Z1 | plan | 73506 | 457728 | 7162 | 0 | $0.0167 |
| Implement phase R1 | phase-implementer | 61293 | 865408 | 10291 | 0 | $0.0180 |
| Write plan-a user story suite | plan | 55762 | 569728 | 14197 | 0 | $0.0186 |
| Review plan-b phase R1 | phase-implementation-reviewer | 52050 | 26240 | 7338 | 0 | $0.0123 |
| Review and advance R1 | plan | 90965 | 322048 | 7301 | 0 | $0.0190 |
| User test A: build-the-program/build-the-program | user-tester | 14590 | 84992 | 1853 | 0 | $0.0036 |
| User test B: build-the-program/build-the-program | user-tester | 8050 | 46208 | 914 | 0 | $0.0019 |
| User test A: check-the-materials/run-the-material-checks | user-tester | 27447 | 71040 | 3559 | 0 | $0.0065 |
| User test B: check-the-materials/run-the-material-checks | user-tester | 15552 | 27520 | 1480 | 0 | $0.0033 |
| User test A: render-the-fixed-scene/see-the-rendered-picture | user-tester | 20789 | 82816 | 3021 | 0 | $0.0052 |
| User test B: render-the-fixed-scene/see-the-rendered-picture | user-tester | 24962 | 55424 | 1320 | 0 | $0.0047 |
| Release plan-b | release | 112537 | 2821376 | 22240 | 0 | $0.0387 |
| User test merge: plan-a | user-report-merger | 20078 | 49408 | 1097 | 0 | $0.0038 |
| Release plan-a | release | 132213 | 6296704 | 38474 | 0 | $0.0618 |
| Detail R1 metal fuzz test | plan | 83184 | 538624 | 15368 | 0 | $0.0233 |
| Audit R1 phase spec | plan | 20465 | 0 | 514 | 0 | $0.0034 |
| Release hotfix | release | 284033 | 9588224 | 52082 | 0 | $0.1026 |
| Four logo candidates | release | 132587 | 5974528 | 51910 | 0 | $0.0690 |
| Docs pages and diagram | release | 142885 | 7775872 | 60007 | 0 | $0.0808 |
| Verify docs facts later | release | 39628 | 131584 | 7426 | 0 | $0.0108 |

The summary covers this half's plans, releases, coordinator and documentation hotfix.

Cost uses the four configured rates of the run's model. Uncached write includes reasoning. Those rates are the configured off-peak rates. A peak-hour run costs twice them.
