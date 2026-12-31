# Bluetooth u NBPOS

[English](BLUETOOTH.md) · **Srpski** · Ažurirano 31. decembra 2026

Bežični miševi, tastature i džojpedi bez svog ključića (korak 627, runda 105); slušalice, i fajlovi na telefon i sa njega (korak 628, runda 106).

## Uparivanje uređaja

| Korak | Šta radiš | Šta radi Neo |
| --- | --- | --- |
| 1 | Drži taster za uparivanje na mišu ili tastaturi dok lampica ne počne brzo da treperi | |
| 2 | Neo meni › Programi › Mreža › *Bluetooth*, ili Podešavanja › Uređaji, ili `BLUETOOTH`; pritisni S | pokazuje imena, šta je koji uređaj i koliko je blizu |
| 3 | Izaberi ga, pritisni Enter | povezuje ga; miš je gotov odmah |
| 4 | Na tastaturi otkucaj prikazan broj, pa Enter na njoj | tastatura je uparena i niko ne može da prisluškuje |
| Kasnije | uključi uređaj | javlja se sam, i posle restarta |

F zaboravlja uređaj, D prekida vezu, O isključuje Bluetooth (to se pamti), F1 pomaže, `UCI BLUETOOTH` pokazuje korake pored prozora.

## Slušalice

| Šta radiš | Šta radi Neo |
| --- | --- |
| Upariš ih kao gore (drži njihov taster za uparivanje, S, Enter) | sav zvuk Neo-a ide na njih: sistemski zvuci, muzika, igre; kad odu, vraća se na karticu računara |
| U u prozoru, ili `ZVUK IZLAZ BLUETOOTH` i `ZVUK IZLAZ AUTO` | biraš između njih i kartice; pokazuje ga i *Zvuk* u Brzom panelu |
| Tasteri na slušalicama | pauza i nastavak u Hi Fi Sound Box-u |

Zvuk je SBC, 44,1 kHz stereo, koji znaju sve Bluetooth slušalice.

## Fajlovi na telefon i sa njega

| Šta radiš | Šta radi Neo |
| --- | --- |
| Upariš telefon; oba pokazuju isti broj: Y | na spisku je kao *telefon* |
| Na telefonu: Podeli › Bluetooth › Neo | dugme **BT** na Traci postaje narandžasto, a Dijana kaže da stiže fajl; klikni ga: ime, veličina i ko ga šalje |
| Y ili N | Y ga čuva u `DH0:Documents/Received/` (drugi sa istim imenom dobija `-2`); bez odgovora se posle jednog minuta odbija |
| T u prozoru, ili *Pošalji u…* › Telefon | izabereš fajl; telefon pita svog vlasnika |
| R u prozoru | otvara fasciklu sa onim što je stiglo |

Fajl može da ima do 16 MB. iPhone ne prima fajlove preko Bluetooth-a (Apple dozvoljava samo AirDrop).

## Dugme BT na Traci

Vidi se samo kad postoji adapter: sivo kad je isključen, obojeno dok je nešto povezano, narandžasto kad fajl čeka odgovor. Klik otvara prozor.

## Isto u Neo DOS-u

| Naredba | Šta radi |
| --- | --- |
| `BLUETOOTH` | prozor (bez radnog stola: spisak) |
| `BLUETOOTH LIST` | adapter, uređaji, adrese, jačina signala u dBm, baterija |
| `BLUETOOTH SCAN` | traži osam sekundi, pa ispiše |
| `BLUETOOTH PAIR 2` | uparuje broj 2 sa spiska; može i adresa ili početak imena |
| `BLUETOOTH YES`, `NO` | uređaj pokazuje isti broj, ili drugi; prima i odbija i fajl |
| `BLUETOOTH CONNECT`, `DISCONNECT`, `FORGET 2` | isto za uparen uređaj |
| `BLUETOOTH ON`, `OFF` | i `QUICK BLUETOOTH` i *Bluetooth* u Brzom panelu; gasi ga i `WIFI AIRPLANE ON` |
| `BLUETOOTH SEND <fajl> [<n>]` | šalje fajl uparenom telefonu ili računaru; isto i `SENDTO <fajl> TELEFON` |
| `BLUETOOTH FIRMWARE [<fajl>]` | daje Intelovom adapteru njegov fajl (dole) |

Srpsko ime je `PLAVIZUB` (`TRAZI`, `UPARI`, `ZABORAVI`). Neo BASIC pokreće iste naredbe.

## Intelovim adapterima treba fajl

Intelovi adapteri (većina ploča sa Intel Wi-Fi-jem) zaborave svoj program kad ostanu bez struje, pa im ga svaki sistem šalje na početku. Fajl je Intelov i sme da se deli neizmenjen uz njegovu licencu, ali nije slobodan softver i velik je (700 do 800 KB), pa nije u samom Neo-u. Prozor kaže kako se zove.

| Adapter | Fajl |
| --- | --- |
| Wi-Fi 6E AX210, AX211 (USB 8087:0032) | `ibt-0041-0041.sfi` |
| Wi-Fi 6 AX200 (USB 8087:0029) | `ibt-20-1-3.sfi` |

1. Uzmi fajl iz Linux zbirke firmvera (`linux-firmware`, fascikla `intel`; na Linux računaru je u `/lib/firmware/intel/`).
2. Stavi ga na USB stik, ubaci stik u Neo i pritisni W u prozoru (ili otkucaj `BLUETOOTH FIRMWARE`).
3. Neo ga čuva u `DH0:devs/firmware/`, pa se ovo radi jednom.

Intelov potpis na fajlu proverava sam adapter. Neo u njemu ništa ne menja.

## Kako je napravljen

| Deo | Šta radi |
| --- | --- |
| `fortress/src/usbblue.rs` | cev u kernelu: naredbe, događaji i podaci između USB adaptera i jednog programa; ništa od toga ne tumači |
| `user/bluetooth` | program sa radiom. Ima adapter, DH0: i BOOT:, a nema ekran ni mrežu; ako padne, ostatak Neo-a radi dalje |
| `user/neo-bluetooth` | biblioteka: HCI, L2CAP, SMP, ATT i GATT, SDP, klasični i Low Energy HID, Intelov punjač; AES, CMAC i kriva P-256; ne traži memoriju, testira se na bilo kom računaru |
| `scripts/bluetooth-sim.py` | probni adapter sa mišem i tri tastature za QEMU, na Google-ovom Bumble-u |

Bezbednost:

- Prvo se proba najnoviji način uparivanja (Secure Connections, P-256). Od tastature se traži broj; ako ona to ne ume, u `paired.txt` piše `plain`.
- Uređaj koji nije pozvan ne može da se poveže. Uparen uređaj koji ponudi slabiji ključ nego ranije biva odbijen.
- Ključevi su u `DH0:bluetooth/paired.txt`. Može da ih pročita svaki program koji sme da čita DH0:, kao na svakom sistemu bez zaključane ostave ključeva; zaključano mesto stiže sa profilima.
- Slučajne brojeve daje sam procesor (RDRAND).

## Šta je probano, a šta nije

| Probano u virtuelnoj mašini | Još nije probano |
| --- | --- |
| miš i tastatura preko Low Energy, sa brojem; kucanje, pomeranje, baterija; oba odu i sama se vrate; Isključeno se pamti | pravi adapter i pravi uređaji, nijedan |
| stariji način uparivanja i klasična tastatura (biblioteka sa Bumble-om, van Neo-a) | to dvoje u samom Neo-u |
| zvuk na slušalicama, čist na 440 i 1000 Hz, sa pauzom i nastavkom sa njihovog tastera; 200 KB sa telefona i fajlovi nazad na njega, isti do poslednjeg bajta | prave slušalice i pravi telefon; koliko zvuk kasni (Neo računa 190 ms, to je procena) |
| Intelov punjač sa probnim adapterom, i čitanje dva prava Intelova fajla do poslednjeg bajta | pravi Intelov adapter |

Još ne: mikrofon na slušalicama i razgovori (HFP); zvučni formati AAC i LDAC; tasteri za jačinu na slušalicama i tastaturama; razmena u Košnici preko Bluetooth-a; džojpedi se uparuju i čitaju, ali ih igre čuju tek sa koracima 1391 do 1393; Bluetooth na Raspberry Pi 5 (UART); adapteri drugih proizvođača kojima treba fajl (Realtek, MediaTek, Broadcom).

Inspirisano: Bluetooth Setup Assistant (Mac OS X 10.2, Apple, 2002), BlueZ (Linux, 2001), Blueman (Linux, 2008), Swift Pair (Windows 10, Microsoft, 2018).
