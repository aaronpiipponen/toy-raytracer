# Run summary

Run: `parallel`

| Measure | Value |
|---|---|
| Model | opencode-go/deepseek-v4.1-flash#low |
| Started | 2026-12-06T03:27:43+02:00 |
| Hotfix complete | 2026-12-06T05:08:55+02:00 |
| Wall clock to the hotfix | 1h 41m 12s |
| Sessions | 83 |
| Uncached read tokens | 5606412 |
| Cached read tokens | 89071360 |
| Uncached write tokens | 1504312 |
| Cached write tokens | 0 |
| Cost | $2.0108 |

| Session | Uncached read | Cached read | Uncached write | Cached write | Cost |
|---|---|---|---|---|---|
| Plan plan-a | 185148 | 8218240 | 75456 | 0 | $0.0977 |
| Plan plan-b | 186233 | 9196160 | 61701 | 0 | $0.0925 |
| Plan plan-c | 128203 | 5139328 | 36285 | 0 | $0.0564 |
| Coordinator | 151620 | 3294464 | 23972 | 0 | $0.0470 |
| Investigate plan-a / plan-b overlap | 54112 | 258688 | 22239 | 0 | $0.0222 |
| Implement phase C1 | 70810 | 1560960 | 20547 | 0 | $0.0276 |
| Implement phase B1 | 49858 | 591232 | 5032 | 0 | $0.0123 |
| Implement phase A1 | 76147 | 1753216 | 24016 | 0 | $0.0311 |
| Review phase B1 implementation | 41248 | 65280 | 2339 | 0 | $0.0078 |
| Review and advance B1 | 100501 | 945280 | 35321 | 0 | $0.0391 |
| Review phase C1 implementation | 55433 | 26752 | 9398 | 0 | $0.0140 |
| Second review of phase C1 | 56324 | 37376 | 21016 | 0 | $0.0212 |
| Review phase A1 implementation | 53697 | 37504 | 8318 | 0 | $0.0132 |
| Review and advance A1 | 73869 | 646528 | 16987 | 0 | $0.0232 |
| Audit B2 phase spec | 37329 | 20736 | 19082 | 0 | $0.0171 |
| Review and advance C1 | 89864 | 2176640 | 28259 | 0 | $0.0370 |
| Audit C3 progress-line phase | 51457 | 173824 | 15473 | 0 | $0.0175 |
| Implement phase C3 | 54578 | 595456 | 5381 | 0 | $0.0132 |
| Detail resolution phases A2r B2r | 125680 | 2081792 | 51763 | 0 | $0.0562 |
| Review phase C3 implementation | 39713 | 26240 | 1561 | 0 | $0.0070 |
| Review and advance C3 | 83825 | 1289600 | 23703 | 0 | $0.0307 |
| Audit plan-c Z1 phase | 68929 | 133376 | 15797 | 0 | $0.0202 |
| Audit plan-a A2r phase spec | 41220 | 20608 | 6331 | 0 | $0.0100 |
| Audit plan-b B2r phase spec | 52105 | 20736 | 26973 | 0 | $0.0241 |
| Survey PNG writer | 35424 | 228736 | 8116 | 0 | $0.0109 |
| Survey command line | 42141 | 169088 | 11049 | 0 | $0.0135 |
| Survey tests and docs | 59102 | 211072 | 12946 | 0 | $0.0173 |
| Survey render loop | 34431 | 93184 | 8591 | 0 | $0.0106 |
| Cross-check survey findings | 56251 | 323328 | 24371 | 0 | $0.0240 |
| Delta re-audit plan-a A2r | 8683 | 39296 | 1592 | 0 | $0.0024 |
| Delta re-audit plan-b B2r | 12438 | 39424 | 7960 | 0 | $0.0068 |
| Implement phase B2r | 74551 | 1106816 | 13914 | 0 | $0.0229 |
| Investigate plan-a / plan-c overlap | 38376 | 81920 | 5253 | 0 | $0.0092 |
| Implement phase A2r | 75914 | 1838592 | 18524 | 0 | $0.0280 |
| Review plan-b B2r note | 69636 | 137344 | 17385 | 0 | $0.0213 |
| Review plan-a A2r implementation | 49072 | 72704 | 6568 | 0 | $0.0115 |
| Review and advance B2r | 104758 | 1877760 | 27348 | 0 | $0.0378 |
| Review and advance A2r | 99170 | 916224 | 25546 | 0 | $0.0330 |
| Audit re-detailed phase B2 | 82578 | 309376 | 29715 | 0 | $0.0311 |
| Audit A2 glass phase spec | 54409 | 117120 | 17775 | 0 | $0.0192 |
| Implement phase A2 | 29028 | 1045760 | 7868 | 0 | $0.0122 |
| Review phase A2 glass | 57091 | 26624 | 4274 | 0 | $0.0112 |
| Implement phase B2 | 67401 | 1345792 | 13397 | 0 | $0.0222 |
| Review and advance A2 | 71108 | 758528 | 17441 | 0 | $0.0234 |
| Review plan-b phase B2 | 49484 | 27264 | 5275 | 0 | $0.0107 |
| Audit A3 phase spec | 34811 | 20352 | 3445 | 0 | $0.0073 |
| Review and advance B2 | 86270 | 985600 | 32979 | 0 | $0.0357 |
| Detail resolution phases | 135205 | 2725632 | 42068 | 0 | $0.0537 |
| Audit B3 phase spec | 49024 | 20480 | 26273 | 0 | $0.0232 |
| Audit plan-c Z1r phase | 36692 | 30336 | 11666 | 0 | $0.0126 |
| Audit plan-a A3r phase | 35625 | 30464 | 18747 | 0 | $0.0167 |
| Delta audit B3 tests block | 52301 | 59648 | 18923 | 0 | $0.0194 |
| Delta re-audit plan-c Z1r | 44038 | 96384 | 6905 | 0 | $0.0110 |
| Delta re-audit plan-a A3r | 16555 | 39552 | 6337 | 0 | $0.0064 |
| Implement phase B3 | 55984 | 1262720 | 10592 | 0 | $0.0185 |
| Review plan-b phase B3 | 58353 | 27136 | 3962 | 0 | $0.0112 |
| Review and advance Z1r | 72672 | 456448 | 11185 | 0 | $0.0190 |
| Implement phase A3r | 52285 | 710912 | 5627 | 0 | $0.0134 |
| Review and advance B3 | 161308 | 3964032 | 43764 | 0 | $0.0623 |
| Review phase A3r diff | 38682 | 26240 | 3302 | 0 | $0.0079 |
| Review and advance A3r | 106528 | 1193600 | 22069 | 0 | $0.0328 |
| Review and advance Z1 | 61413 | 234496 | 8575 | 0 | $0.0151 |
| Release plan-c | 85213 | 1182080 | 17978 | 0 | $0.0271 |
| Audit Z1 phase spec | 64286 | 80640 | 11550 | 0 | $0.0168 |
| Audit plan-b Z1 phase spec | 74101 | 157824 | 15865 | 0 | $0.0211 |
| Survey materials area | 41992 | 210176 | 12305 | 0 | $0.0143 |
| Survey hit record area | 32134 | 193152 | 7264 | 0 | $0.0098 |
| Survey render loop area | 40151 | 212096 | 10175 | 0 | $0.0128 |
| Survey tests and docs area | 43046 | 211712 | 16608 | 0 | $0.0171 |
| Delta re-audit plan-b Z1 | 37083 | 30464 | 1472 | 0 | $0.0065 |
| Final delta audit Z1 wording | 36984 | 19968 | 6848 | 0 | $0.0097 |
| Cross-check survey findings | 58041 | 584064 | 23847 | 0 | $0.0248 |
| Survey B2 plane triangle | 31423 | 140928 | 5728 | 0 | $0.0086 |
| Survey B1 hit record | 36142 | 141056 | 7522 | 0 | $0.0104 |
| Survey B3 bounding boxes | 33036 | 156288 | 6996 | 0 | $0.0096 |
| Survey tests and docs | 81770 | 658432 | 24476 | 0 | $0.0289 |
| Cross-check survey findings | 67878 | 764544 | 40396 | 0 | $0.0367 |
| Release plan-b | 89742 | 1982208 | 18233 | 0 | $0.0303 |
| Release plan-a | 97005 | 3172352 | 19982 | 0 | $0.0361 |
| Release hotfix | 101363 | 2189056 | 16375 | 0 | $0.0316 |
| Logo candidates for README | 77377 | 3645184 | 27545 | 0 | $0.0391 |
| README and setup page | 140531 | 5649664 | 49089 | 0 | $0.0675 |
| Technical and developer pages | 140419 | 6729472 | 45781 | 0 | $0.0687 |

The summary covers this half's plans, releases, coordinator and documentation hotfix.

Cost uses the configured four rates; uncached write includes reasoning. The DeepSeek rates are off-peak; a peak-hour run costs twice this.
