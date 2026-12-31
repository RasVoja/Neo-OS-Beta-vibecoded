# Import from other platforms: Neo Suitcase (adopted 31 December 2026)

**Status: adopted** (the owner, 31 December 2026: *"Upiši sve, kako je predloženo"*, write all as proposed), the first parts of 1560, 1563 and 1578 are coded (round 104, 31 December 2026). Steps 1560 to 1578 are in [ROADMAP-1.0.md](ROADMAP-1.0.md). Srpski: [SUITCASE.sr.md](SUITCASE.sr.md).

The owner's question: how to semi-automate importing data and settings from Windows, Linux, macOS, Android and iOS, so that people carry on working the way they learned, and how Neo can be a good neighbour to their existing setup and make exchange easy.

## The idea in three lines

1. **Pack the suitcase** on the old system: a small script from a USB stick (or from the network) collects what the old system is allowed to export into a `NEO-SUITCASE` folder with a `suitcase.json` list. It deletes nothing and changes nothing on the old system.
2. **Unpack the suitcase** on Neo: Neo Guide (852) reads the suitcase (or the Windows partition, 344, or a Takeout zip, or a phone backup), shows the plan in sentences, the person ticks boxes, `PRETEND` for a dry run, one report at the end.
3. **Live with both worlds**: after the move Neo shares files, contacts, calendars and passwords with the old computer and the phone through open formats and protocols, and the *Exit package* (823) makes leaving just as easy.

Serbian angle: *"Spakuj kofer"* ("pack your suitcase"), the way people here say it when moving or going abroad and coming back; every name, contact and old file stays correct in Latin and Cyrillic (YUSCII, CP852, Windows-1250 and 1251 to UTF-8), and +381 numbers are tidied up automatically.

## What already exists (not counted again)

| Step | What it covers | Version |
|---|---|---|
| 1114, 1115 | Bookmarks (Netscape HTML), history, CSV passwords into Keyring; Firefox and the Chromium family, also from the Windows partition | 1.0, first part coded |
| 1116, 1117 | Safari; IBrowse, AWeb, Wayfarer, Odyssey, OWB | 1.1 |
| 1353, 1354 | Coming over from Windows: Documents, Pictures, Music, Video, Desktop, bookmarks, keyboard, Windows-1250/1251 | 1.0, first part coded |
| 1357, 1358 | Windows layout and the Bright Pane look | 1.0 |
| 1195 | *Instead of this Windows program* in Treasury | 1.0, first part coded |
| 1200 | First start in 2 minutes (optional *I'm coming from…* page) | 1.0, first part coded |
| 344 | NTFS read and write (Windows partition) | 1.0 |
| 729, 730 | Phone by cable (MTP/PTP) and Bluetooth; KDE Connect | 1.0 / 1.1 |
| 823, 824 | CalDAV/CardDAV (Radicale), Syncthing, Exit package; Phone move | 1.1 |
| 1306, 1234 | One *Sync* button; one *Send…* (LocalSend) | 1.0 / 1.1 |
| 718 | Contacts and SMS from an old SIM card | 1.2 |
| 766, 767 | Quill DOCX/ODT/RTF (1.0); CardDAV and CalDAV in Contacts and Calendar | 1.0 / 1.1 |
| 896 | Brain export and import | 1.1 |
| 907 | Family calendar with slava | 1.1 |
| 366 to 369 | Help *If you are coming from…* (COMING-FROM) | 1.0 |
| sound thread, 1530 to 1559 | Streaming playlists (Spotify, Apple Music, YouTube Music to M3U/XSPF via CSV), Last.fm and ListenBrainz history | proposed |

## Steps 1560 to 1578

Each step gets a window (an entry in the Neo menu *I'm coming from…* and *File › Import…* in the program), a Neo DOS command and a Neo BASIC call, following the "easy on top, power underneath" rule.

| Step | What is imported | From | Format / route | Benefit for the person | Where in Neo / command | Inspired by | Version | person-months |
|---|---|---|---|---|---|---|---|---|
| **1560** | **Suitcase for Windows**: program list (`winget export`), Wi-Fi networks with passwords (`netsh wlan export … key=clear`, only with consent), wallpaper, accent colour, keyboard layouts, mouse and double-click speed, wheel direction, region and date format, user fonts (not system fonts), where the Outlook PST and Thunderbird profile are, opens the export page in each browser | Windows 10 and 11 | signed, read-only PowerShell script on the stick; `NEO-SUITCASE` folder + `suitcase.json` | One double-click on the old PC, and everything Windows is allowed to give is on the stick | `NEO-SUITCASE\Pack.cmd`; on Neo `SUITCASE UNPACK` (SR `KOFER RASPAKUJ`) | Windows Easy Transfer (Microsoft, Windows Vista, 2007); User State Migration Tool (Microsoft, Windows, 2000s) | 1.0 | 1.5 |
| **1561** | **Suitcase for Mac**: settings (natural scrolling, key repeat, trackpad, Dock side), contacts as VCF and calendars as ICS through AppleScript, Mail as mbox, Music `Library.xml`, program list (`/Applications`, `brew bundle dump`), reminder for the CSV from the Passwords app, Safari profile (1116) | macOS 12 and later | read-only zsh script on the stick; same `suitcase.json` | A Mac person gets their scroll direction, shortcuts and data without hunting through menus | `NEO-SUITCASE/Pack.command`; `SUITCASE UNPACK` | Migration Assistant (Apple, Mac OS X 10.3, 2003) | 1.1 | 1.5 |
| **1562** | **Suitcase for Linux**: GNOME `dconf dump`, KDE `*rc` files, user fonts, Flatpak and package lists, Thunderbird and Evolution profiles, NetworkManager networks (with `sudo`, with consent) | Ubuntu, Fedora, Mint, Debian, Arch | sh script; `suitcase.json` | A Linux person keeps shortcuts, fonts and programs (same Flatpak in the Linux box) | `Pack.sh`; `SUITCASE UNPACK` | Mackup (Laurent Raufaste, 2013); chezmoi (Tom Payne, 2018) | 1.1 | 1 |
| **1563** | **Unpack the suitcase: translating habits**: reads the suitcase, the Windows partition (344), a Takeout zip or a phone backup; a *how it was → how it is in Neo* table: wheel direction, double-click, key repeat, 24 or 12 hours, date format, wallpaper onto the desk, accent colour → nearest look colour, pinned programs → start menu, default browser and mail → Voyager and Letter; extends 1353 to every source | all | `suitcase.json`, Takeout, partition | Day one on Neo looks and behaves "like home", and the person sees every change before *Start* | Neo menu › *I'm coming from…* (Windows, Mac, Linux, Android, iPhone); `SUITCASE UNPACK PRETEND`; Neo BASIC `SUITCASE UNPACK` | Windows Easy Transfer (Microsoft, 2007); Data Transfer Project (Google, Microsoft, Facebook, Twitter, 2018) | 1.0 | 2 |
| **1564** | **Shortcuts like on the old platform**: shortcut profiles for Windows, Mac, Linux (GNOME/KDE) and Amiga; the Mac profile puts Cmd habits on the Win key; works with the layouts from 1357 | Windows, macOS, Linux | profile in `ENVARC:keys/` | Fingers work the same as yesterday, no learning from zero | Settings › Keyboard › *Shortcuts like on…*; `KEYS PROFILE MAC` | KDE Plasma shortcut schemes (KDE, 2000s); Kinto.sh (Ben Reaves, Linux, 2019) | 1.0 | 1 |
| **1565** | **Programs and their settings**: the program list from the suitcase → *Instead* (1195) and one click in Treasury; settings of open programs that carry over 1:1 (VLC, LibreOffice, GIMP, Inkscape, OBS, Thunderbird, Firefox) into the Linux box | Windows, macOS, Linux | `winget` JSON, `brew` list, Flatpak list, settings folders | The same programs or the nearest replacements, with the same settings, without searching by hand | Treasury › *From my old computer*; `SUITCASE PROGRAMS` | winget import (Microsoft, Windows, 2020); Ninite (Secure By Design, Windows, 2008) | 1.0 | 1.5 |
| **1566** | **Contacts**: vCard 2.1, 3.0 and 4.0, CSV from Outlook and Gmail (column mapping), duplicate merge, +381 numbers, name in Latin and Cyrillic | Windows (Outlook, People), macOS Contacts, Android (VCF export), iPhone (vCard export at iCloud.com), Google Takeout | VCF, CSV, stick or network | Phone book and addresses in one place at once, also in Letter and Chat | Contacts › File › *Import…*; `CONTACTS IMPORT <file>` (SR `KONTAKTI UVEZI`) | vCard (Versit Consortium, 1995) | 1.0 | 1.5 |
| **1567** | **Calendar**: ICS with recurrences and time zones, subscription to an ICS address (holidays, school), recognising slava and birthdays for 907 | Outlook, Google Calendar (Takeout or secret ICS address), iCloud, Thunderbird | ICS, webcal | No meeting or birthday is lost in the move | Calendar › *Import…*; `CALENDAR IMPORT` | iCalendar (IETF RFC 2445, 1998) | 1.0 | 1 |
| **1568** | **Mail, the basics**: account over IMAP (Gmail and Outlook.com OAuth2 or app password, iCloud app password, local providers), import of local mbox, EML and EMLX, Thunderbird profile; addresses go into Contacts | all | IMAP, mbox, EML | All old mail and folders in Letter, still on the server | Letter › *Add account* / *Import…*; `LETTER IMPORT` | Thunderbird Import (Mozilla, 2004); YAM import (Amiga, 1995) | 1.0 | 1.5 |
| **1569** | **Outlook PST and OST**: local archives without Outlook, through libpff | Windows (Outlook 2003 and later) | PST, OST (from the Windows partition or the suitcase) | Years of archived mail are not locked inside Outlook | Letter › *Import…* › Outlook archive; `LETTER IMPORT PST` | libpff (Joachim Metz, 2008); readpst (libpst, 2000s) | 1.1 | 1 |
| **1570** | **Passwords and two-step sign-in in Keyring**: CSV from Chrome, Edge, Firefox, Apple Passwords, Bitwarden, LastPass, 1Password (1PUX); KeePass KDBX read and write as a shared format with the phone (KeePassDX, Strongbox); TOTP from Aegis and 2FAS exports and from the Google Authenticator transfer QR code (camera, 738); Wi-Fi from the phone by scanning its QR code | all + Android, iPhone | CSV (deleted after import), KDBX, JSON, QR | Sign-ins work from day one; one password database on Neo and on the phone | Keyring › *Import…*; `KEYRING IMPORT <file>`, `KEYRING OPEN <kdbx>` | KeePass (Dominik Reichl, Windows, 2003); Aegis Authenticator (Beem Development, Android, 2019) | 1.0 | 1.5 |
| **1571** | **Photos and video**: Pictures and the Apple Photos library (originals from `.photoslibrary`, Live Photo pairs), Google Takeout Photos with JSON sidecars (date and place back into EXIF), iCloud Photos through the copy from privacy.apple.com or iCloud for Windows, albums from metadata, duplicates; HEIC through an optional codec pack | Windows, macOS, Android, iPhone, Google, iCloud | files + JSON, MTP/PTP (729) | The whole family archive with the right dates and albums in Album | Album › *Import…* › Google / Apple / phone; `ALBUM IMPORT` | Google Takeout (Google, 2011); digiKam import (KDE, 2001) | 1.0 | 2 |
| **1572** | **Music from disk**: files + iTunes/Music `Library.xml`, Windows Media Player `.wpl`, `.m3u`/`.pls`, foobar2000, Rhythmbox, Strawberry; ratings and play counts; iTunes Store purchases after 2009 (DRM-free) | Windows, macOS, Linux | files, XML, M3U | The library in Gramophone with the same playlists and ratings. Streaming playlists: the Gramophone step in block 1530 to 1559 | Gramophone › *Import library…*; `GRAMOPHONE IMPORT` | iTunes library import (Apple, 2001) | 1.0 | 1 |
| **1573** | **Notes**: Google Keep (Takeout JSON/HTML), Evernote ENEX, Apple Notes (AppleScript to HTML from suitcase 1561), OneNote (only through page export to DOCX/PDF), Obsidian, Joplin and Simplenote Markdown | all | ENEX, JSON, HTML, Markdown | Notes with pictures and tags in Notes (821) | Notes › *Import…*; `NOTES IMPORT` | Joplin ENEX import (Laurent Cozic, 2017) | 1.1 | 1.5 |
| **1574** | **Phone history**: Android: SMS and calls through KDE Connect or the XML from *SMS Backup & Restore*; WhatsApp per-chat export (TXT + media) and Telegram Desktop JSON as a read-only archive; iPhone: local iTunes or Finder backup (unencrypted, or with the person's own backup password) through libimobiledevice: contacts, SMS and iMessage, notes, calls, photos; Health `export.xml` optional. Extends Phone move 824 | Android, iPhone | XML, ZIP, backup | Messages and calls are not lost when the phone goes or is replaced | Settings › Phone › *Import history*; `PHONE IMPORT` | libimobiledevice (Martin Szulecki and others, Linux, 2007); SMS Backup & Restore (SyncTech, Android, 2010) | 1.1 | 2.5 |
| **1575** | **Cloud accounts, only on request**: contacts and calendars from iCloud (CardDAV/CalDAV + app password) and Google (OAuth2), Nextcloud; Google Data Portability API for EU users (Google requires a verified app); OneDrive, Google Drive and Dropbox as a disk in the Cabinet through rclone | iCloud, Google, Microsoft, Nextcloud | CardDAV, CalDAV, OAuth2, rclone | People who don't want to move in one day can go step by step, and the old account stays alive | Settings › Accounts; `ACCOUNT ADD ICLOUD`, `MOUNT GDRIVE:` | rclone (Nick Craig-Wood, 2012); DAVx5 (bitfire, Android, 2014) | 1.1 | 2 |
| **1576** | **Games and saves**: Steam library on the Windows partition recognised for Steam in the Linux box (1.2), GOG installs, saves of known games through the Ludusavi manifest, own emulator saves (RetroArch) | Windows, Linux | files, Ludusavi manifest | The player carries on from the same level | Arcade › *Import saved games*; `GAMES IMPORT SAVES` | Ludusavi (Matthew Kennerly, 2020); GameSave Manager (InsaneMatt, Windows, 2010s) | 1.1 | 1 |
| **1577** | **A good neighbour after the move**: wizard for a shared folder with Windows and Mac (Samba), pairing by QR code with the phone and the old PC (Syncthing, LocalSend, KDE Connect), sticks in exFAT by default, *Open in Windows* through dual boot (673), the same open formats (ODF, DOCX, PDF, VCF, ICS, KDBX, Markdown), and the *Exit package* (823) so leaving is equally easy | Windows, macOS, Linux, Android, iPhone | SMB, Syncthing, LocalSend, KDE Connect | Neo doesn't ask you to throw the old away; every device at home understands each other | Cabinet › *Share with…*; Neo menu › *My other devices*; `SHARE FOLDER`, `PAIR` | Samba (Andrew Tridgell, 1992); AirDrop (Apple, Mac OS X 10.7, 2011); LocalSend (Tien Do Nam, 2022) | 1.0 | 1.5 |
| **1578** | **Old Serbian files and scripts in every import**: detection of YUSCII (7-bit ČĆŽŠĐ), CP852 and CP855 (DOS), Windows-1250 and 1251, Mac CE and MacCyrillic, and file names from old ZIPs; old `.doc` with YU fonts into Unicode; contacts and albums show the name in the other script too; the *If you are coming from…* pages (366 to 369) are refreshed for each platform | all | uchardet + own tables | Nothing comes out as "è¹æ" or as boxes | runs inside every import; `CHARSET GUESS <file>`, `CHARSET FIX` | YUSCII (JUS I.B1.002, Yugoslavia, 1980s); uchardet (freedesktop.org, 2015) | 1.0 | 1 |

**Totals:** 1.0 = 1560, 1563 to 1568, 1570 to 1572, 1577, 1578 → **17 person-months**; 1.1 = 1561, 1562, 1569, 1573 to 1576 → **10.5 person-months**; total **27.5 person-months**.

## What is impossible or not allowed, and what is allowed

| Area | Cannot / must not | Why | What Neo does instead (allowed) |
|---|---|---|---|
| Music, films and books with DRM | Apple Music, Spotify and Tidal downloads, old iTunes `.m4p`, Kindle, Audible AAX, Netflix | Circumventing technical protection measures is prohibited (DMCA §1201, USA; Directive 2001/29/EC art. 6, EU; Serbian Law on Copyright and Related Rights, technical measures) | Import of playlists and metadata; DRM-free files (iTunes Plus after 2009, Bandcamp, GOG, Qobuz) import normally |
| Chromium-family passwords on Windows | Decrypting from disk (DPAPI, and since Chrome 127, 2024, App-Bound Encryption) | That would be breaking a security protection, and it must not exist in an OS | CSV export from the browser (1114) and Keyring (1570) |
| iCloud Keychain | No open API | Apple gives no access | CSV export from the Passwords app (macOS 15 and iOS 18, 2024) |
| iMessage, FaceTime | No protocol for third parties | closed service | Reading the person's own local iPhone backup (1574), archive only |
| WhatsApp, Viber, Signal | Encrypted backups on Google Drive and iCloud; no history API | closed services, encryption | WhatsApp per-chat export, Telegram Desktop export (1574); Signal and Viber: nothing |
| Microsoft Authenticator | No export | closed | Re-enrolling two-step sign-in per site, with a checklist |
| Android app data without root | `adb backup` abandoned (Android 12, 2021) | the system and apps don't allow it | Takeout, KDE Connect, export from each app |
| Google and iCloud "copy everything" | No single open API for everything | Takeout and privacy.apple.com are manual; the Google Data Portability API is EU/EEA only and needs a verified app | Takeout zip and the privacy.apple.com copy go through 1563; CalDAV and CardDAV (1575) are open |
| Windows and Office licences | Not transferable | licence tied to Microsoft | *Instead* (1195), and Windows stays on its partition |
| Microsoft fonts (Calibri, Segoe, Cambria) | Not copied to another OS | font licence | Metric-compatible fonts: Carlito for Calibri, Caladea for Cambria, Liberation (631); fonts the person bought are offered with a licence question |
| Wi-Fi passwords from a powered-off Windows partition | Decrypting SYSTEM DPAPI keys | breaking a protection | `netsh … key=clear` in Suitcase 1560, with consent; QR code from the phone |
| BitLocker partition | Reading without the key | encryption | Reading with the recovery key the person types (dislocker); reminder to write it down |
| HEIC (HEVC) | Shipping the decoder in the base ISO | HEVC patents | Optional codec pack the person turns on; JPEG copies from the iPhone (*Automatic* on transfer) |
| Console saves | PlayStation, Xbox, Switch | locked formats | nothing; only PC games and emulators with own saves |
| Reading the registry and files of one's own Windows, Mac or Linux | **allowed** | it is the person's own data (hivex, plist, dconf) | 1560 to 1563 |
| Local backup of one's own iPhone | **allowed** with the backup password the person knows | own data, open tools | 1574 |

## Decisions (adopted as proposed)

| Question | Proposal |
|---|---|
| D1. Do you adopt all steps 1560 to 1578? | Yes, as in the table |
| D2. Name: *Neo Suitcase* (SR *Neo Kofer*), commands `SUITCASE PACK` / `SUITCASE UNPACK`? | Yes |
| D3. Script for Windows and Mac as the only "program" on the old system, signed, read-only? | Yes, no install |
| D4. Cloud accounts (1575) in 1.1, off until the person turns them on? | Yes |

Rules that apply: every feature gets an entry in the Neo menu and a pull-down menu; docs in SR and EN; a ROADMAP step, the size table and the planned updates list; demo HTML and video at a milestone; features go into existing programs (Guide, Contacts, Calendar, Letter, Keyring, Album, Gramophone, Notes, Arcade, Cabinet), not new apps.
