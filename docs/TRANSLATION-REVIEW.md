# Serbian check of the desk, the menus and Neo DOS (step 758)

The owner asked (12 December 2026) for a check of every Serbian word in the programs and Neo DOS: wrong or meaningless phrases, menu items and shortcuts that do not say the real action, and English left in Serbian. About 805 Serbian and English pairs in `user/` were read, plus every Neo DOS message without a Serbian version. Serbian version: [TRANSLATION-REVIEW.sr.md](TRANSLATION-REVIEW.sr.md).

## Fixed

| Where | Was | Now | Why |
| --- | --- | --- | --- |
| Menu bar, the *View* menu | Izgled | **Prikaz** | *Izgled* is the name of the look item inside the same menu (Izgled › Izgled); *Prikaz* is the usual Serbian word for View, and the docs already use it |
| View menu, Help topic | Ekran i karta | **Ekran i grafička kartica** | *karta* is a map or a ticket; a graphics card is *grafička kartica* |
| Help topic *Screen and card* | GFX pokazuje kartu i monitor | GFX pokazuje **grafičku karticu** i monitor | same |
| The RESET question (Restart, Shut down, Cancel) | Ponovo | **Restartuj** | *Ponovo* alone means *again* and does not say what happens |
| The Grim Reaper's buttons and its Help topic | Ponovo | **Restartuj** | same |
| A window's right-click menu | Napred | **U prvi plan** | *Napred* reads as *forward* or *next*; the action brings the window to the front |
| The Caretaker, a paused task's button | Dalje | **Kreni** | *Dalje* means *next*; the button resumes the task (Go) |
| KIT GADGETS | Pita, Stubići | **Kružni grafikon, Stubičasti grafikon** | *pita* is a pastry; these are the chart names |
| KEYS FROM MAC, Command+Q | zatvori kućicu (X) | zatvori **prozor** (X) | the action closes the window |
| KIT LIST | Drugi klik okreće red | Drugi klik **obrće redosled** | *red* is also a row; it is the order that turns round |
| Neo DOS, about 35 messages only in English | e.g. *Deleted*, *Renamed*, *The Bin is empty.*, *Look:*, EDIT, CMP, GRAB, ENVARC:, RAM:, Restart, NOTIFY, TOUR | in Serbian (Latin and Cyrillic) when `lang` is `sr` or `cyr`; English stays word for word | English left in Serbian |
| First start line | English only | Serbian too | same |

## Decided by the owner (30 December 2026)

| # | Where | Decision | Done in code |
| --- | --- | --- | --- |
| 1 | Neo menu, RESET question | *Laku noć* stays | nothing to change |
| 2 | Shift+Alt+Alt | **topli restart** (warm restart): it restarts Neo without the BIOS (step 616), so it is not a reset to the BIOS | tour, HELP, Kit tip, boot test (EN *warm restart*) |
| 3 | The tour | **Obilazak** everywhere (*tura*, *tutorijal* only as search words) | Neo menu, window title, Help line, Dijana, Neo DOS TOUR lines, Prefs row |
| 4 | Save | **Sačuvaj** everywhere instead of *snimi* for saving (recording stays *snimi*) | *Sačuvaj na DH0:*, *Sačuvano*, *nije sačuvan*, `RESTART (sačuvaj stanje…)`, `SACUVAJ` next to `SNIMI` in STATE and TALAS |
| 5 | GFX PROFILE | **nedostupno** (EN *unavailable*), and on hover Dijana says what is missing to use it | the word in Neo DOS; the hover is new step **1442** |
| 6 | TOUCH | **Dodirnuto:** (it is an action) | Neo DOS |
| 7 | Dijana's bark | **Vau!** and **Av!** in turn | desk, click on Dijana |
| 8 | INSTALL CHECK | **Neo nije u spisku firmvera.** | Neo DOS |
| 9 | Time Traveller | *Povratna karta* stays | nothing to change |

## For the owner to decide (answered on 30 December 2026, see above)

| # | Where | Now | Question |
| --- | --- | --- | --- |
| 1 | Neo menu, RESET question | *Laku noć* = Shut down | Keep the playful *Laku noć*, or write *Isključi* (what every other system says)? |
| 2 | Shift+Alt+Alt | the tour says *meki reset*, ACCESS KEYS says *topli restart* | One name for both? (proposal: *topli restart*, as in the docs of step 616) |
| 3 | The tour itself | *Prvi koraci* on the desk, *Obilazak* in Neo DOS, *tura* in Prefs, the owner says *tutorijal* | One word? (proposal: *Prvi koraci* everywhere, *tutorijal* only as a search word) |
| 4 | Grim Reaper button | *Sačuvaj* (EN *Save report*) | *Sačuvaj izveštaj* does not fit the 100 px button; keep *Sačuvaj*? |
| 5 | GFX PROFILE | *sivo* for a greyed-out choice | *nedostupno*, or keep *sivo*? |
| 6 | TOUCH | *Datum osvežen:* (EN *Touched*) | fine, or *Dodirnuto*? |
| 7 | Dijana's bark | *Vau!* | *Av!* is the Serbian bark; change? |
| 8 | INSTALL CHECK | *Neo nije bio u spisku firmvera.* | *nije bio* (was not) for *No Neo entry*; make it *Neo nije u spisku firmvera.*? |
| 9 | Time Traveller | *Povratna karta* (return ticket) | the joke stays, or *zapis za vraćanje*? |

These nine questions are test tasks in [REAL-PC-TEST.md](REAL-PC-TEST.md), section 4au: the owner decides them later (16 December 2026).

## Not done yet

- About 120 Neo DOS lines are still English only: command usage lines (`COPY <from> <to>` and the like, where only *<file>*, *<name>* would change), BENCH and sysbench lines, GURU, kernel error lines (*cannot ask the kernel*), the EDIT key line, STARTUP's *Running*. A follow-up round can take them.
- The old test lists (REAL-PC-TEST 4n, 4ad and others) say *Izgled ›* for the View menu; from the next ISO it is *Prikaz ›*.

Inspired by: the Serbian localisation of GNOME and LibreOffice (*Prikaz* for View, *grafička kartica*).
