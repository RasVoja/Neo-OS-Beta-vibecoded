# Quill and the tradition of word processors (steps 1660 to 1674, proposal 1675 to 1691)

*Serbian: [QUILL-TRADITION.sr.md](QUILL-TRADITION.sr.md). Status: steps 1660 to 1674 **adopted on 31 December 2026 as a coding priority** (the owner: *"Ubaci kao prioritet u raspored za kodiranje"*), written into ROADMAP-1.0; sections 5 to 7 (steps 1675 to 1691) are a **proposal** waiting for the owner. Follows [QUILL-WORD.md](QUILL-WORD.md) (steps 1600 to 1613, "Quill as a small Word", 1600 to 1611 coded in round 100).*

The owner asked (31 December 2026): *"How can we improve Quill in the tradition of word processors, from QL Quill through WordPerfect, AmigaWriter and Wordworth to today's AbiWord and other modern FLOSS WYSIWYG editors?"*

Short answer: the "small Word" part (page, fonts, paragraphs, styles, tables, pictures, header and footer, print preview, templates) is already planned and mostly coded. What the old programs still have and Quill does not is **character**: WordPerfect's *Reveal Codes*, QL Quill's command line with prompts, Wordworth's phrase library and speech, AmigaWriter's filters, AbiWord's lightness and plugins. Those are the things that would make Quill *Neo's* word processor and not one more Word copy.

## 1. What each ancestor gave, and where Quill stands

| Program (platform, year) | What it was loved for | Quill today (main, 31 Dec 2026) | Gap |
| --- | --- | --- | --- |
| **Quill** (Psion, Sinclair QL, 1984) | control area with F1 help, F2 prompts on/off, F3 one-letter command menu; status lines with words, page and line; bold and underline on screen; *Import* from Abacus and Archive | F1 help, menus, button strip, status bar (1610), page view (1601) | no keyboard command menu with prompts; no live data from a table program |
| **WordPerfect 5.1** (DOS, 1989) | clean blue screen; **Reveal Codes** (Alt+F3) shows every hidden code and lets you delete it; macros; mail merge; F-key template; in Yugoslavia the office standard with YU fonts | extended Markdown underneath (`{.center}`, `[text]{size=16}`); F5 can show the raw marks inside the text, but not as WordPerfect-style codes beside a clean page; `MACRO RECORD` exists in Neo DOS, not in Quill's menu | Reveal Codes; macros from Quill; opening old .wpd files |
| **Wordworth** (Digita, Amiga, 1991 to 1998, v7) | AutoCorrect and Collins thesaurus; **Librarian** of stock phrases; statistics; sort paragraphs; speech that reads the text or speaks while you type; ARexx macros; style sheets; document passwords | spelling underline, `SPELL`, counting (1610), *Read aloud* through `SPEAK`, `VAULT` for folders | AutoCorrect with Serbian rules; thesaurus; phrase library; per-document password |
| **AmigaWriter** (Haage & Partner, Amiga, 1990s, v2.2) | modern boxes and rulers, help bubbles, character/paragraph/page/chapter styles exported and imported, TrueType with font substitution, automatic contents, **import filters**, OS datatypes | style gallery (1605), contents (760), fonts from FONTS: (1602), DOCX/ODT in `neo-office.library` | formats as add-on filters in LIBS:, font substitution report |
| **AbiWord** (FLOSS, 1998 to today, 3.0.8 in February 2026) | small and fast; plugin filters (WordPerfect, many formats); grammar with Link Grammar; collaboration over TCP/XMPP; normal, web and print views | fast native program, DOCX/ODT/MD/HTML; text held in a 64 KB buffer (`IN_MAX`, about 30 pages) | large documents; grammar; writing together |
| **LibreOffice Writer** (FLOSS, 2010, from StarWriter 1986) | Navigator, styles everywhere, word completion, Math formulas, Zotero citations, track changes | outline (Ctrl+O), footnotes; track changes is 1612 (1.1) | formulas; citations and bibliography |
| **FocusWriter** (FLOSS, 2008), **Ghostwriter** (FLOSS, 2014), **Zettlr** (FLOSS, 2017) | distraction-free full screen, typewriter scrolling, daily goals, typewriter sounds; Markdown with citations (Pandoc) | Quiet ladder Focus (1484), work clock (1583) | a writing mode inside Quill |
| **libwpd / libwps / libmwaw** (FLOSS, Document Liberation Project, 2002 to today) | open WordPerfect, MS Works and dozens of old Mac formats | CHARSETCONVERT for YUSCII and old code pages | old documents in their own formats |

Sources used for the facts: QL Quill manual (sinclairql.net), Wordworth 7 review (Aminet), AmigaWriter 2.2 review (IntuitionBase, 2012), AbiWord article (Wikipedia, release 3.0.8, 18 February 2026), LanguageTool language list (dev.languagetool.org: **no Serbian**).

## 2. Proposed steps

Every step has a menu item or window (GUI rule of 18 December 2026), the same function in Neo DOS and Neo BASIC, and goes into Quill's pull-down menu and *More options…*. No new program: everything grows inside Quill. New shortcuts avoid Z and Y (rule of 21 December 2026). Quill already uses F1, F3 to F8 and Shift+F10, so the new keys are Alt+F3, F9 and F11 (checked in `quillwin.rs` on 31 December 2026).

| Step | End user (on top) | Customisation (underneath) | DOS / BASIC | Inspired by (source, platform, year) | Version | Size |
| --- | --- | --- | --- | --- | --- | --- |
| 1660 | **Big documents, still fast**: a 300-page book or thesis opens in under a second and types without delay; today's limit of about 30 pages goes away | piece table (or rope) in `neo-page`; speed budget row in `scripts/speed-budget.txt` (919) | `QUILL OPEN file` same; `QUILL STATS` shows memory | QL Quill in 128 KB (1984); AbiWord's lightness (1998) | 1.0 | 2 pm |
| 1661 | **Show codes** (*Pokaži kodove*): View › *Show codes* (Alt+F3) opens a strip under the page, while the page itself stays clean (today's F5 *marks* view mixes them into the text) where every format is a small coloured tag `[Bold]`, `[Centre]`, `[Heading 1]`; delete the tag and the format is gone; click a tag to change it | tags are the extended Markdown, so a power user may edit it as text; colours follow the theme; `QUILL CODES ON` | `QUILL CODES ON\|OFF` / `QUILLCODES 1` | WordPerfect 5.1 Reveal Codes (DOS, 1989) | 1.0 | 1.5 pm |
| 1662 | **Command line and key sets**: F9 opens a one-letter command menu at the bottom (*S*ave, *P*rint, *F*ind…) with prompts that tell you what to type next (in the QL Quill set it is F3 and F2 turns the prompts off, as on the QL); first start asks which keys you know: **Neo**, **Word**, **WordPerfect** or **QL Quill** | key maps in `ENVARC:quill/keys/`, your own map from the window *Keys…*; the menu letters follow the language (SR and EN) | `QUILL KEYS WORD\|WP\|QL\|NEO` | Psion Quill F3 command menu (Sinclair QL, 1984); WordPerfect F-key template (DOS, 1986) | 1.0 | 1 pm |
| 1663 | **Quick correct** (*Brzi ispravljač*): while you type, "…" becomes Serbian „…" (or English "…"), `--` becomes a dash, `(c)` ©, a capital after a full stop, common slips (`nebi` → `ne bi`, `dali` → `da li` in a question); every fix is undone with one Win+U | the list in Tools › *Quick correct…* with on/off per rule, own pairs, ekavian/ijekavian from `SPELL`; shares *My words* (905) | `QUILL FIX LIST\|ADD a b\|OFF` | Wordworth AutoCorrect (Amiga, 1990s); WordPerfect QuickCorrect (Windows, 1996) | 1.0 | 1 pm |
| 1664 | **Phrases and synonyms**: *Phrases* (*Fraze*) keeps your stock text (address, *S poštovanjem*, bank account, signature) one click or `;;name` away; right click on a word › *Synonyms* | phrases in `ENVARC:quill/phrases/`, also from templates (1611); English thesaurus from the free MyThes/WordNet data; a Serbian thesaurus does not exist as free data, so Neo starts a small one (Latin and Cyrillic) and offers it upstream | `QUILL PHRASE ADD\|USE name`, `SYNONYM word` | Wordworth Librarian and Collins thesaurus (Amiga, 1990s); WordPerfect thesaurus (1989) | 1.0 (phrases, EN) + 1.1 (SR thesaurus) | 1 + 1.5 pm |
| 1665 | **Writing mode** (*Za pisaćom mašinom*): one key (F11 in Quill) gives a full screen page, the line you type stays in the middle, other paragraphs fade; an optional typewriter sound from the look's sound font; a quiet word goal for today (no streaks, rule 1593) | fade level, paper colour, sound on/off, goal; turns on Focus (1484) by itself | `QUILL WRITE MODE [SOUND]` | FocusWriter (FLOSS, 2008); Ghostwriter Hemingway mode (FLOSS, 2014); the typewriter | 1.0 | 1 pm |
| 1666 | **Macros in Quill**: Tools › *Record macro* keeps what you do (find, format, insert a phrase) and puts it on a button or a key; *Macros…* lists them | the macro is saved as a Neo BASIC program you can read and change; Quill gets an `ADDRESS quill` port for scripts | `QUILL MACRO RECORD\|STOP\|PLAY name` | WordPerfect macros (DOS, 1986); Wordworth ARexx (Amiga, 1991) | 1.0 | 1 pm |
| 1667 | **Formats as add-ons**: File › *Open* and *Save as* list every format the system knows; RTF arrives as the first add-on (the open piece of 766) | each format is a filter in `LIBS:filters/` on `neo-office.library`; a new format needs no new Quill; Settings › *Document formats* shows them with versions | `FILTERS` (LIBSTAT style) | AmigaWriter filters and Amiga datatypes (Amiga, 1992); AbiWord plugins (1998) | 1.0 | 1 pm |
| 1668 | **Old documents, ours**: double click opens a QL Quill `_doc`, WordStar, Amiga IFF FTXT text, ProWrite and Wordworth text, and old Yugoslav texts in YUSCII, with headings and bold where the file has them | own Rust readers as filters (1667); what cannot be read is listed, the original is kept | `QUILL OPEN old.doc` | the programs themselves; YUSCII (JUS I.B1.002, 1980s) | 1.0 | 1.5 pm |
| 1669 | **Old documents, theirs**: WordPerfect (.wpd), MS Works (.wps), MacWrite, ClarisWorks and other old office files open in Quill | libwpd, libwps and libmwaw (Document Liberation Project) in the Linux box through `neo-bridge.library` (1080), result as ODT | `CONVERT old.wpd TO ODT` | Document Liberation Project (FLOSS, 2002 to today) | 1.1 | 1.5 pm |
| 1670 | **Live table** (*Živa tabela*): Insert › *Table from Sheet* puts a Sheet (Abacus) range into the letter; *Refresh* updates it when the numbers change; a chart comes as a picture | link kept in ODT as a field; refresh on open on/off | `QUILL LINK table.csv A1:D9` | Psion Xchange (QL, 1984); OLE (Windows, 1990) | 1.1 | 1.5 pm |
| 1671 | **Grammar and style**: a second, blue underline for grammar and style (repeated words, too-long sentences, *da li* vs *dali*, comma before *a* and *ali*), in Serbian and English, offline | English through LanguageTool in the Linux box (optional pack); Serbian has no LanguageTool support, so Neo writes its own rule set in `neo-locale.library` and offers it upstream to LanguageTool | `GRAMMAR file [FIX]` | AbiWord Link Grammar (2000s); LanguageTool (FLOSS, 2003); Grammatik (DOS, 1981) | 1.1 | 3 pm |
| 1672 | **Formulas**: Insert › *Formula* with buttons for fractions, roots and powers; in the page it looks like a textbook; for school and university | typed as `$x^2$` (LaTeX), kept as MathML in ODT and OMML in DOCX | `QUILL FORMULA "x^2"` | WordPerfect Equation Editor (1989); LibreOffice Math (2000); LaTeX (1984) | 1.1 | 2.5 pm |
| 1673 | **Sources and bibliography**: Insert › *Source* keeps books and articles; the list at the end of a seminar paper is made by itself in the style the school asks | CSL styles, BibTeX/CSL JSON import, a Serbian style (SRPS ISO 690) | `QUILL CITE key`, `QUILL BIB STYLE name` | Zotero (FLOSS, 2006); Zettlr (FLOSS, 2017); Pandoc citeproc | 1.1 | 2 pm |
| 1674 | **Write together**: two Neo computers on one network edit the same document; each person has a colour; only with an explicit yes on both sides (owner rule of 10 December 2026) | over BBBS/Hive, LAN only by default | `QUILL SHARE ON` | AbiCollab (AbiWord, 2007); Gobby (FLOSS, 2005) | 1.2 | 3 pm |

**Serbian angle**: WordPerfect 5.1 was the office program of 1990s Yugoslavia, so 1661 and 1662 (WordPerfect keys and codes) speak to a whole generation; YUSCII texts (1668); Serbian quotation marks and typical slips (1663); a Serbian thesaurus and grammar rules as a gift upstream (1664, 1671); SRPS ISO 690 citations for Serbian schools (1673).

## 3. Sizes

| Version | Steps | Size |
| --- | --- | --- |
| 1.0 | 1660 to 1668 (1664 phrases and English part) | **11 pm** |
| 1.1 | 1664 Serbian thesaurus, 1669 to 1673 | **12 pm** |
| 1.2 | 1674 | **3 pm** |
| Together | 15 steps | **26 pm** |

Order proposed: 1660 first (big documents are a real limit today), then 1661 and 1662 (the character of Quill), 1663 and 1664, then the rest. They come after 1600 to 1611 are tested on the WRX80.

## 4. Questions for the owner

| Question | Proposal |
| --- | --- |
| Adopt all 15 steps? | Yes, as above |
| Default key set at first start | Neo, with the choice offered once |
| Show codes for every document or only formatted ones | every document; for a plain note it simply shows headings and lists |
| Typewriter sound in writing mode | off by default, one switch |

Numbers 1660 to 1674 were free on main and in the open pull requests on 31 December 2026 (1579 to 1629 are held by other threads, 1630 to 1646 by Arena 22); check again before writing them into the roadmap.

## 5. A modern look, like today's word processors (proposal, steps 1675 to 1682)

The owner (31 December 2026, 21:18): *"How do we make the look closer to modern word processors?"* Today Quill has a pull-down menu, a strip of buttons and, since round 100, a white page on a grey desk. What modern programs add is a calm, **task-shaped** surface: commands grouped by what you are doing, formatting at the side, help appearing next to the selection. The Amiga pull-down menu stays (owner rule of 3 December 2026); everything below is an extra way in, and every part follows the OS look, its colours and its icon set (rules of 26 December 2026).

| Step | End user (on top) | Customisation (underneath) | DOS / BASIC | Inspired by (source, platform, year) | Version | Size |
| --- | --- | --- | --- | --- | --- | --- |
| 1675 | **Tabs instead of one long strip**: one slim row of tabs (*Home*, *Insert*, *Page*, *Review*, *View*) with big, clear buttons for the commands of that job; one click folds it to a single line; *Simple* mode (1118) keeps today's strip | which tabs show, button size, text under icons on/off; the tabs come from Quill's LUX actions (`neo-lux.library`), so a macro (1666) can sit on a tab | `QUILL BAR TABS\|STRIP\|OFF` | Microsoft Office Fluent ribbon (2007) and simplified ribbon (2019); LibreOffice Notebookbar (FLOSS, 2016); ONLYOFFICE Docs (FLOSS, 2016) | 1.0 | 2 pm |
| 1676 | **Format panel at the side**: Format › *Panel* (or a button) opens a side panel with *Text*, *Paragraph*, *Page* and *Styles*; what you change shows at once on the page | panel left or right, width, pinned or sliding | `QUILL PANEL ON\|OFF LEFT\|RIGHT` | Apple Pages inspector (2005); LibreOffice Sidebar (FLOSS, 2013) | 1.0 | 1.5 pm |
| 1677 | **Small bar on the selection**: select words and a small, see-through bar appears above them with font, size, bold, italic, colour and link; it fades if you keep typing | on/off, which buttons | `QUILL MINIBAR ON\|OFF` | Word 2007 mini toolbar; Google Docs (2006) | 1.0 | 0.75 pm |
| 1678 | **A page that looks like paper**: soft shadow under the page, smooth zoom with a slider at the bottom right, smooth scrolling, pages side by side when the window is wide, dark desk with a white page or an all-dark page for the night | paper colour, desk colour, shadow on/off (follows the effects profile), *Night paper* | `QUILL ZOOM 120`, `QUILL PAPER NIGHT` | Word 2013 read and page modes; Pages (2005); LibreOffice book view (FLOSS) | 1.0 | 1 pm |
| 1679 | **Navigation at the side**: a left panel with *Headings* (drag one to move its whole chapter), *Pages* as small pictures and *Found* (every hit of a search in context) | which lists, width | `QUILL NAV HEADINGS\|PAGES\|FOUND` | Word 2010 navigation pane; LibreOffice Navigator (FLOSS); WordPerfect outline (1989) | 1.0 | 1 pm |
| 1680 | **Start screen**: Quill opens to *New* with large pictures of the templates (1611, 1591), *Recent* with a picture of each first page, and *Open*; one key to a blank page, and 1232 (write without saving) stays | show the start screen on/off; your own templates on top | `QUILL START ON\|OFF` | Word 2013 start screen; LibreOffice Start Center (FLOSS, 2011) | 1.0 | 1 pm |
| 1681 | **See before you choose**: hold the pointer over a style, font or colour and the selected text shows it at once, without being changed; *Copy format* brush paints a format onto other text | live preview on/off | `QUILL PREVIEW ON\|OFF`, `QUILL BRUSH` | Word 2007 live preview; format painter (Word 6.0, 1993) | 1.0 | 0.75 pm |
| 1682 | **Tell Quill what to do**: Alt+Q opens a field: type *margins*, *two columns* or *numbering*, Serbian or English, and the command opens; it also finds the setting in Settings | the words Quill knows come from its LUX actions and the plain-word synonyms (982) | `QUILL DO "<words>"` | Word 2016 *Tell me*; LibreOffice command popup (FLOSS, 2021); Neo's `DO` and Win+Space | 1.0 | 0.75 pm |

**End user**: fewer hidden commands, what you change is seen at once, the start is a picture of what you can make. **Customisation**: tabs, panel, bars and preview can each be turned off; the classic strip and the pull-down menu stay. **Serbian angle**: Alt+Q understands Serbian words in Latin and Cyrillic (*margine*, *маргине*); the templates on the start screen begin with *dopis*, *seminarski* and *faktura*.

## 6. Fonts: where we stand and what to improve (proposal, steps 1683 to 1688)

**Where we stand (main, 31 December 2026):**

| Place | Font today | Problem |
| --- | --- | --- |
| Desk, menus, window titles, requesters, notifications, icon labels | built-in bitmap fonts: the everyday 8x16 (from DejaVu Sans Mono) and Neo System 0.1 (1397, from DejaVu Sans Bold) | one size, no smoothing, fixed width, looks rough at 1920x1080 and with SCALE |
| Neo DOS | the 8x16 bitmap font | fine for a shell; good as it is |
| Quill's page, PDF and print (1602) | 14 free TrueType/OpenType fonts in `FONTS:` (Noto Sans and Serif, PT Sans and Serif, Open Sans, Roboto, IBM Plex Sans, Inter, Carlito, Caladea, Fira Code, JetBrains Mono, Sysfont, ChiKareGo2) read by `neo-font.library` | only the regular face of each: bold and italics are made from it; no kerning; no OpenType shaping, so Serbian Cyrillic italic forms (б, г, д, п, т, the `locl` feature) are not used |
| Fonts for DOCX layout | Carlito (for Calibri) and Caladea (for Cambria) ship | DejaVu and Liberation (631, metric twins of Arial, Times New Roman and Courier New) are not shipped yet, so a Word letter in Arial or Times can move its lines |
| Retro looks | Sysfont and ChiKareGo2 | Latin only; Serbian versions are step 1406 |

| Step | End user (on top) | Customisation (underneath) | DOS / BASIC | Inspired by (source, platform, year) | Version | Size |
| --- | --- | --- | --- | --- | --- | --- |
| 1683 | **Smooth letters everywhere**: menus, window titles, buttons, requesters, notifications, the Bar and icon labels are drawn with a smooth outline font (Noto Sans by default; PT Sans and Inter to choose), sharp at every SCALE size | glyph cache in `neo-ui.library` on `neo-font.library` (grey anti-aliasing, light hinting for 96 to 110 dpi, no colour fringes); a speed row in the budget (919); bitmap fonts stay for Neo DOS and the retro looks | `FONTS SYSTEM "Noto Sans" 10` | AmigaOS 3.5 TrueType through ttf.library (1999); MorphOS (2000s); FreeType (FLOSS, 1996) | 1.0 | 3 pm |
| 1684 | **Each look has its fonts**: Settings › *Fonts* with four rows: *System*, *Icon labels*, *Documents*, *Neo DOS*, each with a preview in Serbian and English; a look brings its own set (Classic Mac: Neo's Serbian ChiKareGo of 1406; Amiga looks: a Neo font in the spirit of the Amiga screen font, drawn by us; Windows-like looks: Noto Sans) | per-look font sets in the theme file; one slider *Text size* tied to SCALE and EASIER | `FONTS SET ICONS "PT Sans" 9`, `LOOK FONTS` | Amiga Font Preferences (1985); KDE Fonts settings (FLOSS) | 1.0 | 1 pm |
| 1685 | **Icon labels you can read on any wallpaper**: a soft dark or light halo behind the letters chosen from the wallpaper, two lines before the name is cut, the cut in the middle (`Seminarski…rad.odt`) so the end stays seen | halo strength, lines 1 to 3, a label background like classic Mac | `ICONS LABEL HALO\|BOX\|PLAIN` | Workbench 3.5 labels (1999); macOS Finder labels | 1.0 | 0.75 pm |
| 1686 | **Real bold and italics, and the Word fonts**: the bold, italic and bold italic faces of Noto Sans and Serif, PT Sans and Serif, and the Liberation and DejaVu families (finishes 631), so letters in Quill and PDFs are the real ones and a Word file in Arial or Times keeps its lines | fonts packed as `.z` on BOOT: like today; LICENCES.txt grows; `FONTS CHECK` lists missing faces | `FONTS LIST FAMILY` | Liberation (Red Hat, 2007); DejaVu (2004) | 1.0 | 1 pm |
| 1687 | **Good typesetting**: kerning pairs, ligatures where the font has them (off in code fonts), Serbian Cyrillic italic letters in the Serbian shape, and a fallback chain so a missing letter or emoji comes from the next font and never shows as a box | a small OpenType shaper in Rust (GSUB `locl`, `liga`, GPOS `kern`) without allocation, inside `neo-font.library`; language from the paragraph (sr-Cyrl, sr-Latn, en) | `FONTS SHAPE <file> "текст"` | HarfBuzz (FLOSS, 2006); rustybuzz (FLOSS) | 1.0 | 2.5 pm |
| 1688 | **Fonts in Quill, the friendly way**: the font list in groups (*Serif*, *Sans*, *Mono*, *Retro*, *Mine*), each name in its own face; File › *Fonts in this document* says which font was replaced by which (Calibri → Carlito, Arial → Liberation Sans) and why; drag a .ttf onto Quill or Cabinet to install it into DH0:Fonts/; PDFs carry only the letters used | groups and favourites editable; replacement table in `ENVARC:quill/fontmap` | `QUILL FONTS <file>` | Word font substitution (1990s); GNOME Font Viewer (FLOSS); AmigaWriter font substitution (1990s) | 1.0 | 1 pm |

**End user**: sharp, smooth letters in every window, readable icon names, a Word letter that looks like it did in Word. **Customisation**: four font rows, a font set per look, text size in one slider. **Serbian angle**: the Serbian Cyrillic italic shapes (б, г, д, п, т) right in every program, which few systems do by default; the preview text is a Serbian pangram in both scripts (*Gojazni đačić s biciklom drži hmelj i finu vatu u džepu nošnje*; *Фијуче ветар у шибљу, леди пасаже и куће иза њих и гунђа у оџацима*).

## 7. Business charts and simple slides (proposal, steps 1689 to 1691)

The owner asked whether Quill could gain quick business charts, such as pie charts (after QL Easel and newer programs), and simple slides like PowerPoint, and whether that makes sense.

**Yes, in a small form, and it fits the rule "grow a program before adding one".** Psion's four QL programs shared their data (Easel took its numbers from Abacus), and AbiWord already has a *Presentation* view. A full presentation program (Stage, over LibreOffice Impress, step 1026) stays in 1.1 for the hard cases; Quill gets what a letter, a school paper or a short talk needs.

| Step | End user (on top) | Customisation (underneath) | DOS / BASIC | Inspired by (source, platform, year) | Version | Size |
| --- | --- | --- | --- | --- | --- | --- |
| 1689 | **Quick chart**: Insert › *Chart*: choose pie, bar, column or line, type a few numbers in a small table (or take a range from Sheet, 1670), and the chart appears in the text in the colours of the look; a double click changes it | `neo-chart.library` shared by Quill, Sheet, DreamCatcher, Neo DOS and Neo BASIC; the data stays in the document (ODT table + picture; DOCX picture + data table), exported as SVG and PNG | `CHART data.csv PIE TO chart.svg` / `CHART PIE "Plata",60,"Kirija",25,"Ostalo",15` | Psion Easel (Sinclair QL, 1984); Harvard Graphics (DOS, 1986); LibreOffice Chart (FLOSS) | 1.0 | 2 pm |
| 1690 | **Slides from a Quill document**: View › *Presentation*: every Heading 1 becomes a slide, the text under it its points, a picture fills its slide; arrows go forward, Dijana is the pointer, notes for the speaker on a second screen; PDF of the slides for the teacher | slide look from the OS look (or *plain*), 16:9 or 4:3, transitions none or soft (effects profile), `---` for a slide break | `QUILL SHOW <file>` / `QUILLSHOW` | AbiWord Presentation view (FLOSS); Scala Multimedia (Amiga, 1988); Pandoc slides and Marp (FLOSS, 2018) | 1.0 | 1.5 pm |
| 1691 | **Save slides as PowerPoint or Impress**: the same slides saved as PPTX or ODP (titles, points, pictures, notes) to open on a school or office computer | in `neo-office.library` as filters (1667) | `QUILL SHOW <file> TO PPTX\|ODP` | Pandoc PPTX writer (FLOSS, 2018) | 1.1 | 1.5 pm |

**End user**: a pie chart for the house budget or an invoice report in a minute, a school talk from the paper you already wrote. **Customisation**: chart colours from the look or your own, slide sizes, transitions, notes. **Serbian angle**: dinars and the Serbian number format (1.234,56) in charts by default; a *Školska prezentacija* template.

## 8. Sizes of the proposal (steps 1675 to 1691)

| Part | Steps | 1.0 | 1.1 |
| --- | --- | --- | --- |
| Modern look | 1675 to 1682 | 8.75 pm | — |
| Fonts | 1683 to 1688 | 9.25 pm | — |
| Charts and slides | 1689 to 1691 | 3.5 pm | 1.5 pm |
| Together | 17 steps | **21.5 pm** | **1.5 pm** |

Proposed order, if adopted with the same priority: 1683 (smooth letters, the base for everything) and 1686, then 1675 to 1678, then 1687 and 1688, 1689 and 1690, then the rest.
