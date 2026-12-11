# Snimač ekrana i TEMP:

[English](SCREEN-RECORDER.md) · **Srpski** · 2. decembar 2026, na zahtev vlasnika (29. novembar 2026): „screen recorder koji dampuje u TEMP: ili negde radno, a meni na flash na FAT/NTFS čitljivu particiju, da kasnije mogu da učitam fajl za test i promo; verujem da gejmeri, testeri i drugi vole lak screen record", i „generalni TEMP: koji se autočisti".

Sve na ovoj strani je **[lite]**: samo softver, na običnim x86_64 i ARM računarima. Koraci 520 do 525 **rade u ISO-u već sada**; koraci 526 i 527 rade od 11. decembra 2026 (USB stikovi sa FAT32, exFAT; NTFS samo za čitanje); 528 do 531 su planirani.

## Šta radi danas [done]

### TEMP: se sam čisti (koraci 523 do 525)

- `TEMP:` (kraće: `T:`) je mesto za stvari napravljene na trenutak: slike ekrana, snimke, raspakovane fajlove, keš. Živi u memoriji, u `RAM:t/`, pa je **prazan posle svakog restarta**, kao `T:` na Amigi.
- Dok računar radi, fajlovi u `TEMP:` stariji od **24 sata** sami se brišu: kad se Neo DOS pokrene i pre svakog `TEMP`, `GRAB` i `RECORD`. `SETENV SAVE TEMPHOURS 4` menja broj sati (čuva se u `ENVARC:`).
- `TEMP` kaže koliko fajlova ima u `TEMP:` i koliko mesta zauzimaju, i koliko je `RAM:` slobodan; `TEMP CLEAN` odmah prazni `TEMP:` (i `DH0:t/`). Čišćenje nikad ne ide preko Kante: ono što je u `TEMP:` nikad nije ni trebalo da se čuva.
- `TEMP:` ili `T:` otkucan sam ide tamo i pokazuje sadržaj, kao na Amigi; `ASSIGN` nabraja sve diskove i imena (`TEMP:`, `T:`, `ENVARC:`); `TEMPHOURS` kaže sate, a `TEMPHOURS 4` ih menja (3. decembar 2026, posle prvog testa na pravom PC-ju).
- Svaka komanda prima `TEMP:` i `T:` kao mesto: `DIR TEMP:`, `TYPE T:beleske.txt`, `COPY TEMP:grab-001.qoi DH0:`.
- *Inspirisano: `T:` dodeljen `RAM:T` u AmigaOS-u (Amiga, 1985), `/tmp` na tmpfs-u i čišćenje po starosti u systemd-tmpfiles (Linux, 2010), Storage Sense (Windows 10, 2015).*

### GRAB i RECORD (koraci 520 do 522)

- `GRAB` pravi jednu sliku celog ekrana u `TEMP:grab-001.qoi`. `GRAB DH0` je stavlja na disk (`DH0:t/`).
- `RECORD 60` snima ekran 60 sekundi, 5 slika u sekundi, **dok ti radiš dalje**: snimač je posebna nit u kernelu, pa Sto, miš i svi programi rade normalno. `RECORD 30 10` pravi 10 slika u sekundi (1 do 10, najviše 600 sekundi, 1 800 slika po snimku). `RECORD 60 5 DH0` snima na disk. `RECORD STOP` završava ranije; `RECORD` sam kaže dokle je stigao (`Recording take 01: 42 pictures so far`) ili šta ima poslednji snimak, i kojom brzinom je ovaj računar stvarno pravio slike (`They took 19.8 s: 5.0 pictures a second`).
- Slike su **QOI** fajlovi (*Quite OK Image*): bez gubitka kvaliteta, dovoljno jednostavni da se pišu u kernelu, a čitaju ih ffmpeg, GIMP, ImageMagick i većina pregledača. Snimak je `rec-01-0001.qoi`, `rec-01-0002.qoi` i tako dalje. Pun Sto 1920 × 1080 je oko 50 do 150 KB po slici (65 KB na test PC-ju: ravne boje se dobro pakuju), 800 × 600 oko 25 KB.
- Na bilo kom računaru sa ffmpeg-om (5.1 ili novijim), `scripts/rec-to-video.sh` pretvara snimak u MP4 (H.264) koji pušta svaki telefon, pregledač i video sajt: daš mu folder sa slikama, ili Neo disk iz QEMU-a direktno:

  ```sh
  scripts/rec-to-video.sh /putanja/do/slika 1 5 test-izvestaj.mp4
  scripts/rec-to-video.sh dh0.img 1 5 promo.mp4   # RECORD ... DH0 u QEMU-u
  ```

- Slike se čitaju iz zadnjeg bafera servisa ekrana (Sto nacrtan u običnom RAM-u), sa strelicom miša preko, a ne iz video memorije: čitanje video memorije nazad traje oko sekunde po slici na pravoj kartici. Snimak traje onoliko sekundi koliko je traženo; računar sporiji od tražene brzine preskače slike umesto da snima duže (popravljeno posle testa S-151b, 3. decembar 2026).
- Privatnost: samo Neo DOS na konzoli sme da slika ekran (programu treba ručka konzole, kao za `USB` i `PCI`). Kasnije Brava pita korisnika jednom po programu i pokazuje crvenu tačku na Traci dok god nešto snima.
- Testirano u CI-ju (`scripts/test-boot-x86_64.sh`): samoprovera kernela pretvara sliku u QOI i nazad i proverava svaki piksel, pa proverava sliku pravog ekrana; jedno podizanje kuca `GRAB`, `RECORD` od dve sekunde (10 slika), `DIR TEMP:`, `TEMP`, `TEMP CLEAN` i `GRAB DH0`, a slika se čita nazad sa diska tar-om.
- *Inspirisano: QOI format (Dominic Szablewski, 2021); Grabbit, hvatač ekrana (Amiga, 1987); snimanje ekrana sa Shift-Cmd-5 (macOS Mojave, 2018); Xbox Game Bar (Windows 10, 2015); snimanje igara u Steam-u (2024).*

### Kako tester to koristi danas

1. U Neo DOS-u: `RECORD 120`, pa uradi test na Stolu.
2. `RECORD STOP` na kraju; `RECORD` pokazuje broj snimka.
3. U QEMU-u: snimaj sa `DH0`, pa `scripts/rec-to-video.sh` na slici diska daje MP4 za izveštaj ili promo.
4. Na pravom PC-ju slike ostaju u `TEMP:` dok računar ne nauči da piše na USB ključ (koraci 526 i 527 ispod). Do tada su izveštaj linije boot loga i `VER`, a pomaže i snimak ekrana telefonom.

## Planirano [lite]

| Korak | Šta | Procena |
| --- | --- | --- |
| 526 | **USB ključevi i diskovi:** USB mass storage (Bulk-Only, pa UAS) na xHCI drajveru; ključ se pojavi kao `USB0:` kad se uključi, na Amiga način, i bezbedno se skida sa `DISMOUNT USB0:` ili sa Trake | 2 čovek-meseca |
| 527 | **FAT32 i exFAT, čitanje i pisanje**, da `COPY TEMP:rec-01-* USB0:` stavi snimak na ključ koji čitaju Windows, macOS, Linux, telefoni i televizori; zatim `RECORD 60 USB0:` snima direktno na njega. NTFS čitanje i pisanje dolazi preko Linux domena za drajvere (ntfs3) kad stigne Linux kutija | 2,5 čovek-meseca |
| 528 | **Snimanje sa Stola:** *Snimi ekran* u Neo meniju, **Neo + Shift + R** pokreće i zaustavlja, **Neo + Shift + G** hvata jednu sliku; crvena tačka i vreme na Traci; prozor, deo ekrana ili jedan monitor umesto celog ekrana; Dijana kaže gde je fajl otišao | 1,5 čovek-mesec |
| 529 | **Video u sistemu:** MP4 sa H.264 ili AV1 koji piše sam Neo, na koderu grafičke karte gde ga ima (Intel Arc AV1 i H.264, AMD VCN, NVIDIA NVENC, Raspberry Pi 5 u softveru), FFV1 bez gubitka za NeoFilm; QOI slike ostaju rezerva koja uvek radi | 4 čovek-meseca |
| 530 | **Za testere:** klikovi i tasteri prikazani na snimku, zvuk iz računara i sa mikrofona, i *Test izveštaj*: jedan folder sa snimkom, `BOOTLOG`, `VER` i spiskovima hardvera, spreman za kopiranje na ključ ili slanje | 2 čovek-meseca |
| 531 | **Za gejmere i strimere:** *Sačuvaj poslednjih 30 sekundi* (snimak koji se drži u memoriji, Neo + Shift + S), snimanje igre punom brzinom na koderu grafičke karte; strimovanje i scene ostaju u **Emisiji** (OBS Studio), koja dobija iste tastere | 2 čovek-meseca |

Koraci 526 do 531: oko **14 čovek-meseci**. Koraci 520 do 525 su uzeli oko 220 sati.

## Gde se uklapa

- Jedan program za jedan posao ([APP-NAMES.sr.md](APP-NAMES.sr.md)): brzi snimač je funkcija sistema (Neo DOS, Neo meni i tasteri), kao `GRAB`; **Emisija** (OBS Studio) ostaje program za strimovanje i scene, a **NeoFilm** za montažu ([CREATIVE-APPS.sr.md](CREATIVE-APPS.sr.md)).
- DeLorean nikad ne pravi kopiju `TEMP:` osim ako to štikliraš ([BACKUP.sr.md](BACKUP.sr.md)); podešavanja ostaju u `ENV:` ([ADVANCED.sr.md](ADVANCED.sr.md)).
- Neo DOS: [NEO-DOS.sr.md](NEO-DOS.sr.md). Testiranje na pravom PC-ju: [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md).
