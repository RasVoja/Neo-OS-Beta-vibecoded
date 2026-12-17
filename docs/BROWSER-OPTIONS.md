# Browser: what to take from Opera, Vivaldi, Zen and Brave

Owner decision (12 December 2026). In the roadmap: steps 700 to 703 (1.0) and 704 to 707 (1.1), chosen by the owner on 12 December 2026.

Base: one Browser, WebKit first, Gecko second, Chromium third (1.2). Default search Mojeek, DuckDuckGo NoAI quick choice, SearXNG extra, never Google. All options are x86_64 first (ARM stub), [lite], and depend on step 894 (the Voyager base, the first browser of 1.0) and step 251 (second engine).

## A. Privacy

| # | Option | Inspired by (source, platform, year) | Version | pm | Menu | Serbian angle |
|---|---|---|---|---|---|---|
| P1 | **Shield per site**: ads, trackers, third-party cookies, scripts; blocked count on the button; per-site exception | Brave Shields (Brave, 2019); uBlock Origin (Firefox/Chrome, 2014); Vivaldi blocker (2020) | 1.0 | 1.5 | Browser › Privacy › Shield; Lock › Browser | regional filter lists for .rs sites (to be checked) |
| P2 | **Reject cookie banners by itself** | Brave cookie consent blocking (2023); Consent-O-Matic (Aarhus University, 2019) | 1.0 | 0.5 | Privacy › Cookie banners | understands Serbian banners; Serbian data law ZZPL (2018) |
| P3 | **Clean links**: strip utm/fbclid, skip tracking redirects and AMP | Brave debouncing and de-AMP (2021-2022); Firefox Query Parameter Stripping (2022) | 1.0 | 0.3 | Privacy › Clean links; right-click › Copy clean link | |
| P4 | **HTTPS only** | HTTPS Everywhere (EFF, 2010); Firefox HTTPS-Only (2020); Brave (2021) | 1.0 | 0.2 | Privacy › HTTPS only | |
| P5 | **Forget this site** when its tab closes | Brave Forgetful Browsing (2023) | 1.0 | 0.3 | right-click on tab › Forget site | |
| P6 | **Fingerprint protection** (random canvas, audio, fonts) | Brave farbling (2020); Tor Browser letterboxing (2019) | 1.1 | 1.5 | Privacy › Fingerprint | |
| P7 | **Private window through Tor** (Tor from the Linux box) | Brave Private Window with Tor (2018); Tor Browser (2008) | 1.1 | 1 | File › New Tor window | |
| P8 | **Containers**: separate cookies per purpose (work, bank, games), tied to 1.1 profiles | Firefox Multi-Account Containers (Mozilla, 2017); Zen Workspaces (2024) | 1.1 | 1 | View › Container | |
| P9 | **Sync without a company cloud**: end-to-end encrypted, only between your own Neo PCs (LAN, Hive) | Vivaldi Sync (2017); Firefox Sync (2007) | 1.1 | 1 | Settings › Sync | |
| P10 | **Defence at the door**: pop-ups, fake notifications, autoplay, redirects; offline lists of malicious and phishing sites; Quarantine + ClamAV for downloads; a sandbox per tab | Opera pop-up blocker (2000, to be checked); Gatekeeper (Mac OS X, 2007); ClamAV (2002); URLhaus (2018) | 1.1 (707) | 1.5 | Privacy › Pop-ups, Quarantine | recognises fake prize and "parcel waiting" scams in Serbian |
| P11 | **WireGuard VPN** in the network settings, off by default, not in the Browser | WireGuard (Jason A. Donenfeld, 2015; Linux 5.6, 2020) | 1.1 (706) | 1.5 | Settings › Network › VPN | the diaspora to their own Neo in Serbia |

## B. Customisation

| # | Option | Inspired by (source, platform, year) | Version | pm | Menu | Serbian angle |
|---|---|---|---|---|---|---|
| C1 | **Speed Dial** (site tiles on a new tab) | Opera Speed Dial (Opera 9.2, 2007); Vivaldi (2016) | 1.0 | 0.3 | View › Speed Dial | Serbian starter set: eUprava, RTS, Mojeek; Cyrillic/Latin names |
| C2 | **Vertical tabs and compact mode** | Vivaldi (2016); Zen (2024); Edge (2021) | 1.0 | 0.5 | View › Tabs on the side | |
| C3 | **Tab stacks** | Vivaldi Tab Stacks (2016) | 1.0 | 0.4 | right-click › Stack tabs | |
| C4 | **Two pages side by side** | Vivaldi Tab Tiling (2016); Zen Split View (2024); Haiku Stack & Tile (2010) | 1.0 | 0.5 | View › Split view | |
| C5 | **Tab workspaces = Neo Projects** | Vivaldi Workspaces (2022); Zen Workspaces (2024); Lisa (1983) | 1.0 | 0.4 | Window › Project | |
| C6 | **Quick commands** (type an action, tab, history entry) | Vivaldi Quick Commands (2016) | 1.0 | 0.4 | Win+K in the Browser | works in Serbian and English, Cyrillic/Latin |
| C7 | **Mouse gestures** | Opera (Opera 5, 2001, year to be checked); Vivaldi (2016) | 1.0 | 0.3 | Settings › Gestures | |
| C8 | **Browser themes follow the Neo look**, optionally by time of day | Vivaldi Theme Schedule (2020); Zen Mods (2024) | 1.0 | 0.3 | View › Theme | I love Serbia and Yugonostalgia looks in the Browser too |
| C9 | **Sleeping tabs + RAM, CPU, network limits** | Vivaldi Hibernate Tabs (2016); Opera GX Control (2019) | 1.0 | 0.5 | Tab › Sleep; Caretaker shows it | |
| C10 | **Reader** with Read aloud (SPEAK) | Safari Reader (Apple, 2010); Vivaldi Reader View (2016) | 1.0 | 0.3 | View › Reader | Piper Serbian voice |
| C11 | **Page in Cyrillic or Latin** in one click | Neo idea; similar Firefox add-ons exist (name and year to be checked) | 1.0 | 0.3 | View › Cyrillic/Latin | purely Serbian feature |
| C12 | **Command chains** | Vivaldi Command Chains (2021); Amiga ARexx (1990) | 1.1 | 0.5 | Settings › Chains | |
| C13 | **Side panel** with sites and Neo programs (Notes, Clips, Letter) | Vivaldi Web Panels (2015); Opera Sidebar (2017) | 1.1 | 0.6 | View › Side panel | |
| C14 | **Peek at a link** without a new tab | Zen Glance (2024); Arc Peek (2023) | 1.1 | 0.3 | right-click › Peek | |
| C15 | **Video pops out** into its own window | Opera Video Pop-out (2016) | 1.1 | 0.3 | right-click on video › Pop out | |
| C16 | **Whole-page capture** into Clips | Vivaldi Capture (2016) | 1.1 | 0.2 | File › Capture whole page | |

## Totals

| Version | Options | pm |
|---|---|---|
| 1.0 (end of roadmap) | P1-P5, C1-C11 (16) | ~7.0 |
| 1.1 | P6-P11, C12-C16 (11) | ~9.4 |

## Not taken

| What | Why |
|---|---|
| Opera Aria, Brave Leo (AI) | no AI from a company cloud; the only assistant is Neo Assistant in 1.2 |
| Brave Rewards, BAT, crypto wallet | ads and crypto are not Neo |
| Opera free "VPN", Opera Turbo | traffic goes through company servers; Tor (P7) and your own WireGuard (P11) instead |
| Brave Search as default | has AI answers; Mojeek stays |
| Vivaldi mail, calendar, RSS inside the browser | Letter, Calendar and the News tile already do that (grow a program, don't duplicate) |

## Privacy the Neo way (short)

- Everything that protects is **on from day one**, no account, no company cloud.
- **One switch per site** (Shield); Lock shows all Browser traffic.
- **Win key** shortcuts: Win+Shift+N private window, Win+Shift+T Tor window (1.1), Win+Shift+Del forget site, Win+K quick commands.
- **Never Google by default**, search without AI (Mojeek).
- Passwords only in **Keyring**, sync only between your own computers.
- Neo DOS: `BROWSER SHIELD`, `BROWSER FORGET <site>`.
