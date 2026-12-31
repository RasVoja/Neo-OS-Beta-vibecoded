# Quill and the tradition of word processors (proposal, steps 1660 to 1674)

*Serbian: [QUILL-TRADITION.sr.md](QUILL-TRADITION.sr.md). Status: **proposal, 31 December 2026**, waiting for the owner. Follows [QUILL-WORD.md](QUILL-WORD.md) (steps 1600 to 1613, "Quill as a small Word", 1600 to 1611 coded in round 100).*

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
