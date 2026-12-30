# Šta Neo alati za programere mogu da nauče od Amiga Enforcer-a i Mungwall-a

*Usvojen predlog, samo dokumentacija, ništa nije kodirano. Napisano 23. decembra 2026. posle pitanja vlasnika: „Developer Tools: What can we learn from Amiga Enforcer?” ([stranica Enforcer-a, Michael Sinz](http://www.sinz.org/Michael.Sinz/Enforcer/index.html)). Engleska verzija: [ENFORCER.md](ENFORCER.md).*

**Brojevi koraka.** Brojeve 1102 do 1172 zauzeli su drugi predlozi dok je ovaj čekao; main i svi otvoreni PR-ovi ponovo su provereni 23. decembra 2026. uveče. Ideje ispod su označene E1 do E12 i to su **koraci 1173 do 1184**, koje je vlasnik usvojio 23. decembra 2026. (*„Ugradi i zatvori”*, pa *„Uradi i zatvori”*); srpska imena komandi su glavna, engleska su aliasi i koji su upisani u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Odgovori A do C ispod prate predlog.

## 1. Alati, ukratko

Na Amigi su svi programi delili jedan adresni prostor i nije bilo zaštite memorije. Zalutali pokazivač mogao je tiho da ošteti drugi program ili sistem, a pad bi došao minutima kasnije, negde drugde. Enforcer i Mungwall su terali te greške da se pokažu **odmah, sa izveštajem koji imenuje krivca**, i koristili su ih i programeri i obični korisnici.

| Alat | Šta radi | Kako | Autor, godine | Licenca |
| --- | --- | --- | --- | --- |
| **Enforcer** | Hvata nedozvoljene pristupe memoriji: najnižu stranu (osim čitanja ExecBase na adresi 4), upis u ROM, čitanje i upis na adrese gde nema memorije | Koristi MMU procesora (68020+68851, 68030, 68040, 68060) da te strane označi kao nevažeće. Loše čitanje vraća 0 (ili `$ABADFEED` uz `DEADLY`), loš upis se odbacuje, a program **nastavlja da radi**. Svaki događaj je *Enforcer hit*: ime programa, PC, adresa greške, vrsta pristupa (READ-LONG, WRITE-BYTE…), svi registri, linije steka, stanje Forbid/Disable, hunk i pomeraj | Prvi Enforcer napisao je Bryce Nesbitt (Commodore, dokument iz 1991). **Enforcer V37** je prepisao Michael Sinz (MKSoft, 1992. do 2001, poslednja V37.73) | Izvorni kod V37 je na GitHubu od 2022. pod **Apache 2.0** (provereno: README repoa `MichaelSinz/AmigaEnforcer`). Pre toga: besplatan, nekomercijalno, nije javno vlasništvo (Aminet readme) |
| Opcije Enforcer-a | `QUIET`, `TINY`, `SMALL`, `SHOWPC`, `STACKLINES n`, `AREGCHECK`, `DREGCHECK` (registri koji pokazuju na lošu memoriju), `DATESTAMP`, `DEADLY`, `VERBOSE`, `LED n` (trepne lampicom napajanja na svaki hit), izlaz `STDIO`/`FILE`/`PARALLEL`/serijski, `BUFFERED`, `INTRO "tekst"` | Podrazumevano ide na serijski port, pa drugi računar beleži hitove i kad prvi padne | Michael Sinz | kao gore |
| **Mungwall** (piše se i MungWall) | Hvata zloupotrebu hipa: prekoračenje kraja bloka, upis pre njega, oslobađanje pogrešne veličine, dvostruko oslobađanje i oslobađanje adrese 0, čitanje memorije posle oslobađanja ili pre postavljanja | Ne treba mu MMU. Stavlja **zidove** (podrazumevano 32 bajta, od 4 do 64) pre i posle svakog bloka, punjene neparnim bajtom koji se menja; proverava zidove na svakom `FreeMem`. Puni memoriju **šarama**: slobodna memorija `$ABADCAFE`, novi blokovi `$DEADF00D`, oslobođeni `$DEADBEEF`, adresa 0 `$C0DEDBAD`. Šara viđena u registru odmah govori o kakvoj grešci se radi | Ewout Walraven, na osnovu Memmung (Bryce Nesbitt) i Memwall (Randell Jesup); Commodore alati za programere, dokument V37.64 iz 1993. | U kopijama koje smo pročitali (Amiga Developer CD) nema teksta licence; uzimamo **samo ideje, za proveru** |
| Opcije Mungwall-a | `TASK ime` (prati samo ove programe, `!ime` da ih preskoči), `WAIT` (zamrzne krivca do Ctrl-C), `SNOOP` (beleži svako zauzimanje i oslobađanje), `PRESIZE`/`POSTSIZE`, `FILLCHAR`, `SHOWSTACK`, `NAMETAG` (svaki blok nosi ime vlasnika), `SHOWFAIL`, `SHOWPC`, `SHOWHUNK`, `UPDATE` (menja Mungwall koji već radi) | Pratilac **MungList** pokazuje ko drži koji blok | kao gore | kao gore |
| **SegTracker** | Pamti gde je učitan svaki program, biblioteka i uređaj, i gde su ROM moduli | Zakrpi `LoadSeg`/`UnLoadSeg`; svaka adresa onda postaje *ime, hunk, pomeraj*. „Hunk-o-matic za ceo sistem” | Michael Sinz, 1992. do 2001. | Apache 2.0 |
| **FindHit** | Pretvara *hunk i pomeraj* iz hita u **izvornu datoteku i red** | Čita `LINE` debug hunk (SAS/C, DICE) | Michael Sinz | Apache 2.0 |
| **LawBreaker** | Mali program koji **namerno krši pravila** (četiri hita i jedan Alert), da vidiš da Enforcer radi i kako izgleda izveštaj; preveden sa debug redovima da se na njemu proba FindHit | | Michael Sinz | Apache 2.0 |
| **MMU** | Prikazuje (i menja) MMU tabele 68040/060, jedan red po opsegu strana koje su mapirane isto | | Michael Sinz, V37.62 | Apache 2.0 |
| **Move4K** | Pomera šta može iz prva 4 KB chip RAM-a, da se cela prva strana od 4 KB čuva bez usporavanja | Strane na 68040 su 4 KB, a nevažeći treba da bude samo 1 KB | Michael Sinz | Apache 2.0 |
| **RebootOff** | Uredno gasi Enforcer pri resetu sa tastature | Mali obrađivač reseta | Michael Sinz | Apache 2.0 |
| Kasniji rođaci | **Wipeout** (Olaf Barthel, Amiga, kasnije port za MorphOS; i pulovi memorije, izvorni kod priložen, licenca za proveru); **AROS**: opcija `mungwall` pri pokretanju debug izdanja, `CheckMem`, `LeakWatch`, `set __debug_mem` u Shell-u, Snoopy, Sashimi (provereno na AROS stranici o debagovanju) | | | |

**Šta licenca znači za Neo.** Neo je GPLv3. Apache 2.0 kod sme da uđe u GPLv3 program (samo u tom smeru), uz zadržan copyright i NOTICE tekst. U praksi je izvorni kod Enforcer-a 68k asembler i SAS/C za jednu porodicu procesora, pa Neo **uzima ideje, oblik izveštaja i imena opcija, a piše svoj Rust kod**; zasluga ide u *O programu* svakog programa i u liste *Inspired by*. Uslovi Mungwall-a nisu jasni, pa samo ideje.

## 2. Gde je Neo danas (main, 23. decembar 2026)

| Šta | Stanje | Fajl |
| --- | --- | --- |
| Programi rade u svom adresnom prostoru; memorija kernela se ne može čitati iz programa | urađeno; program `crash` to proverava (čita memoriju kernela i mora biti zaustavljen) | `user/crash`, `fortress/src/process.rs` |
| Zaštitna strana steka kernela | urađeno (prelivanje steka se prijavi, ne resetuje) | `fortress/src/arch/x86_64/idt.rs` |
| Hip kernela | lista slobodnih blokova (first-fit), bez zidova i šara | `fortress/src/mem/heap.rs` |
| Grim Reaper / Guru | prvi delovi (koraci 490 do 494): razlog, PC, Guru broj, povratne adrese; imena funkcija iz ELF-a tek dolaze | `fortress`, Neo DOS `GURU` |
| Prijava greške iz sistema | prvi deo kodiran (korak 813): `BUGREPORT` / `PRIJAVI`, ništa se ne šalje samo | `user/neodos/src/bugreport.rs` |
| Testerski sto | prvi deo u Neo DOS-u (korak 691) | Neo DOS `TESTER` |
| SDK, test kutija, AROS komplet | planirano (koraci 809, 811, 812) | [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) |

Velika razlika od Amige: na Neu loš pokazivač **već** zaustavlja program umesto da sruši sistem (za to postoji Tvrđava). Zato pouka nije „dodaj zaštitu” nego druga polovina Enforcer-a: **prijavi grešku tako dobro da se popravi za par minuta**, pusti program da nastavi kad korisnik to želi, i uhvati greške hipa koje nijedan MMU ne vidi.

## 3. Ideje za Neo (predlog)

Sve ide u programe koje Neo već ima (prozor Grim Reaper, Testerski sto, Neo DOS, Pomoć, SDK, test kutija, Domar / Kontrolna tabla); nema nove aplikacije. Svaka ideja dobija stavku u Start meniju ili pull-down meniju, po pravilu za nove funkcije.

| # | Korak | Ideja | Gde u Neu | Verzija | Oko (č-m) | Srpski ili jugoslovenski ugao | Inspired by (izvor, platforma, godina, provereno?) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| E1 | 1173 | **Enforcer režim za programe**: loš pristup postaje *hit* sa izveštajem u stilu Enforcer-a (program, PC, adresa, READ/WRITE i veličina, registri, linije steka). Podrazumevano ostaje *zaustavi program*; za test izdanja i programere `ENFORCER ON` pušta da čitanje vrati 0 i odbacuje upis, pa program nastavlja i skupljaju se **svi** hitovi, ne samo prvi. Opcije sa starim imenima: `QUIET`, `TINY`, `SMALL`, `STACKLINES`, `DATESTAMP`, `DEADLY` | Neo DOS `ČUVAR` (alias `ENFORCER`); prozor Grim Reaper › *Detalji*; Podešavanja › Za programere | 1.0 | 1,5 | Srpsko ime **Čuvar** i izveštaj na srpskoj latinici ili ćirilici, sa engleskim ispod | Enforcer V37 (Michael Sinz, Amiga, 1992. do 2001, provereno) |
| E2 | 1174 | **Mungwall za hip kernela**: u debug i test izdanjima hip Tvrđave stavlja zidove pre i posle svakog bloka, proverava ih pri oslobađanju, puni novu i oslobođenu memoriju šarama i prijavljuje oslobađanje pogrešne veličine i dvostruko oslobađanje. Stavka GRUB-a *Neo (debug)* dobija `mungwall`; `MUNGWALL INFO` pokazuje brojače | `fortress/src/mem/heap.rs`; GRUB meni; Neo DOS `BEDEM` (alias `MUNGWALL`) | 1.0 | 1,5 | Klasične Amiga šare ostaju (svako može da potraži `$DEADBEEF`), plus jedna srpska heks reč za oslobođenu memoriju, `$BEDABEDA`, objašnjena u Pomoći | Mungwall (Ewout Walraven, Amiga, 1993, provereno); AROS opcija `mungwall` (AROS, godina za proveru) |
| E3 | 1175 | **LawBreaker za Neo**: program `crash` raste u **Prekršioca** (engleski alias LawBreaker): četiri poznata hita (čitanje nule, čitanje kernela, upis u kod samo za čitanje, prekoračenje hipa) i jedan Guru, sa debug redovima da se proba E4. Postaje stalna stavka liste REAL-PC-TEST: „četiri hita, svi imenovani, radni sto radi dalje” | `user/crash`; Testerski sto › *Proveri čuvara*; Neo DOS `PREKRŠILAC` (alias `LAWBREAKER`) | 1.0 | 0,5 | Ime **Prekršilac**; *O programu* čuva Sinzovu šalu „4 poznata hita, neće biti popravljena” na oba jezika | LawBreaker (Michael Sinz, Amiga, 1992. do 2001, provereno) |
| E4 | 1176 | **SegTracker i FindHit za Neo**: svaka adresa u hitu ili Guru postaje *program ili biblioteka + pomeraj + funkcija*, a kad program ima debug redove (DWARF), **datoteka i red**. Jedan zajednički razrešivač za Grim Reaper (491), `BUGREPORT` (813) i SDK | `neo-debug.library` u `LIBS:`; Neo DOS `NAĐI` (alias `FINDHIT`) | 1.0 | 2 | Datoteka i red prikazani srpskim rečima („datoteka, red”); radi sa putanjama sa č, ć, š, ž, đ | SegTracker, FindHit (Michael Sinz, Amiga, 1992. do 2001, provereno); ARDA razrešivač simbola (Nick Andrews, AROS, 2026, iz reda koraka 813) |
| E5 | 1177 | **Kuda idu hitovi**: serijski port (GRUB serijski već postoji), `RAM:hits.log` i `DH0:` kad se može pisati, jedna tiha beleška na Traci i, kao opcija `LED` u Enforcer-u, kratko trepnuće lampice Caps Lock. Isti hit na istom mestu broji se jednom, uz brojač | Traka; Neo DOS `ENFORCER FILE`/`SERIAL`; BOOTLOG | 1.0 | 0,5 | Beleška na Traci na jeziku radnog stola; zaglavlje loga na oba jezika | Izlazne opcije Enforcer-a (Amiga, 1992. do 2001, provereno) |
| E6 | 1178 | **Hitovi na Testerskom stolu**: red *Hitova u ovoj sesiji: 0* i *Zidovi hipa: čisto*; `TESTER REPORT` i `BUGREPORT` prilažu log hitova (posle filtera privatnosti iz 813). Nula hitova postaje pravilo za prolaz u REAL-PC-TEST | Testerski sto (691); REAL-PC-TEST | 1.0 | 0,5 | Srpski testeri vide brojače prvo na srpskom; test lista ostaje SR i EN | Izveštaji Enforcer-a koje su slali beta testeri (Amiga, 1990-e, za proveru) |
| E7 | 1179 | **Mungwall za programe**: kad `neo_rt` dobije hip (i za biblioteke u `LIBS:`), isti zidovi i šare po programu, uključeni samo za izabrane: `MUNGWALL TASK quill` ili `!quill`, `WAIT` zamrzne krivca za debager, `NAMETAG` svakom bloku daje ime vlasnika | `neo_rt`; Domar › Programi › *Prati memoriju*; Neo DOS | 1.1 | 2 | Dečji profil nikad ne vidi ove menije; srpska strana pomoći „Kako se lovi greška u memoriji” | Opcije Mungwall-a (Amiga, 1993, provereno); Wipeout (Olaf Barthel, Amiga, godina i licenca za proveru) |
| E8 | 1180 | **MungList i LeakWatch**: ko drži koju memoriju, i pogled *pre i posle* koji pokazuje šta je program ostavio za sobom (blokove, fajlove, prozore, portove). Hrani budžet po programu iz koraka 781 | Domar / Kontrolna tabla (Win+Shift+Esc) › *Memorija*; Neo DOS `MUNGLIST`, `LEAKWATCH` | 1.1 | 1,5 | Isti brojači za srpske školske kabinete (743 do 747): nastavnik vidi koja vežba curi | MungList (Amiga, 1993, provereno); LeakWatch i `__debug_mem` (AROS, godina za proveru) |
| E9 | 1181 | **Alat za mapu MMU**: jedan red po opsegu adresnog prostora programa (kod, stek, hip, uređaji, deljeno), korisnicima samo za čitanje; izmene samo u režimu za programere. Pridružuje se Mapi sistema iz koraka 779 | Domar › Mapa sistema › *Memorija programa*; Neo DOS `MAPA` (alias `MMU`) | 1.1 | 1 | Oznake mape na srpskom; pogled na mapu od 64 KB u stilu Galaksije za čas sa decom | Alat MMU (Michael Sinz, Amiga, V37.62, provereno); prikaz komponenti Sculpt OS-a (Genode, za proveru) |
| E10 | 1182 | **SDK i test kutija sa uključenim čuvarima**: `neo-sdk run --guard` pokreće program u test kutiji (811) sa Enforcer režimom i Mungwall-om za taj program; `neo-sdk test` pušta Rust testove pod Miri-jem, a C delove pod AddressSanitizer-om na PC-ju programera; CI dobija posao koji podigne QEMU, pusti Prekršioca i padne na neočekivani hit | SDK (812), test kutija (811), GitHub CI | 1.2 | 2 | Primeri i poruke SDK-a na srpskom i engleskom; srpski tutorijal „Prvi lov na grešku” u AROS kompletu | Postavka Enforcer + Mungwall za programere (Amiga Mail I-47, Carolyn Scheppner, godina za proveru); Miri (Rust, za proveru); AddressSanitizer (LLVM, 2012, za proveru) |
| E11 | 1183 | **Prijava greške sa hitom unutra**: `BUGREPORT` i *Prijavi grešku…* (813) dodaju poslednje hitove sa datotekom i redom (E4), spajaju duplikate, uklanjaju privatne podatke i pokazuju sve pre slanja; GitHub zadatak dobija oznaku *memory* i deo koda | Pomoć › Prijavi grešku…; Grim Reaper; Testerski sto | 1.2 | 1 | Naslovi šablona na oba jezika; srpski testeri pišu na srpskom, izveštaj dodaje red sažetka na engleskom | Logovi Enforcer-a slati programerima (Amiga, 1990-e, za proveru); Ubuntu Apport (Linux, 2007, provereno u redu 691) |
| E12 | 1184 | **Tačke praćenja i ponovno puštanje**: *Prati ovu promenljivu* u Neo debageru preko x86 debug registara (i ARM tačaka praćenja, netestirano), pa upis na jednu adresu postaje hit sa imenom onoga ko piše; kasnije snimanje i ponovno puštanje jednog programa za greške koje dođu jednom u sto pokretanja. Linux domen drajvera dobija KASAN u debug izdanju | Neo debager (SDK); Domar › Za programere | 1.3 | 3 | Lekcija za srpske fakultetske kurseve (operativni sistemi), materijal ponuđen upstream-u na srpskom | x86 debug registri (Intel 80386, 1985, za proveru); rr (Mozilla, 2014, za proveru); KASAN (Linux, 2015, za proveru) |
| | | **Ukupno** | | | **17 č-m**: 1.0 = 6,5, 1.1 = 4,5, 1.2 = 3, 1.3 = 3 | | |

**Šta Neo ne uzima.** Move4K i RebootOff rešavaju probleme veličine strane na 68040 i Amiga reseta; Neo nema ni jedno (nijedan program nije mapiran na adresu 0, a topli restart 616 pokreće svež kernel). Ponašanje *vrati 0 i nastavi* (E1) nikad nije podrazumevano za obične korisnike, samo opcija za testere i programere.

## 4. Srpski i jugoslovenski ugao za celu temu

| Ideja | Šta |
| --- | --- |
| Srpska imena | **Čuvar** (Enforcer), **Bedem** (Mungwall), **Prekršilac** (LawBreaker), **Nađi** (FindHit), **Mapa** (MMU); engleska imena ostaju kao aliasi, kao kod svih Neo DOS komandi (814) |
| Srpska heks reč | `$BEDABEDA` za oslobođenu memoriju pored Amiga šara; Pomoć navodi sve šare sa značenjem na oba jezika |
| Škole | kratak čas „Lovac na greške”: pusti Prekršioca, pročitaj četiri hita, nađi red; uklapa se u školsku upotrebu u 1.1 (743 do 747) i srpske sajtove za učenje kao što je Petlja (za proveru) |
| Istorija kućnih računara | jugoslovenski kućni računari (Galaksija, 1983; Lola 8, Orao) nisu imali nikakvu zaštitu memorije; čas pokazuje zašto je čuvar važan, uz mapu iz E9 |

## 5. Inspired by (izvori)

| Izvor | Platforma | Godina | Provereno |
| --- | --- | --- | --- |
| Enforcer V37 i njegovi alati (SegTracker, FindHit, LawBreaker, MMU, Move4K, RebootOff), Michael Sinz | Amiga (68020 do 68060) | 1992. do 2001; Apache 2.0 izvorni kod na GitHubu 2022. | provereno (stranica sinz.org, GitHub README, Enforcer.doc) |
| Prvi Enforcer, Bryce Nesbitt | Amiga | dokument iz 1991. | provereno (kopija Commodore dokumenta) |
| Mungwall, Ewout Walraven (od Memmung i Memwall) | Amiga | dokument iz 1993, V37.64 | provereno (kopija mungwall.doc); licenca za proveru |
| „Debugging with Enforcer and Mungwall”, Carolyn Scheppner, Amiga Mail I-47 | Amiga | godina za proveru | provereno (tekst) |
| Wipeout, Olaf Barthel i drugi | Amiga, MorphOS | za proveru | delimično (Aminet readme) |
| AROS mungwall, CheckMem, LeakWatch, `__debug_mem` | AROS | za proveru | provereno (AROS stranica o debagovanju) |
| Miri, AddressSanitizer, KASAN, rr, x86 debug registri | Rust, LLVM, Linux, Mozilla, Intel | vidi tabelu | za proveru |

## 6. Odluke (23. decembar 2026)

| # | Pitanje | Odlučeno |
| --- | --- | --- |
| A | Uneti E1 do E12 u roadmap kao korake 1173 do 1184? | da, svih dvanaest; deo za 1.0 (E1 do E6, 6,5 č-m) posle tekuće runde |
| B | Srpska imena Čuvar / Bedem / Prekršilac, ili samo Enforcer / Mungwall? | oba, engleska kao aliasi |
| C | `$BEDABEDA` kao dodatna šara, ili samo klasične Amiga šare? | oba, klasične prve |
