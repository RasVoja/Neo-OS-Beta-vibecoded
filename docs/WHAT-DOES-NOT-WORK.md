# What does not work (yet, or never)

**English** · [Srpski](WHAT-DOES-NOT-WORK.sr.md) · Updated 31 December 2026, test ISO S-189 (build ca79391)

The owner (31 December 2026): *"Name at once what is known not to work, stress it in the promo, the docs and a separate file."* This is that file. It is said first, before any list of features, so nobody installs Neo expecting what it does not do. In the system the same list will be Help › **What does not work** and Neo DOS `KNOWN` / `NERADI` (steps 1761 to 1767 in [ROADMAP-1.0.md](ROADMAP-1.0.md)). The free paths that make each limit smaller: [FAIR-LIMITS.md](FAIR-LIMITS.md).

Four kinds, as in the system:

| Kind | Meaning |
| --- | --- |
| **Never** | Cannot work in Neo, and the reason is outside our hands (the maker blocks it, a closed licence, no free driver). Only the owner adds or removes these. |
| **Waiting for upstream** | Needs work in a free project Neo is built on (Linux, Mesa, WebKit, Wine and others). |
| **We are on it** | On the roadmap; the priority says how soon. |
| **Fixed in S-xxx** | Fixed; kept here for one release so testers can check it. |

## Today: what is known not to work (31 December 2026)

Neo is at about 6.5 % of the 1.0 estimate. These are the gaps a tester meets now.

| What | Kind | Priority | What to do instead | Step |
| --- | --- | --- | --- | --- |
| **ARM (Raspberry Pi 5 and others) is untested** on real hardware; in QEMU an intermittent boot failure is open | We are on it (waits for an ARM tester) | HIGH once a tester reports | Use an x86_64 PC; ARM testers, please report | ARM rule |
| **No Linux box yet**: no Flatpak programs, so no GIMP, Inkscape, Kdenlive, Firefox, Steam or Linux games | We are on it | TOP (blocks many steps) | Use Neo's own programs (Quill, NeoFilm, Gramophone, Calendar, Sheet) | 632, 723-727 |
| **No web browser yet** (Voyager is planned, not coded) | We are on it | TOP after the Linux box | Use another system for the web for now | 894, 700-703 |
| **Wine for Windows programs is not there** | We are on it | after the Linux box | none yet | 1769 |
| **Built-in sound on boards that put the codec on USB** (for example the ASRock WRX80 Creator, Realtek ALC1220 over USB) gives "no codec" | We are on it | HIGH | None yet on such boards; step 689 brings USB sound | 689 |
| **The Intel Arc B580 desk runs on the simple screen** (no native display engine yet; first part 1260 waits for the owner's test) | We are on it | TOP | Works at 1920 x 1080 in basic mode | 1260 |
| **Bluetooth and Wi-Fi are first parts only**, tested in QEMU, not yet on the real PC | We are on it | HIGH | Use the LAN cable (Intel, Realtek, Marvell first part) | 625-628 |
| **Tested on one real PC only** (Threadripper PRO 3945WX, Arc B580); other PCs are not checked | We are on it | HIGH | Report your PC through the Tester's desk | 691, 1780 |
| **Quill does not read RTF** yet (DOCX and ODT work) | We are on it | normal | Save as DOCX or ODT on the other computer | 766 |
| **RAD: in memory does not survive a restart on the WRX80** (ECC clears the RAM) | Never on that board (hardware) | none | RAD: is saved to the disk at shutdown instead | 616 |
| **Dual boot with Windows** is checked only on the owner's PC, not on many Windows 10 and 11 installs | We are on it | HIGH | **Write down your BitLocker key before you test** | 673 |

## Never: what cannot work in Neo, and why

| What | Why | What Neo offers instead |
| --- | --- | --- |
| Online games whose anti-cheat runs in the Windows kernel and whose maker does not allow Linux | The game maker decides; no free project can change it | Windows on a second disk, started from Neo's boot menu (673, 1776) |
| Protected streaming video (Widevine) **shipped on the ISO** | Closed licence; no free system may ship it | Voyager asks once and fetches it only if you say yes (1782, 1.1) |
| Windows drivers for hardware | Neo is not Windows; it uses Neo's own and Linux drivers | The Neo hardware list before buying (1780) |
| Windows programs that need their own kernel driver (some copy protection, some VPNs and system tools) | Wine runs programs, not Windows kernel drivers | *Instead of* page (1195, 1771) |
| macOS and iOS programs | Closed systems with no free way to run them | *Instead of* page, the Suitcase import (1560-1578) |
| Cloud AI from any company inside Neo | The owner's rule: no company cloud AI in the product | The Neo Assistant, offline (1.2) |

## Waiting for upstream

| What | Project | What Neo does meanwhile |
| --- | --- | --- |
| The newest graphics cards, Wi-Fi and Bluetooth chips on the day they are sold | Linux kernel, Mesa, linux-firmware | Basic mode with a calm note (1779); *Newest* driver channel in 1.1 (1777) |
| Sites built only for Chrome | WebKit | Second engine per tab, Firefox from the Linux box (251, 1781); broken sites reported upstream (1783) |
| Windows games and programs that Wine and Proton do not run yet | Wine, Proton | Labels on the shelf and in the Treasury (1768, 1773) |

## How to report, and how the priority is set

- **Now**: open an Issue on GitHub or use the Tester's desk list in [REAL-PC-TEST.md](REAL-PC-TEST.md); `BUGREPORT` (813) already builds a report with private data removed.
- **Later in 1.0**: *This does not work* in every program's Help menu, on the right-click of every icon, and a draft the system writes itself after a crash or a freeze. Nothing is sent without your yes (1763, 1764).
- **Priority** (1765): number of reports × weight (loses data 5, does not start 4, wrong result 3, slow 2, looks wrong 1), plus the owner's TOP or HIGH. Bugs that can be fixed at once are fixed in the same PR (the BUGFIX rule).

## In the promo

Every promo page, brochure and video that lists what Neo does carries the short *Fair limits* text ([FAIR-LIMITS.md](FAIR-LIMITS.md#fair-limits-text-for-readme-docs-and-promo)) and a link to this page. No *Never* item is ever shown as a feature, and nothing in *We are on it* is shown without "planned for 1.0" (or 1.1, 1.2).

See also: [FAIR-LIMITS.md](FAIR-LIMITS.md), [STATUS.md](STATUS.md), [COMPARISON.md](COMPARISON.md#where-nbpos-is-not-proven).
