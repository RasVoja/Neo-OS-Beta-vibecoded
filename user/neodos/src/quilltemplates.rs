//! Quill's templates (step 1611): a letter, an official letter, a CV, a
//! school paper, an invoice, an invitation and a recipe, in Serbian and
//! English, ready to be written over.
//!
//! End user: *New from a template…* in the zoom and pages list, or the
//! sheet at the right end of the strip. Power user: `QUILL NEW TEMPLATE
//! dopis [file]`; any document in `WORK:Templates/` is a template too.
//!
//! Inspired by: Microsoft Works' TaskWizards (1991), Final Writer's
//! document templates (Amiga, 1993).

pub struct Template {
    pub sr: &'static str,
    pub en: &'static str,
    /// The words for Neo DOS, SR then EN.
    pub word: [&'static str; 2],
    text: [&'static str; 2],
}

pub const ALL: [Template; 7] = [
    Template {
        sr: "Pismo",
        en: "Letter",
        word: ["pismo", "letter"],
        text: [
            "---\npage: A4\nmargins: 2.5cm\n---\n{.right}\nIme i prezime  \nUlica i broj  \n11000 Beograd\n\n{.right after=18pt}\n[DATUM]\n\nDragi prijatelju,\n\nHvala ti na pismu. Ovde piši šta je novo.\n\nJavi se kad stigneš.\n\n{before=24pt}\nPuno pozdrava,\n\nIme\n",
            "---\npage: A4\nmargins: 2.5cm\n---\n{.right}\nYour name  \nStreet and number  \nTown and postcode\n\n{.right after=18pt}\n[DATUM]\n\nDear friend,\n\nThank you for your letter. Write what is new here.\n\nLet me know when you arrive.\n\n{before=24pt}\nYours,\n\nName\n",
        ],
    },
    Template {
        sr: "Zvaničan dopis",
        en: "Official letter",
        word: ["dopis", "official"],
        text: [
            "---\npage: A4\nmargins: 2.5cm 2cm\nfooter: | | {page}/{pages}\nfirst-page: clean\n---\n**Ime i prezime**  \nUlica i broj, 11000 Beograd  \nTelefon: ·  Mejl:\n\n{before=18pt after=18pt}\n**Primalac**  \nNaziv ustanove  \nUlica i broj, mesto\n\nU Beogradu, [DATUM]\n\n{.center before=12pt after=12pt}\n**PREDMET: Kratko, o čemu je reč**\n\nPoštovani,\n\n{.justify}\nPrvi pasus: ko ste i zašto pišete.\n\n{.justify}\nDrugi pasus: šta tražite ili javljate, sa brojevima i datumima.\n\n{.justify}\nTreći pasus: šta očekujete i do kada.\n\nS poštovanjem,\n\n{left=10cm before=30pt}\n……………………………………  \nIme i prezime\n\n{before=18pt}\nPrilozi:\n\n1. Kopija …\n",
            "---\npage: A4\nmargins: 2.5cm 2cm\nfooter: | | {page}/{pages}\nfirst-page: clean\n---\n**Your name**  \nStreet and number, town  \nPhone: ·  Email:\n\n{before=18pt after=18pt}\n**Recipient**  \nName of the office  \nStreet and number, town\n\n[DATUM]\n\n{.center before=12pt after=12pt}\n**SUBJECT: What it is about, in short**\n\nDear Sir or Madam,\n\n{.justify}\nFirst paragraph: who you are and why you write.\n\n{.justify}\nSecond paragraph: what you ask for or report, with numbers and dates.\n\n{.justify}\nThird paragraph: what you expect and by when.\n\nYours faithfully,\n\n{left=10cm before=30pt}\n……………………………………  \nYour name\n\n{before=18pt}\nEnclosed:\n\n1. A copy of …\n",
        ],
    },
    Template {
        sr: "Biografija (CV)",
        en: "CV",
        word: ["cv", "cv"],
        text: [
            "---\npage: A4\nmargins: 2cm\nfooter: {title} | | {page}/{pages}\nstyle.title: .left color=#1f4e8c\nstyle.h2: color=#1f4e8c\n---\n{.title}\nIme i prezime\n\nZanimanje · Grad · telefon · mejl\n\n## Ukratko\n\nDve ili tri rečenice: šta radite i šta tražite.\n\n## Radno iskustvo\n\n{.noborder cols=4cm,13cm}\n| 2020. do danas | **Radno mesto**, firma, grad |\n|---|---|\n| | Šta ste radili i šta je od toga ostalo. |\n| 2015. do 2020. | **Radno mesto**, firma, grad |\n\n## Obrazovanje\n\n{.noborder cols=4cm,13cm}\n| 2010. do 2015. | Fakultet, smer |\n|---|---|\n\n## Znanja\n\n- Jezici: srpski, engleski\n- Programi: …\n- Vozačka dozvola: B\n",
            "---\npage: A4\nmargins: 2cm\nfooter: {title} | | {page}/{pages}\nstyle.title: .left color=#1f4e8c\nstyle.h2: color=#1f4e8c\n---\n{.title}\nYour name\n\nProfession · town · phone · email\n\n## In short\n\nTwo or three sentences: what you do and what you look for.\n\n## Work\n\n{.noborder cols=4cm,13cm}\n| 2020 to now | **Post**, firm, town |\n|---|---|\n| | What you did and what came of it. |\n| 2015 to 2020 | **Post**, firm, town |\n\n## Education\n\n{.noborder cols=4cm,13cm}\n| 2010 to 2015 | University, course |\n|---|---|\n\n## Skills\n\n- Languages: English, Serbian\n- Programs: …\n- Driving licence: B\n",
        ],
    },
    Template {
        sr: "Seminarski rad",
        en: "School paper",
        word: ["seminarski", "paper"],
        text: [
            "---\npage: A4\nmargins: 2.5cm 2cm 2.5cm 3cm\nheader: | | {title}\nfooter: | {page} |\nfirst-page: clean\nstyle.normal: line=1.5 .justify\n---\n{.center}\n[UNIVERZITET U BEOGRADU]{size=14}  \n[Naziv fakulteta]{size=14}\n\n{.title before=180pt}\nNaslov rada\n\n{.center after=200pt}\nSeminarski rad iz predmeta …\n\n{.left tabs=11cm}\nMentor:\tStudent:  \nprof. dr Ime Prezime\tIme Prezime, br. indeksa\n\n{.center before=60pt}\nBeograd, [GODINA]\n\n{.newpage}\n# Uvod\n\nO čemu je rad, zašto je tema važna i kojim redom ide.\n\n# Glavni deo\n\n## Prvo poglavlje\n\nTekst sa izvorom.[^1]\n\n# Zaključak\n\nŠta je pokazano.\n\n# Literatura\n\n1. Prezime, I. (2020). *Naslov knjige*. Beograd: Izdavač.\n\n[^1]: Prezime, 2020, str. 15.\n",
            "---\npage: A4\nmargins: 2.5cm 2cm 2.5cm 3cm\nheader: | | {title}\nfooter: | {page} |\nfirst-page: clean\nstyle.normal: line=1.5 .justify\n---\n{.center}\n[NAME OF THE UNIVERSITY]{size=14}  \n[Department]{size=14}\n\n{.title before=180pt}\nTitle of the paper\n\n{.center after=200pt}\nPaper for the course …\n\n{.left tabs=11cm}\nTeacher:\tStudent:  \nName and surname\tName and surname\n\n{.center before=60pt}\n[GODINA]\n\n{.newpage}\n# Introduction\n\nWhat the paper is about, why it matters and in what order it goes.\n\n# Main part\n\n## First chapter\n\nText with a source.[^1]\n\n# Conclusion\n\nWhat has been shown.\n\n# Sources\n\n1. Surname, N. (2020). *Title of the book*. London: Publisher.\n\n[^1]: Surname, 2020, p. 15.\n",
        ],
    },
    Template {
        sr: "Račun",
        en: "Invoice",
        word: ["racun", "invoice"],
        text: [
            "---\npage: A4\nmargins: 2cm\n---\n**Naziv firme**  \nUlica i broj, mesto  \nPIB: ·  MB: ·  Račun:\n\n{.title}\nRačun br. 1/[GODINA]\n\n{tabs=9cm}\nKupac: …\tDatum: [DATUM]  \nAdresa: …\tRok plaćanja: 15 dana\n\n{cols=1cm,7cm,2cm,3.5cm,3.5cm}\n| Br. | Opis | Kol. | Cena | Iznos |\n|:-:|---|:-:|--:|--:|\n| 1 | Usluga ili roba | 1 | 10.000,00 | 10.000,00 |\n| 2 | | | | |\n| | | | **Ukupno (RSD)** | **10.000,00** |\n\nNapomena o PDV-u: …\n\n{left=10cm before=40pt}\n……………………………………  \npotpis\n",
            "---\npage: A4\nmargins: 2cm\n---\n**Name of the firm**  \nStreet and number, town  \nTax number: ·  Account:\n\n{.title}\nInvoice no. 1/[GODINA]\n\n{tabs=9cm}\nCustomer: …\tDate: [DATUM]  \nAddress: …\tTo be paid in: 15 days\n\n{cols=1cm,7cm,2cm,3.5cm,3.5cm}\n| No. | What | Qty | Price | Amount |\n|:-:|---|:-:|--:|--:|\n| 1 | Work or goods | 1 | 100.00 | 100.00 |\n| 2 | | | | |\n| | | | **Total** | **100.00** |\n\nAbout VAT: …\n\n{left=10cm before=40pt}\n……………………………………  \nsignature\n",
        ],
    },
    Template {
        sr: "Pozivnica",
        en: "Invitation",
        word: ["pozivnica", "invitation"],
        text: [
            "---\npage: A5 landscape\nmargins: 1.5cm\nstyle.normal: .center size=14\nstyle.title: size=36 color=#a3182a\n---\n{.title before=30pt}\nPozivamo vas na slavlje!\n\nPovodom rođendana, slave ili otvaranja\n\n[subota, 1. jun u 19 časova]{size=18 .b}\n\nMesto, ulica i broj\n\n{before=24pt}\n*Molimo vas da javite dolazak do …*\n",
            "---\npage: A5 landscape\nmargins: 1.5cm\nstyle.normal: .center size=14\nstyle.title: size=36 color=#a3182a\n---\n{.title before=30pt}\nYou are invited!\n\nTo a birthday, a feast or an opening\n\n[Saturday, 1 June at 7 in the evening]{size=18 .b}\n\nPlace, street and number\n\n{before=24pt}\n*Please tell us you are coming by …*\n",
        ],
    },
    Template {
        sr: "Recept",
        en: "Recipe",
        word: ["recept", "recipe"],
        text: [
            "---\npage: A5\nmargins: 1.5cm\n---\n{.title}\nBakina gibanica\n\n{.note}\nZa 6 osoba · priprema 20 minuta · pečenje 45 minuta na 200 °C\n\n## Sastojci\n\n- [ ] 500 g kora za gibanicu\n- [ ] 500 g sira\n- [ ] 4 jaja\n- [ ] 2 dl mleka, 1 dl ulja\n- [ ] prašak za pecivo, so\n\n## Priprema\n\n1. Umuti jaja, dodaj sir, mleko, ulje, so i prašak za pecivo.\n2. Podmaži pleh i poređaj dve kore.\n3. Ostale kore gužvaj u fil i slaži jednu do druge.\n4. Prekrij korom, premaži uljem i peci dok ne porumeni.\n",
            "---\npage: A5\nmargins: 1.5cm\n---\n{.title}\nGranny's cheese pie\n\n{.note}\nServes 6 · 20 minutes to make · 45 minutes to bake at 200 °C\n\n## What you need\n\n- [ ] 500 g filo pastry\n- [ ] 500 g white cheese\n- [ ] 4 eggs\n- [ ] 2 dl milk, 1 dl oil\n- [ ] baking powder, salt\n\n## How to make it\n\n1. Beat the eggs, add cheese, milk, oil, salt and baking powder.\n2. Oil a tin and lay two sheets in it.\n3. Crumple the other sheets into the mix and set them side by side.\n4. Cover with a sheet, brush with oil and bake until golden.\n",
        ],
    },
];

/// The template by its word, SR or EN.
pub fn named(word: &str) -> Option<usize> {
    ALL.iter().position(|t| t.word.iter().any(|w| w.eq_ignore_ascii_case(word)))
}

/// Its text into `out`, with today's date; how long it is.
pub fn write(k: usize, out: &mut [u8]) -> usize {
    let sr = crate::dos_lang() >= 2;
    fill(ALL[k].text[!sr as usize], out)
}

/// `t` into `out`, with today's date for `[DATUM]` or `[DATE]` and the year
/// for `[GODINA]` or `[YEAR]`; how long it is.
pub fn fill(t: &str, out: &mut [u8]) -> usize {
    let sr = crate::dos_lang() >= 2;
    let (y, m, d, _, _, _) = crate::from_unix(neo_rt::clock());
    let mut date = crate::Txt::new();
    let mut year = crate::Txt::new();
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    use core::fmt::Write;
    let _ = if sr {
        write!(date, "{}. {}. {}.", d, m, y)
    } else {
        write!(date, "{} {} {}", d, MONTHS[(m as usize).clamp(1, 12) - 1], y)
    };
    let _ = write!(year, "{}", y);
    let mut n = 0;
    let mut put = |s: &str| {
        let k = s.len().min(out.len() - n);
        out[n..n + k].copy_from_slice(&s.as_bytes()[..k]);
        n += k;
    };
    let mut rest = t;
    while let Some(a) = rest.find('[') {
        put(&rest[..a]);
        rest = &rest[a..];
        if let Some(r) = rest.strip_prefix("[DATUM]").or_else(|| rest.strip_prefix("[DATE]")) {
            put(date.as_str());
            rest = r;
        } else if let Some(r) = rest.strip_prefix("[GODINA]").or_else(|| rest.strip_prefix("[YEAR]")) {
            put(year.as_str());
            rest = r;
        } else {
            put("[");
            rest = &rest[1..];
        }
    }
    put(rest);
    n
}
