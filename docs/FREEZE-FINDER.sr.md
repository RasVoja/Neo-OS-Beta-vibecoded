# Čuvar zamrzavanja (S-184)

*English: [FREEZE-FINDER.md](FREEZE-FINDER.md)*

Test S-184 na Threadripper računaru: "još uvek postoji zamrzavanje sistema posle nekog vremena, kako detektovati uzrok?" Zamrzavanje ne ostavlja trag: ekran stane, često i miš, a jedini izlaz je Reset. Zato Neo sada sam pazi na obe vrste zamrzavanja i **imenuje mesto u kodu** pre nego što bude kasno.

| Šta se zamrzne | Šta vidiš | Ko primeti | Šta zapiše |
| --- | --- | --- | --- |
| Ceo računar, i miš | Crvena kutija gore na ekranu: "FREEZE: a kernel lock is never let go" | Procesor koji nekoliko sekundi čeka bravu kernela (prava čekanja traju mikrosekunde) | Gde čeka i gde je brava uzeta: fajl i red u kernelu (`Waits at:` i `Taken at:`), vreme od starta, procesor |
| Radni sto prestane da crta, miš se možda još pomera | Crvena kutija: "FREEZE: the desk has not drawn for 10 seconds" | Tajmer kernela: sto kuca jednom u sekundi, deset sekundi bez kucanja | Da li je sto čekao ili bio zauzet, tri najzauzetija zadatka u tim sekundama sa udelom procesora, slobodna memorija, vreme od starta |

## Šta da radiš kad se zamrzne

1. **Slikaj crvenu kutiju** (telefon je dovoljan) i pošalji je uz test listu. Dva reda `Waits at:` i `Taken at:` vode pravo do reda koji treba popraviti.
2. Ako kutija ne dođe za 30 sekundi, zamrzavanje je treće vrste (petlja sa isključenim prekidima van brave, ili sam hardver). Javi i to: i to je trag.
3. Pritisni Reset. Ako Neo nastavi (sto se vratio), otkucaj `ZASTOJ` (engleski `HANGS`) u Neo DOS-u: pokazuje poslednji zapis, a `BOOTLOG hangs` ga pokazuje u dnevniku pokretanja, uz "The desk came back after n s" kad se vratio.

## Naredbe

| Naredba | Šta radi |
| --- | --- |
| `ZASTOJ` (EN `HANGS`) | Poslednji zapis čuvara, ili "od starta nije bilo zastoja" |
| `BOOTLOG hangs` | Isti redovi u dnevniku pokretanja (slučaj radnog stola) |

## Kako radi

- Svaka brava kernela (`fortress/src/sync.rs`) pamti fajl i red gde je poslednji put uzeta (`#[track_caller]`, jedan upis po uzimanju). Čekanje od 2^28 okretaja znači zastoj: programi rade na prvom procesoru, a uzeta brava drži prekide isključenim, pa onaj ko je drži nikad ne može da nastavi. Izveštaj ide pravo na serijski port i u framebuffer, **bez heap-a i bez druge brave**, jer baš one mogu biti zaglavljene (`fortress/src/watchdog.rs`).
- Sto šalje `beat` (hardverski poziv 56) jednom u sekundi iz glavne petlje; tajmer proverava jednom u sekundi. Kernel pamti vreme procesora svakog zadatka pri svakom kucanju, pa zapis kaže ko je trošio procesor dok je sto ćutao. Čuvar ne pazi dok se sto namerno gasi (gašenje, restart).
- Test pokretanja (`scripts/test-boot-x86_64.sh`, 2c, `neo.test=deadlock`) uzima bravu dvaput i proverava da su oba mesta imenovana.

Inspired by: lockdep (2006) i soft-lockup watchdog (2008) Linux kernela, izveštaji Enforcer-a na Amigi (1992).

## Šta dolazi kasnije

Nije u ovoj izmeni (pravilo vlasnika: prvo završiti otvorene niti): čuvar na drugom procesoru koji NMI-jem zaustavi zaglavljen prvi procesor i imenuje tačnu instrukciju, i čuvanje zapisa na disku preko Reset-a (WRX80 briše RAM na resetu, pa `RAD:` ne može da ga sačuva).

Vidi i [RECOVERY.sr.md](RECOVERY.sr.md), [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md), [ENFORCER.sr.md](ENFORCER.sr.md).
