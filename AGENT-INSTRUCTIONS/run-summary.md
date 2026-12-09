# Run summary

Run: `serial`

| Measure | Value |
|---|---|
| Model | opencode-go/deepseek-v4.1-flash#low |
| Started | 2026-12-08T21:05:23+02:00 |
| Hotfix complete | 2026-12-09T00:17:39+02:00 |
| Wall clock to the hotfix | 3h 12m 16s |
| Sessions | 99 |
| Uncached read tokens | 4983399 |
| Cached read tokens | 74002688 |
| Uncached write tokens | 1240096 |
| Cached write tokens | 0 |
| Cost | $1.7136 |

| Session | Role | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|---|
| Plan plan-a | plan | 144625 | 7476224 | 49338 | 0 | $0.0737 |
| Implement phase A1 | phase-implementer | 68324 | 1423488 | 16806 | 0 | $0.0246 |
| Review A1 implementation | phase-implementation-reviewer | 48138 | 26752 | 10268 | 0 | $0.0135 |
| Review and advance A1 | plan | 102358 | 920576 | 32934 | 0 | $0.0379 |
| Audit A2 glass phase spec | plan | 37442 | 20352 | 12091 | 0 | $0.0129 |
| Delta re-audit A2 fixes | plan | 12109 | 39040 | 2102 | 0 | $0.0032 |
| Implement phase A2 | phase-implementer | 65842 | 1353728 | 11776 | 0 | $0.0210 |
| Review plan-a phase A2 | phase-implementation-reviewer | 45014 | 26368 | 3782 | 0 | $0.0091 |
| Review and advance A2 | plan | 84744 | 928128 | 20136 | 0 | $0.0276 |
| Audit A3 phase spec | plan | 47858 | 20224 | 7582 | 0 | $0.0118 |
| Implement phase A3 | phase-implementer | 43732 | 776064 | 6641 | 0 | $0.0129 |
| Review phase A3 implementation | phase-implementation-reviewer | 38639 | 26240 | 2806 | 0 | $0.0076 |
| Review and advance A3 | plan | 120159 | 2126592 | 38815 | 0 | $0.0477 |
| Audit Z1 phase detail | plan | 52435 | 20608 | 19134 | 0 | $0.0194 |
| Survey materials area | plan | 35018 | 105088 | 10115 | 0 | $0.0116 |
| Survey hit-record area | plan | 28610 | 76288 | 10375 | 0 | $0.0107 |
| Survey render loop area | plan | 28867 | 101120 | 4655 | 0 | $0.0074 |
| Survey tests and docs | plan | 51673 | 317568 | 16208 | 0 | $0.0184 |
| Cross-check survey findings | plan | 53281 | 414976 | 14846 | 0 | $0.0181 |
| Write plan-a user story suite | plan | 52793 | 614400 | 13084 | 0 | $0.0176 |
| User test A: check-the-materials/run-the-program-checks | user-tester | 14138 | 52736 | 880 | 0 | $0.0028 |
| User test B: check-the-materials/run-the-program-checks | user-tester | 14171 | 39552 | 849 | 0 | $0.0028 |
| User test A: render-the-scene/render-the-fixed-scene | user-tester | 14400 | 53248 | 1189 | 0 | $0.0030 |
| User test B: render-the-scene/render-the-fixed-scene | user-tester | 15171 | 40192 | 1695 | 0 | $0.0034 |
| User test merge: plan-a | user-report-merger | 18629 | 60928 | 1740 | 0 | $0.0040 |
| Detail R1 remediation phase | plan | 71897 | 1136896 | 13124 | 0 | $0.0221 |
| Audit R1 phase detail | plan | 48048 | 186496 | 6996 | 0 | $0.0120 |
| Implement phase R1 | phase-implementer | 18281 | 704640 | 6342 | 0 | $0.0087 |
| Review R1 config change | phase-implementation-reviewer | 32648 | 26112 | 2310 | 0 | $0.0064 |
| Re-review R1 config change | phase-implementation-reviewer | 12111 | 83968 | 2121 | 0 | $0.0033 |
| Review and advance R1 | plan | 62997 | 704256 | 12109 | 0 | $0.0188 |
| Release plan-a | release | 71825 | 1929472 | 10633 | 0 | $0.0229 |
| Plan plan-b | plan | 147808 | 6758912 | 47605 | 0 | $0.0710 |
| Implement phase B1 | phase-implementer | 50383 | 860032 | 7219 | 0 | $0.0145 |
| Review plan-b B1 implementation | phase-implementation-reviewer | 54640 | 77952 | 4489 | 0 | $0.0111 |
| Review and advance B1 | plan | 111921 | 887808 | 45076 | 0 | $0.0465 |
| Audit phase B2 detail | plan | 43311 | 20736 | 22719 | 0 | $0.0202 |
| Implement phase B2 | phase-implementer | 25644 | 837248 | 8347 | 0 | $0.0114 |
| Review B2 implementation | phase-implementation-reviewer | 43562 | 26368 | 5070 | 0 | $0.0097 |
| Review and advance B2 | plan | 89659 | 1118848 | 31236 | 0 | $0.0355 |
| Audit B3 phase spec | plan | 62232 | 117248 | 24379 | 0 | $0.0243 |
| Implement phase B3 | phase-implementer | 59021 | 1074944 | 8913 | 0 | $0.0174 |
| Review phase B3 bounding boxes | phase-implementation-reviewer | 45262 | 26240 | 4064 | 0 | $0.0093 |
| Review and advance B3 | plan | 137824 | 2128512 | 34182 | 0 | $0.0476 |
| Audit Z1 survey phase spec | plan | 58039 | 21120 | 14161 | 0 | $0.0173 |
| Delta re-audit of Z1 fixes | plan | 25770 | 20096 | 5409 | 0 | $0.0072 |
| Survey area 1 hit record sphere | plan | 44827 | 229248 | 13069 | 0 | $0.0153 |
| Survey area 2 planes triangles | plan | 42995 | 386560 | 18618 | 0 | $0.0188 |
| Survey area 3 bounding boxes | plan | 30335 | 138752 | 9302 | 0 | $0.0105 |
| Survey area 4 tests docs | plan | 58214 | 501120 | 16702 | 0 | $0.0203 |
| Cross-check survey findings | plan | 49278 | 397824 | 13796 | 0 | $0.0169 |
| Review and advance Z1 | plan | 39450 | 374144 | 3897 | 0 | $0.0094 |
| Write plan-b user story suite | plan | 43843 | 341504 | 10543 | 0 | $0.0139 |
| User test A: check-the-geometry/run-the-program-checks | user-tester | 22119 | 60544 | 3302 | 0 | $0.0055 |
| User test B: check-the-geometry/run-the-program-checks | user-tester | 14666 | 40192 | 903 | 0 | $0.0029 |
| User test A: render-the-scene/render-the-fixed-scene | user-tester | 17961 | 71424 | 3753 | 0 | $0.0052 |
| User test B: render-the-scene/render-the-fixed-scene | user-tester | 20366 | 32000 | 1943 | 0 | $0.0043 |
| User test merge: plan-b | user-report-merger | 18425 | 29056 | 1858 | 0 | $0.0040 |
| Detail R1 remediation phase | plan | 75869 | 1289472 | 21079 | 0 | $0.0279 |
| Audit R1 phase spec | plan | 61682 | 116096 | 20182 | 0 | $0.0217 |
| Implement phase R1 | phase-implementer | 56026 | 947712 | 7638 | 0 | $0.0158 |
| Review phase R1 implementation | phase-implementation-reviewer | 36528 | 26240 | 6510 | 0 | $0.0095 |
| Review and advance R1 | plan | 43229 | 241536 | 5020 | 0 | $0.0102 |
| Release plan-b | release | 137875 | 5766400 | 44768 | 0 | $0.0648 |
| Fix three code-comment findings | release | 29261 | 414464 | 4957 | 0 | $0.0086 |
| Plan plan-c | plan | 138815 | 7497600 | 52757 | 0 | $0.0750 |
| Implement phase C1 | phase-implementer | 74387 | 1508096 | 23764 | 0 | $0.0299 |
| Review plan-c phase C1 | phase-implementation-reviewer | 74474 | 95488 | 10082 | 0 | $0.0175 |
| Review plan-c phase C1 pass 2 | phase-implementation-reviewer | 70526 | 95360 | 8489 | 0 | $0.0160 |
| Review plan-c phase C1 pass 3 | phase-implementation-reviewer | 55560 | 26752 | 6929 | 0 | $0.0126 |
| Review and advance C1 | plan | 86477 | 823552 | 19123 | 0 | $0.0269 |
| Audit C3 phase spec | plan | 36380 | 20224 | 10951 | 0 | $0.0121 |
| Implement phase C3 | phase-implementer | 25818 | 1122688 | 8568 | 0 | $0.0124 |
| Review phase C3 implementation | phase-implementation-reviewer | 18196 | 51584 | 8069 | 0 | $0.0077 |
| Review phase C3 whole range | phase-implementation-reviewer | 21353 | 140800 | 7265 | 0 | $0.0080 |
| Review and advance C3 | plan | 97027 | 887040 | 24889 | 0 | $0.0321 |
| Audit Z1 phase spec | plan | 56830 | 20224 | 9390 | 0 | $0.0142 |
| Survey area A: PNG writer | plan | 22810 | 111360 | 3334 | 0 | $0.0058 |
| Survey area B: command line | plan | 24985 | 74880 | 4615 | 0 | $0.0067 |
| Survey area C: render and progress | plan | 26889 | 141184 | 4489 | 0 | $0.0072 |
| Survey area D: docs touched | plan | 45583 | 289280 | 20492 | 0 | $0.0200 |
| Cross-check closing survey | plan | 36605 | 204544 | 11028 | 0 | $0.0127 |
| Write plan-c user story suite | plan | 53171 | 642048 | 20085 | 0 | $0.0220 |
| User test A: command-line/reject-a-bad-option | user-tester | 17240 | 128512 | 2335 | 0 | $0.0044 |
| User test B: command-line/reject-a-bad-option | user-tester | 15263 | 55168 | 1233 | 0 | $0.0032 |
| User test A: command-line/use-the-default-settings | user-tester | 18545 | 118784 | 2727 | 0 | $0.0048 |
| User test B: command-line/use-the-default-settings | user-tester | 14987 | 41856 | 764 | 0 | $0.0028 |
| User test A: output/save-a-png-image | user-tester | 18246 | 175616 | 2176 | 0 | $0.0046 |
| User test B: output/save-a-png-image | user-tester | 1991 | 53760 | 1010 | 0 | $0.0011 |
| User test A: output/save-a-ppm-image | user-tester | 15711 | 56192 | 1524 | 0 | $0.0034 |
| User test B: output/save-a-ppm-image | user-tester | 14993 | 41088 | 1146 | 0 | $0.0031 |
| User test A: progress/watch-the-progress-line | user-tester | 6026 | 132736 | 3222 | 0 | $0.0032 |
| User test B: progress/watch-the-progress-line | user-tester | 15720 | 41472 | 1753 | 0 | $0.0035 |
| User test merge: plan-c | user-report-merger | 25478 | 61568 | 1512 | 0 | $0.0049 |
| Release plan-c | release | 87577 | 2042368 | 16827 | 0 | $0.0294 |
| Release hotfix | release | 251207 | 8072704 | 94408 | 0 | $0.1185 |
| Four logo candidates | release | 50788 | 780160 | 8593 | 0 | $0.0151 |
| Usage and development pages | release | 60107 | 871040 | 10487 | 0 | $0.0179 |
| Technical pages and diagram | release | 49632 | 364288 | 1869 | 0 | $0.0097 |

The summary covers this half's plans, releases, coordinator and documentation hotfix.

Cost uses the four configured rates of the run's model. Uncached write includes reasoning. Those rates are the configured off-peak rates. A peak-hour run costs twice them.
