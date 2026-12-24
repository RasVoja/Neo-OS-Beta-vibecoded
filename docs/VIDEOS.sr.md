# Video snimci

[English](VIDEOS.md) · **Srpski**

Svaki Neo video pripada jednoj od dve strane, isto kao i dokumenti (vidi [CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)):

- **Sistem**: Neo Boing Platinum OS na običnim x86_64 PC računarima i ARM pločama. Radi danas ili je u planu za 1.0 i kasnije.
- **Konceptni hardver**: računari Neo 500, 2000 i 4000. Ne postoje; to je ideja za budućnost, i sistem ne zavisi od njih.

Dijana, za sada logo sistema, otvara i zatvara videe o sistemu i sedi u uglu videa o mogućnostima. Konceptni video nosi oznaku *Konceptni hardver · ne postoji* na svakom slajdu koji pokazuje Neo hardver.

**Linkovi kanala u videima i promo materijalu.** Isti linkovi idu i na svaki promo materijal (brošuru, plakat, demo stranu, PDF) kad se sledeći put pravi ili osvežava. Od sledećeg rendera na milestone-u, svaki video o sistemu se završava karticom kanala: [Telegram](https://t.me/neoboing), [Reddit r/neoboing](https://www.reddit.com/r/neoboing/), [Odysee](https://odysee.com/@RasVoja:f) i GitHub, sa Odysee adresom u uglu kadra. Već gotovi videi dobijaju karticu kad se ponovo renderuju; ne renderuju se iznova samo zbog linkova. Videi se objavljuju na Odysee-ju, u NeoBoing plejlisti.

## Sistem

| Video | Srpski | English | Šta prikazuje |
| --- | --- | --- | --- |
| Neo Boing Platinum OS: sistem (1:16) | [NBPOS-sistem-sr.mp4](video/sr/NBPOS-sistem-sr.mp4) | [NBPOS-system-en.mp4](video/en/NBPOS-system-en.mp4) | Pravi snimci ekrana iz QEMU-a: paljenje ISO-a preko BIOS-a i UEFI-ja, prvi prozor, Neo DOS, srpska latinica, drajveri; put ka Genode-u na seL4; zatim šta je u planu za 1.0 (Pločice i Traka, Prvi Sto, plan za AmigaOS, Ormar Pro, sve što ne traži poseban hardver) |
| Šta je novo u sistemu (0:46) | [NBPOS-sta-je-novo-sr.mp4](video/sr/NBPOS-sta-je-novo-sr.mp4) | [NBPOS-whats-new-en.mp4](video/en/NBPOS-whats-new-en.mp4) | Pravi snimci ekrana iz QEMU-a najnovijih koraka: Dijana na Traci (pozdravlja, njuška, drema), njen savet posle greške, laku noć pri gašenju, pločica Merač, raspored tastature na Traci; ispod haube: bez treperenja (bafer u memoriji), USB iza razdelnika, USB i PCI u Neo DOS-u |
| Neo DOS 0.4 (0:53) | [Neo-DOS-0.4-sr.mp4](video/sr/Neo-DOS-0.4-sr.mp4) | [Neo-DOS-0.4-en.mp4](video/en/Neo-DOS-0.4-en.mp4) | Koraci 65 do 92, pravi snimci iz QEMU-a: skripte (ECHO >, EXECUTE, startup-sequence), RENAME, SEARCH, FIND, DIR sa šablonom, DATE i datumi u DIR-u, TOUCH, HEAD, TAIL, WC, SORT, TAC, CMP, NUMBER, CALC, HEXDUMP, ALIAS, REPEAT, WAIT, VERSION |
| Radni sto raste (0:40) | [NBPOS-radni-sto-sr.mp4](video/sr/NBPOS-radni-sto-sr.mp4) | [NBPOS-the-desk-en.mp4](video/en/NBPOS-the-desk-en.mp4) | Koraci 67 do 73: Neo meni iz Dijanine glave, njeno „laku noć”, zatvaranje prozora i spisak prozora na Traci, spuštanje na Traku, sto na ekranu 1920 x 1080 |
| Spreman za prave PC-jeve (0:40) | [NBPOS-pravi-hardver-sr.mp4](video/sr/NBPOS-pravi-hardver-sr.mp4) | [NBPOS-real-hardware-en.mp4](video/en/NBPOS-real-hardware-en.mp4) | Koraci 67 do 75: šta Tvrđava kaže o kartici Intel Arc B580 i ploči AMD WRX80 / Zen 2 (prepoznaje ih, Arc još nema svoj drajver), PCI u Neo DOS-u, NVMe drajver koji ne piše po disku koji nije Neo disk, sat mašine, novi sistemski pozivi 43 do 46 |
| Šta sistem duguje klasicima (0:58) | [NBPOS-klasici-sr.mp4](video/sr/NBPOS-klasici-sr.mp4) | [NBPOS-classics-en.mp4](video/en/NBPOS-classics-en.mp4) | Za ljubitelje AmigaOS-a, klasičnog Mac OS-a, RISC OS-a, BeOS-a i Haiku-a: po jedan slajd za svaki sistem sa pravim snimkom iz QEMU-a onoga što je danas u ISO-u (Neo DOS i startup-sequence, Neo meni i Dijana, Traka, pločice Sat i Merač) i ilustracijom onoga što je u planu, sa oznakom *Koncept · još nije napravljeno*. Dijana je u uglu |
| Piši, pošalji, pričaj (0:47) | [NBPOS-pisi-posalji-pricaj-sr.mp4](video/sr/NBPOS-pisi-posalji-pricaj-sr.mp4) | [NBPOS-write-send-talk-en.mp4](video/en/NBPOS-write-send-talk-en.mp4) | Snimljeno iz HTML demoa, sa oznakom *Plan, još nije kodirano*: tri režima Pera (običan tekst, Markdown, HTML sa prikazom izvora), izvoz, Pošalji kao mejl u Pismo sa šablonom i kašnjenjem slanja, Razgovor sa živim fajlom, prevučenim fajlom i temama, i pregled razreda u Školskoj klupi sa emitovanjem ekrana i zadatkom. Vidi [WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md) |
| Zadaci, temperatura, Mapa (0:40) | [NBPOS-zadaci-mapa-sr.mp4](video/sr/NBPOS-zadaci-mapa-sr.mp4) | [NBPOS-tasks-map-en.mp4](video/en/NBPOS-tasks-map-en.mp4) | Snimljeno iz HTML demoa, sa oznakom *Plan, još nije kodirano*: temperatura na Traci od sive do crvene, Domar sa zadacima i grafikom sata, Neo DOS `TASKS` i `BREAK`, adresa u Peru otvorena u Mapi sa rutom peške, zborna mesta škole i Pošalji lokaciju u Razgovoru. Vidi [TASKS.sr.md](TASKS.sr.md), [MAP.sr.md](MAP.sr.md) |
| Iz MorphOS-a (0:36) | [NBPOS-iz-morphos-a-sr.mp4](video/sr/NBPOS-iz-morphos-a-sr.mp4) | [NBPOS-from-morphos-en.mp4](video/en/NBPOS-from-morphos-en.mp4) | Snimljeno iz HTML demoa, sa oznakom *Plan, još nije kodirano*: traka putanje, ISO montiran desnim klikom, meniji na dugmićima, Isečci, Amiga emulacija u prozoru i preko celog ekrana, čarobnjak za Amigu, disk kao fajl. Vidi [MORPHOS.sr.md](MORPHOS.sr.md) |
| Instaler, drajveri, jedan kit (0:45) | [NBPOS-instaler-kit-sr.mp4](video/sr/NBPOS-instaler-kit-sr.mp4) | [NBPOS-installer-kit-en.mp4](video/en/NBPOS-installer-kit-en.mp4) | Snimljeno iz HTML demoa, sa oznakom *Plan, još nije kodirano*: pet ekrana Instalera sa pregledom hardvera, ponudom drajvera, klizačem diska, planom u rečenicama i zapisom za vraćanje; zatim ListViewer sa 100 000 redova, Traka napretka, Pita grafikon, obaveštenja, Neo ikone i teme. Vidi [INSTALLER.sr.md](INSTALLER.sr.md), [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) |
| Napredne funkcije (0:47) | [NBPOS-napredno-sr.mp4](video/sr/NBPOS-napredno-sr.mp4) | [NBPOS-advanced-en.mp4](video/en/NBPOS-advanced-en.mp4) | Snimljeno iz HTML demoa, sa oznakom *Plan, još nije kodirano*: meni pri pokretanju držanjem Esc, Uređivač pokretanja sa sekundama po redu i *Pokreni kasnije*, Stack & Tile, i Neo DOS skripta koja otvara Pero i šalje Pismo. Vidi [ADVANCED.sr.md](ADVANCED.sr.md) |

### Sledeći video o mogućnostima (u planu)

Sledeći video o mogućnostima sistema pokazaće, sa pravim snimcima ekrana gde kod postoji:

- Uskršnje jaje sa **platinastom lopticom**: pet klikova na Dijanu, loptica skače (demo danas), i `BOING`, `PLAN9`, `ULLA`, `KNIGHT`, `KOAN` i `HAIKU` u Neo DOS-u (u ISO-u danas);
- **Smart Drop**;
- **povlačenje ekrana**, na Amiga način (vidi [AMIGA.sr.md](AMIGA.sr.md)), kad bude iskodirano.

Loptica otvara i zatvara video, padajući na komad platine. Vidi [EASTER-EGGS.sr.md](EASTER-EGGS.sr.md).

### U planu: *Uči sa Neom* (oko 0:50)

Pomoć sa *Pokaži mi*, kratka pomoć u programu, pisano uputstvo, DreamCatcher tabla na dva računara, Razgovor deli zadatak, Školska klupa, Dečja soba i Neo BASIC; poruka *OS sa kojim učiš praveći*. Scenario u [LEARNING.sr.md](LEARNING.sr.md); prva verzija januar 2027 (korak 756), osvežava se svakog meseca (korak 754), sa oznakom *Plan, još nije kodirano* na svakom slajdu funkcije koja još nije kodirana.

## Konceptni hardver

| Video | Srpski | English | Šta prikazuje |
| --- | --- | --- | --- |
| Neo konceptni računar (0:55) | [Neo-konceptni-racunar-sr.mp4](video/sr/Neo-konceptni-racunar-sr.mp4) | [Neo-concept-computer-en.mp4](video/en/Neo-concept-computer-en.mp4) | Neo 500, 2000 i 4000, čipovi, sistem u ROM-u, NVMe kertridži. Svaki slajd je označen kao konceptni hardver |

## Videi o mogućnostima (konceptni materijal)

Pokazuju mogućnosti i ideje jednu po jednu: programe, svakodnevicu, Dijaninu ličnost. Napravljeni su pre nego što su sistem i koncept razdvojeni, pa mešaju oboje. Dana 27. novembra 2026. staro ime *Neo OS* u njima je zamenjeno sa *Neo Boing Platinum OS* (ili sa „sistem” gde u redu nije bilo mesta). Dana 28. novembra 2026. ponovo su renderovani, sa oznakom *Koncept · još nije napravljeno* u gornjem uglu svakog kadra i Dijanom u donjem uglu, a ovde su dodate kopije u 720p.

| Video | Srpski | English | Strana |
| --- | --- | --- | --- |
| Promo video (0:56) | [Neo-promo-video-sr.mp4](video/sr/features/Neo-promo-video-sr.mp4) | [Neo-promo-video-en.mp4](video/en/features/Neo-promo-video-en.mp4) | koncept (mešano) |
| Aplikacije u radu (0:42) | [Neo-aplikacije-u-radu-sr.mp4](video/sr/features/Neo-aplikacije-u-radu-sr.mp4) | [Neo-apps-in-action-en.mp4](video/en/features/Neo-apps-in-action-en.mp4) | koncept (mešano) |
| Ideje na delu (1:41) | [Neo-ideje-na-delu-sr.mp4](video/sr/features/Neo-ideje-na-delu-sr.mp4) | [Neo-ideas-in-action-en.mp4](video/en/features/Neo-ideas-in-action-en.mp4) | koncept (mešano) |
| Od klika do čipa (2:45) | [Neo-od-klika-do-cipa-sr.mp4](video/sr/features/Neo-od-klika-do-cipa-sr.mp4) | [Neo-from-click-to-chip-en.mp4](video/en/features/Neo-from-click-to-chip-en.mp4) | koncept (mešano) |
| U svakodnevici (0:55) | [Neo-u-svakodnevici-sr.mp4](video/sr/features/Neo-u-svakodnevici-sr.mp4) | [Neo-everyday-life-en.mp4](video/en/features/Neo-everyday-life-en.mp4) | koncept |
| Identitet (0:50) | [Neo-identitet-sr.mp4](video/sr/features/Neo-identitet-sr.mp4) | [Neo-identity-en.mp4](video/en/features/Neo-identity-en.mp4) | koncept |

Sve u videu o mogućnostima što traži Neo hardver je konceptni hardver. Gde video pokazuje program ili mogućnost kojoj Neo hardver ne treba, ta mogućnost je deo sistema i navedena je u [FEATURES.sr.md](FEATURES.sr.md); u planu je, a još nije napravljena, osim ako je videi o sistemu iznad pokazuju kako radi.
