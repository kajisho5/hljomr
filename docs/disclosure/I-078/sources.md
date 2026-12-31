# Sources and search log

[I-078](README.md) · [Japanese patent review](prior-art-jp.md) · 1 January 2027 JST

All attempts were made on 31 December 2026 and in the first hour of 1 January 2027 JST from one cloud computer. A failed source is recorded as failed. We did not work around refusals or automated-access rules.

## Sources that answered

| Source | What it supplied | Limit |
| --- | --- | --- |
| [Google Patents](https://patents.google.com/) publication pages | Japanese claims, dates, assignee names and family lists | Pages were fetched one at a time, at least 150 seconds apart, after earlier requests were refused with HTTP 503. The last five attempts, from 23:53 on 31 December to 00:57 on 1 January, were also refused with a notice about automated queries, so we stopped. Text is machine-readable copy of the gazette and can contain recognition errors |
| [EPO Linked Open EP Data](https://data.epo.org/linked-data/) | 508 European publications from January 2018 to September 2026 by Yamaha (241), Roland (140) and Casio (127) in G10H, G10K 15, G10D or G10C, with titles, abstracts and Japanese priority numbers | It holds European publications only. It gives no Japanese grant number and no Japanese claims. No entry was returned for the Korg names tried |
| USPTO full-text PDFs | Priority data on the front pages of US 12770606, 5317104, 12039960 and 11562723 | US documents only. They give no Japanese claims |
| General web search | Leads to Japanese grant numbers | It is not a patent database. Coverage and order are unknown |

## Sources that could not be used

| Source | Result |
| --- | --- |
| [J-PlatPat](https://www.j-platpat.inpit.go.jp/) | Not searched. The [terms](https://www.inpit.go.jp/j-platpat_info/guide/j-platpat_notice.html) prohibit robotic access |
| [PATENTSCOPE](https://patentscope.wipo.int/) | Not searched. The [terms](https://www.wipo.int/en/web/patentscope/data/terms_patentscope) prohibit automated queries |
| [Espacenet](https://worldwide.espacenet.com/) | HTTP 403 |
| EPO Open Patent Services | HTTP 403 without a registered key |
| Google Patents search page | One attempt before we read the site rules, which do not allow automated use of that page. It was not used after that |
| Google Patents public dataset in BigQuery | Needs an account, which was not available |
| [J-GLOBAL](https://jglobal.jst.go.jp/) | HTTP 503 during maintenance. Its entries were seen only as web search extracts |
| Justia and ipforce.jp | HTTP 403. ipforce.jp lists were seen only as web search extracts |
| FreePatentsOnline, Patent-i and astamuse | No connection |

## Terms

Applicants were ヤマハ, カシオ計算機, ローランド and コルグ. Classification was G10H, with G10K 15, G10D and G10C added for European records. Japanese terms were 楽音合成, 物理モデル, 共鳴弦, 簧, 管体, 打撃, 消音, ウェーブガイド and モーダル合成. Web queries also used リード, 管楽器, 共鳴音, 閉ループ and 遅延. European abstracts were filtered for physical model, resonance, sympathetic, waveguide, modal, string vibration, reed, wind instrument, damper and strike.

## What remains unread

- The claims of JP 2991037 B2 and of the 13 grants listed as [found but not read](prior-art-jp.md#found-but-not-read).
- Any Japanese publication from JP 2022-045382, and the Japanese family of US 5317104.
- The Japanese side of EP 0124197 and EP 0248527.
- The current legal status of every Japanese right. The status shown by Google Patents is an assumption by that service.
- A complete list of Japanese grants in G10H since 2020. No source we could use supports such a search, so the 14 numbers found cannot be read as a count of relevant patents. Korg and Roland were reached only through web search extracts.
