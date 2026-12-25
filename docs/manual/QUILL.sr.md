# Pero: priručnik

[English](QUILL.md)

Pero je program za pisanje: običan tekst (`.txt`), Markdown (`.md`) i HTML (`.html`). Režim dolazi od imena fajla. Lako na vrhu: prozor za pisanje. Snaga ispod: isti fajl iz Neo DOS-a, njegov režim i izvozi.

U Neo DOS-u isto poglavlje daje `PRIRUCNIK PERO`; lekcija je `UCI PERO`; kratka pomoć je F1 u prozoru ili `HELP PERO`.

## Vodič za korisnika

| Zadatak | Kako |
| --- | --- |
| Nov dokument | `PERO OTVORI DH0:Documents/pismo.md`; fajl koji ne postoji nastaje pri čuvanju |
| Pisanje | Kucaj; Enter je nov red, Tab četiri razmaka. Srpska slova rade sa srpskim rasporedom tastature |
| Kretanje | Strelice, Home, End; točkić miša pomera tekst |
| Markdown bez oznaka | U svakom redu osim onog sa kursorom oznake se ne vide: naslovi u boji i podvučeni, stavke sa tačkom, citati sa crtom, **jako** i linkovi u boji isticanja |
| Čuvanje | Ctrl+S, ili Esc, koji čuva izmene i zatvara prozor |
| PDF, e-knjiga ili veb strana | `PERO IZVEZI pismo.md PDF` (ili `EPUB`, `HTML`); PDF je A4, spreman za štampu |
| Brzo pisanje bez imena | `PERO PIŠI <tekst>`: čuva se u `DH0:Documents/`, ime iz prvog reda |
| Službeni dopis, pošta, link za mapu | `PERO DOPIS`, `PERO MAIL … TO …`, `PERO MAP <fajl> "<mesto>"` |

## Referenca

| Naredba ili taster | Šta radi |
| --- | --- |
| `PERO OTVORI <fajl>` (EN `QUILL OPEN`) | prozor za pisanje |
| `PERO NEW <fajl>` | nov prazan dokument |
| `PERO VIEW <fajl>` | Markdown prikazan u Neo DOS-u |
| `PERO MODE <fajl> TEXT\|MARKDOWN\|HTML` | dokument u drugom režimu (nov fajl pored) |
| `PERO IZVEZI <fajl> HTML\|EPUB\|PDF [TO <izlaz>]` | tri izvoza |
| `PERO DOPIS`, `MAIL`, `MAP`, `PIŠI` | dopis, `.eml`, link za mapu, brzo pisanje |
| Strelice, Home, End | kursor |
| Backspace | briše slovo pre kursora |
| Ctrl+S / Esc | čuva / čuva i zatvara |
| F1 | tasteri, u okviru u prozoru; bilo koji taster ga zatvara |
| `#`, `##`, `###` | naslov, podnaslov |
| `-` ili `*`, `>` | stavka, citat |
| `**jako**`, `[tekst](adresa)` | jako, link |

Granice za sada: jedan dokument do 46 KiB u prozoru; u prozoru još nema označavanja i kopiranja; prozor čeka kao dijalog (Neo DOS nastavlja kad se zatvori).

## Lekcija

`UCI PERO` (EN `LEARN QUILL`) ima četiri koraka na vežbi `RAM:vezba.md`: naslov, dve stavke, jedna jaka reč, PDF. `UCI PERO PROVERI` gleda fajl i daje sledeći korak; poslednja kartica, *Ispod haube*, pokazuje isto iz Neo DOS-a. `UCI PERO PONOVO` kreće iz početka.

Ugledano na: Markdown (Džon Gruber, 2004), Typora i Markdown uživo (2016), CygnusEd (Amiga, 1987), Apple Guide (1994).
