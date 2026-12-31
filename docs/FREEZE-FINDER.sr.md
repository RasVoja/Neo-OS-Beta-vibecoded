# Čuvar zamrzavanja (S-184)

*English: [FREEZE-FINDER.md](FREEZE-FINDER.md)*

Test S-184 na Threadripper računaru: "još uvek postoji zamrzavanje sistema posle nekog vremena, kako detektovati uzrok?" Zamrzavanje ne ostavlja trag: ekran stane, često i miš, a jedini izlaz je Reset. Zato Neo sada sam pazi na obe vrste zamrzavanja i **imenuje mesto u kodu** pre nego što bude kasno.

| Šta se zamrzne | Šta vidiš | Ko primeti | Šta zapiše |
| --- | --- | --- | --- |
| Ceo računar, i miš | Crvena kutija gore na ekranu: "FREEZE: a kernel lock is never let go" | Procesor koji nekoliko sekundi čeka bravu kernela (prava čekanja traju mikrosekunde) | Gde čeka i gde je brava uzeta: fajl i red u kernelu (`Waits at:` i `Taken at:`), vreme od starta, procesor |
| Radni sto prestane da crta, miš se možda još pomera | Crvena kutija: "FREEZE: the desk has not drawn for 10 seconds" | Tajmer kernela: sto kuca jednom u sekundi, deset sekundi bez kucanja | Da li je sto čekao ili bio zauzet, tri najzauzetija zadatka u tim sekundama sa udelom procesora, slobodna memorija, vreme od starta |

## Radna površina se sama vraća (korak 1638)

| Šta se desi | Šta Neo uradi | Šta ti vidiš |
| --- | --- | --- |
| Radna površina padne (greška u njoj) | Čuvar je pokreće ponovo za manje od sekunde | Ekran trepne, prozori su opet tu, a Dijana i Neo DOS kažu da se to desilo |
| Radna površina stoji (petlja, čekanje) | Posle 10 sekundi zapisuje šta je radila, gasi je i pokreće ponovo | Crvena kutija, pa opet radna površina |
| Pada opet i opet (četiri puta u minutu) | Odustaje, da ekran ne bi treptao; Neo DOS radi dalje | Crvena kutija kaže da je Shift+Alt+Alt novi start |

Ostaje: svaki program koji radi, njegov prozor i tekst u njemu, ono što si kucao u Neo DOS-u, izgled, jezik, ikone i zvuci. **Ne ostaje:** mesto na koje si prevukao prozor (otvara se kao nov), prozori same radne površine (Kalkulator broji od nule, Podešavanja se zatvore) i do 10 sekundi dok čuvar ne bude siguran. Ako stane samo jezgro (prvi red gornje tabele), ovo ne pomaže: tu ostaje Reset.

Probaj: `ZASTOJ PROBA` (radna površina padne) i `ZASTOJ PROBA STOJI` (stane, pa se vrati za oko 10 sekundi). Za napredne: `ZASTOJ` posle toga pokazuje razlog sa fajlom i redom, `BOOTLOG hangs` ga čuva u dnevniku.

## Šta da radiš kad se zamrzne

1. **Slikaj crvenu kutiju** (telefon je dovoljan) i pošalji je uz test listu. Dva reda `Waits at:` i `Taken at:` vode pravo do reda koji treba popraviti.
2. Ako kutija ne dođe za 30 sekundi, zamrzavanje je treće vrste (petlja sa isključenim prekidima van brave, ili sam hardver). Javi i to: i to je trag.
3. Pritisni Reset. Ako Neo nastavi (sto se vratio), otkucaj `ZASTOJ` (engleski `HANGS`) u Neo DOS-u: pokazuje poslednji zapis, a `BOOTLOG hangs` ga pokazuje u dnevniku pokretanja, uz "The desk came back after n s" kad se vratio.

## Naredbe

| Naredba | Šta radi |
| --- | --- |
| `ZASTOJ` (EN `HANGS`) | Poslednji zapis čuvara, ili "od starta nije bilo zastoja" |
| `ZASTOJ PROBA`, `ZASTOJ PROBA STOJI` (EN `HANGS TEST`, `HANGS TEST STUCK`) | Radna površina padne ili stane namerno, da vidiš kako se vraća |
| `BOOTLOG hangs` | Isti redovi u dnevniku pokretanja (slučaj radnog stola) |

## Kako radi

- Svaka brava kernela (`fortress/src/sync.rs`) pamti fajl i red gde je poslednji put uzeta (`#[track_caller]`, jedan upis po uzimanju). Čekanje od 2^28 okretaja znači zastoj: programi rade na prvom procesoru, a uzeta brava drži prekide isključenim, pa onaj ko je drži nikad ne može da nastavi. Izveštaj ide pravo na serijski port i u framebuffer, **bez heap-a i bez druge brave**, jer baš one mogu biti zaglavljene (`fortress/src/watchdog.rs`).
- Sto šalje `beat` (hardverski poziv 59) jednom u sekundi iz glavne petlje; tajmer proverava jednom u sekundi. Kernel pamti vreme procesora svakog zadatka pri svakom kucanju, pa zapis kaže ko je trošio procesor dok je sto ćutao. Čuvar ne pazi dok se sto namerno gasi (gašenje, restart).
- Test pokretanja (`scripts/test-boot-x86_64.sh`, 2c, `neo.test=deadlock`) uzima bravu dvaput i proverava da su oba mesta imenovana.

Inspired by: lockdep (2006) i soft-lockup watchdog (2008) Linux kernela, izveštaji Enforcer-a na Amigi (1992).

## Šta dolazi kasnije

Nije u ovoj izmeni (pravilo vlasnika: prvo završiti otvorene niti): čuvar na drugom procesoru koji NMI-jem zaustavi zaglavljen prvi procesor i imenuje tačnu instrukciju, i čuvanje zapisa na disku preko Reset-a (WRX80 briše RAM na resetu, pa `RAD:` ne može da ga sačuva).

Vidi i [RECOVERY.sr.md](RECOVERY.sr.md), [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md), [ENFORCER.sr.md](ENFORCER.sr.md).
