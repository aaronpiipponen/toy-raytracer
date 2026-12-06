# Run summary

Run: `serial`

| Measure | Value |
|---|---|
| Model | opencode-go/deepseek-v4.1-flash#low |
| Started | 2026-12-06T03:27:43+02:00 |
| Hotfix complete | 2026-12-06T05:51:55+02:00 |
| Wall clock to the hotfix | 2h 24m 11s |
| Sessions | 66 |
| Uncached read tokens | 3839198 |
| Cached read tokens | 58119296 |
| Uncached write tokens | 1049001 |
| Cached write tokens | 0 |
| Cost | $1.3796 |

| Session | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|
| Plan plan-a | 138763 | 7079424 | 46919 | 0 | $0.0702 |
| Implement phase A1 | 51756 | 1269120 | 13359 | 0 | $0.0196 |
| Review phase A1 implementation | 39731 | 36992 | 12908 | 0 | $0.0138 |
| Review and advance A1 | 89782 | 1223424 | 17628 | 0 | $0.0277 |
| Detail active phase A2 | 53842 | 812928 | 20947 | 0 | $0.0231 |
| Audit A2 glass phase spec | 38555 | 20608 | 24448 | 0 | $0.0205 |
| Implement phase A2 | 42386 | 999296 | 8303 | 0 | $0.0143 |
| Review A2 glass implementation | 44881 | 26368 | 4435 | 0 | $0.0095 |
| Review and advance A2 | 75513 | 1553792 | 26395 | 0 | $0.0318 |
| Audit A3 phase spec | 47920 | 20992 | 20130 | 0 | $0.0193 |
| Implement phase A3 | 53063 | 758400 | 7553 | 0 | $0.0148 |
| Review phase A3 implementation | 40109 | 26624 | 4902 | 0 | $0.0090 |
| Review A3 and detail Z1 | 52663 | 609408 | 18692 | 0 | $0.0209 |
| Audit Z1 phase spec | 26649 | 81280 | 14623 | 0 | $0.0130 |
| Survey materials area | 30268 | 63744 | 7046 | 0 | $0.0090 |
| Survey hit record area | 31916 | 171648 | 5105 | 0 | $0.0084 |
| Survey render and randomness | 34905 | 118528 | 9240 | 0 | $0.0111 |
| Survey tests docs decisions | 39714 | 287360 | 10382 | 0 | $0.0130 |
| Cross-check survey claims | 40524 | 206720 | 11710 | 0 | $0.0137 |
| Close out Z1 | 27172 | 219520 | 3921 | 0 | $0.0071 |
| Release plan-a | 63953 | 917504 | 9160 | 0 | $0.0178 |
| Plan plan-b | 126936 | 4809344 | 46137 | 0 | $0.0612 |
| Implement phase B1 | 46389 | 557184 | 4888 | 0 | $0.0116 |
| Review phase B1 implementation | 40271 | 26240 | 3628 | 0 | $0.0083 |
| Review and advance B1 | 86689 | 913280 | 30921 | 0 | $0.0343 |
| Audit detailed phase B2 | 47287 | 121600 | 28313 | 0 | $0.0244 |
| Implement phase B2 | 48240 | 1104896 | 9532 | 0 | $0.0163 |
| Review phase B2 implementation | 44617 | 26368 | 10699 | 0 | $0.0132 |
| Review and advance B2 | 87332 | 919808 | 37950 | 0 | $0.0386 |
| Audit B3 phase spec | 70976 | 139392 | 12073 | 0 | $0.0183 |
| Implement phase B3 | 54345 | 1360256 | 12053 | 0 | $0.0195 |
| Review B3 bounds phase | 35371 | 36736 | 7066 | 0 | $0.0097 |
| Review and advance B3 | 102852 | 1371136 | 30604 | 0 | $0.0379 |
| Audit detailed phase Z1 | 58631 | 130688 | 15032 | 0 | $0.0182 |
| Delta re-audit Z1 fixes | 31313 | 20352 | 2764 | 0 | $0.0064 |
| Z1 area 1 hit record | 26204 | 176000 | 7964 | 0 | $0.0092 |
| Z1 area 2 plane triangle | 32986 | 110208 | 6460 | 0 | $0.0092 |
| Z1 area 3 boxes scene | 30605 | 181632 | 12399 | 0 | $0.0126 |
| Z1 area 4 tests docs | 39935 | 358528 | 10826 | 0 | $0.0136 |
| Z1 cross-check survey | 45007 | 442752 | 16169 | 0 | $0.0178 |
| Complete and advance Z1 | 54422 | 645632 | 6869 | 0 | $0.0142 |
| Release plan-b | 116631 | 3359360 | 38102 | 0 | $0.0504 |
| Plan plan-c | 111544 | 3766912 | 28793 | 0 | $0.0453 |
| Implement phase C1 | 95868 | 1992064 | 23404 | 0 | $0.0344 |
| Review plan-c phase C1 | 55679 | 27008 | 9013 | 0 | $0.0138 |
| Re-review plan-c phase C1 | 59958 | 27008 | 7892 | 0 | $0.0138 |
| Review and advance C1 | 97949 | 1001344 | 26603 | 0 | $0.0337 |
| Audit C3 phase detail | 57619 | 121344 | 13702 | 0 | $0.0172 |
| Implement phase C3 | 24513 | 943616 | 5967 | 0 | $0.0101 |
| Review C3 progress line | 41649 | 26240 | 3530 | 0 | $0.0084 |
| Review and advance C3 | 80106 | 1181696 | 20933 | 0 | $0.0281 |
| Audit Z1 closing-survey phase | 41663 | 20608 | 11894 | 0 | $0.0134 |
| Delta re-audit Z1 fixes | 13881 | 39680 | 1005 | 0 | $0.0028 |
| Invariant review C3 diff | 37865 | 25600 | 3204 | 0 | $0.0077 |
| Survey PNG writer area | 21559 | 54144 | 2575 | 0 | $0.0049 |
| Survey command line area | 45012 | 220032 | 13049 | 0 | $0.0152 |
| Survey render loop area | 19158 | 111488 | 3279 | 0 | $0.0052 |
| Survey docs and plan records | 34972 | 257792 | 8861 | 0 | $0.0113 |
| Cross-check Z1 findings | 80326 | 932864 | 25766 | 0 | $0.0303 |
| Complete Z1 after user acceptance | 83112 | 836736 | 15814 | 0 | $0.0245 |
| Release plan-c | 86003 | 2836608 | 16724 | 0 | $0.0314 |
| Release hotfix | 146309 | 5992064 | 54550 | 0 | $0.0727 |
| Logo candidates for toy-raytracer | 51929 | 658816 | 16051 | 0 | $0.0194 |
| Write docs pages and diagram | 102975 | 2542464 | 44423 | 0 | $0.0497 |
| Write root README | 79133 | 724224 | 21564 | 0 | $0.0270 |
| Audit new documentation | 79312 | 463872 | 22150 | 0 | $0.0266 |

The summary covers this half's plans, releases, coordinator and documentation hotfix.

Cost uses the configured four rates; uncached write includes reasoning. The DeepSeek rates are off-peak; a peak-hour run costs twice this.
