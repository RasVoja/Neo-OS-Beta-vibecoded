# CPU profili: FPU i MMU

[English](CPU-PROFILES.md) · **Srpski** · Plan i prvi korak, 3. decembar 2026. (MID prioritet)

Neo Boing Platinum OS radi na običnim x86_64 PC računarima. Treba da koristi ono što noviji procesor ume (AVX2 vektorsku jedinicu Zen 2, PCID Intel 10. generacije), a da i dalje radi na minimumu, Athlon 64 X2 ili Core 2. Ova stranica to deli na tri **profila**. Za svaku mogućnost piše da li je NBPOS koristi, kako se prepoznaje preko CPUID i šta se dešava kad je procesor nema. **Mogućnost koje nema nikad ne obara sistem: NBPOS se vraća na stariji način.**

## Šta je urađeno (korak 495)

Pri svakom startu Fortress čita CPUID i upisuje tri reda u boot log:

```
CPU profile: Base AMD64 (x86-64-v1) on AuthenticAMD.
CPU FPU: x87 yes, MMX yes, SSE2 yes, SSE3 yes, SSSE3 no, ... AVX2 no, FMA3 no, F16C no, ...
CPU MMU: NX yes, global pages yes, PAT yes, 1 GB pages no, PCID no, ... ; 48-bit virtual, 40-bit physical addresses.
```

`PROFILE` u Neo DOS-u (ili `CPUID`, `FEATURES`) pokazuje te redove, dodatke (SSE4a, CMPXCHG16B, LZCNT, MOVBE, XSAVE, 3DNow!, CLFLUSHOPT, FSGSBASE, RDRAND), virtuelizaciju (AMD-V, VT-x, SME, SEV i da li Neo radi u virtuelnoj mašini), i za svaki sledeći korak *ready* (spremno) ili *not here* (nema) sa rezervom. Ovaj korak samo čita i javlja; ništa se ne uključuje, pa nijedan procesor ovde ne može da padne. Kernel poziv 28 sa `which = 6` (`HW_PROFILE`) daje tekst. Tekst je za sada na engleskom; srpski stiže sa koracima za pun srpski jezik.

Danas Fortress računa decimalne brojeve softverski (Rust cilj `x86_64-unknown-none`); FPU i vektorski registri još nisu uključeni. To je prvo što menja korak 496.

## Tri profila

Profili prate x86-64 nivoe mikroarhitekture oko kojih su se 2020. dogovorili GCC, LLVM i glibc. Svaki profil traži sve iz onog ispod.

| Profil | Nivo | Primeri procesora | FPU i vektorska jedinica | MMU i zaštita (kad postoje) |
| --- | --- | --- | --- | --- |
| **Bazni AMD64** (minimum) | x86-64-v1 | Athlon 64 X2, Core 2, svaki 64-bitni PC | x87, MMX, SSE, SSE2 | NX, globalne stranice, PAT, stranice od 2 MB |
| **Srednji** | x86-64-v2 | Phenom II, Bulldozer, Nehalem do Ivy Bridge | + SSE3, SSSE3, SSE4.1, SSE4.2, POPCNT, CMPXCHG16B | + stranice od 1 GB (AMD od 2007), PCID (Intel od Westmere) |
| **Zen 2 / Intel 10. gen.** (optimalni) | x86-64-v3 | Ryzen 3000, Threadripper 3000 / PRO 3000WX, Core i3/i5/i7/i9 10. gen. | + AVX, AVX2, FMA3, F16C, BMI1, BMI2, LZCNT, MOVBE, XSAVE | + SMEP, SMAP (UMIP na Zen 2 i Ice Lake); PCID i INVPCID samo na Intelu |

Isto kao običan tekst:
- Bazni AMD64 je minimum: x87, MMX, SSE i SSE2 za brojeve; NX, globalne stranice, PAT i stranice od 2 MB za memoriju. Sve u NBPOS-u mora da radi samo sa ovim.
- Srednji dodaje SSE3 do SSE4.2, POPCNT i CMPXCHG16B; često stranice od 1 GB, a na Intelu PCID.
- Zen 2 / Intel 10. gen. dodaje AVX, AVX2, FMA3, F16C, BMI i MOVBE, i SMEP i SMAP. PCID postoji samo na Intelu: Zen 2 ga nema.
- AVX-512 (Ice Lake, mobilna 10. generacija, i Zen 4) se beleži kao dodatak, nikad nije potreban.

## Svaka mogućnost: CPUID, upotreba u NBPOS-u, rezerva

| Mogućnost | CPUID bit | Bazni | Zen 2 | Intel 10. | Upotreba u NBPOS-u | Rezerva |
| --- | --- | --- | --- | --- | --- | --- |
| SSE2 + FXSAVE | 1:EDX 26, 24 | da | da | da | korak 496: hardverski decimalni račun za svaki program | nije potrebna (ima je svaki AMD64) |
| NX (zabrana izvršavanja) | 8000_0001:EDX 20 | skoro svi | da | da | korak 497: podaci i stekovi programa ne mogu da se izvrše kao kod | stranice ostaju izvršne, kao danas |
| Globalne stranice (PGE) | 1:EDX 13 | da | da | da | korak 498: kernel stranice ostaju u TLB-u pri promeni procesa | TLB se prazni i za kernel |
| PCID | 1:ECX 17 | ne | **ne** | da | korak 499: svaki proces čuva svoje TLB unose | ceo TLB se prazni pri promeni |
| INVPCID | 7:EBX 10 | ne | **ne** | da | korak 499: brisanje TLB unosa jednog procesa | ponovno učitavanje CR3 |
| SMEP, SMAP | 7:EBX 7, 20 | ne | da | da | korak 500: kernel nikad slučajno ne izvršava niti dira memoriju programa | samo bitovi stranica čuvaju kernel |
| UMIP | 7:ECX 2 | ne | da | Ice Lake da, Comet Lake ne | korak 500: programi ne mogu da pročitaju adrese GDT/IDT | nema (samo malo očvršćavanje) |
| Stranice od 1 GB | 8000_0001:EDX 26 | ne (Athlon 64) | da | da | korak 501: kernel mapa cele memorije u komadima od 1 GB | stranice od 2 MB, kao danas |
| XSAVE + AVX/AVX2 | 1:ECX 26, 28; 7:EBX 5 | ne | da | da | korak 502: čuvanje 256-bitnih registara po niti; vektorska biblioteka bira AVX2 | SSE2 putanje |
| FMA3 | 1:ECX 12 | ne | da | da | korak 502: jedno zaokruživanje za množenje-sabiranje u grafici i zvuku | množenje pa sabiranje |
| F16C | 1:ECX 29 | ne | da | da | korak 502: slike i AI modeli u polovičnoj preciznosti | softverska konverzija |
| AVX gather | (AVX2) | ne | spor | usporen Downfall ispravkom | ne koristi se: obična čitanja su jednako brza | obična čitanja |
| 3DNow! | 8000_0001:EDX 31 | samo Athlon 64 | **ne** | ne | nikad se ne koristi | nije potrebna |

Isto kao običan tekst:
- Korak 496 uključuje SSE2 za sve (ima ga svaki AMD64), pa hardverski račun zamenjuje softverski.
- Korak 497 uključuje NX kad CPUID kaže da postoji; bez njega stranice ostaju izvršne, kao danas.
- Korak 498 drži kernel stranice u TLB-u preko globalnih stranica.
- Korak 499 koristi PCID i INVPCID na Intel 10. gen.; Zen 2 i stariji zadržavaju pražnjenje celog TLB-a.
- Korak 500 uključuje SMEP, SMAP i UMIP gde postoje.
- Korak 501 mapira memoriju stranicama od 1 GB gde postoje, inače 2 MB, kao danas.
- Korak 502 čuva AVX registre preko XSAVE i pušta vektorsku biblioteku da bira AVX2 i FMA3; stariji procesori dobijaju SSE2 putanje.
- Gather i 3DNow! se ne koriste.

## Sledeći koraci (496 do 503)

| Korak | Šta | Traži | Oko |
| --- | --- | --- | --- |
| 495 | CPUID profili u boot logu, `PROFILE` u Neo DOS-u | ništa | urađeno |
| 496 | SSE2 uključen: CR4.OSFXSR i OSXMMEXCPT, FXSAVE/FXRSTOR po niti (lenjo, samo niti koje su ga koristile), programi prevedeni sa SSE2 | raspoređivač | 0,3 č-m |
| 497 | NX uključen (EFER.NXE, i na svim ostalim procesorima): podaci, stekovi, hipovi i stranice uređaja programa dobijaju bit zabrane izvršavanja **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** | CPUID 8000_0001 | 0,2 č-m |
| 498 | Globalne kernel stranice (CR4.PGE, G bit na kernel unosima) **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** | CPUID 1 | 0,1 č-m |
| 499 | PCID (CR4.PCIDE, ID po adresnom prostoru, promena CR3 bez pražnjenja), INVPCID gde postoji | Intel; na AMD-u Zen 3 ili noviji | 0,4 č-m |
| 500 | SMEP, SMAP (STAC/CLAC oko svakog kopiranja iz programa ili u program) i UMIP **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** | CPUID 7 | 0,4 č-m |
| 501 | Stranice od 1 GB za kernel mapu memorije **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** | CPUID 8000_0001 | 0,1 č-m |
| 502 | XSAVE/XRSTOR sa XCR0 za AVX stanje; `neo-vec`, mala vektorska biblioteka za crtanje, mešanje zvuka i skaliranje, sa SSE2 i AVX2+FMA3 verzijom izabranom na startu | 496 | 0,8 č-m |
| 503 | Profil u About i u Podešavanja › Ovaj računar, i u prepoznavanju nivoa iz [REQUIREMENTS](REQUIREMENTS.sr.md) (koraci 400 do 411); `SETENV SAVE cpu-profile base` nameće niži profil za testove **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** | 495 | 0,2 č-m |

Oko 2,5 č-m za korake 496 do 503. Svaki korak ima CI test u QEMU-u dvaput: sa podrazumevanim procesorom (Bazni) i sa `-cpu max` (sve mogućnosti), pa se testiraju i mogućnost i njena rezerva.

## Šta možemo da očekujemo: brzina i korist

Ovo su procene iz poznatih merenja na drugim sistemima, ne naša merenja. `BENCH` će ih izmeriti kad se koraci uključe.

| Optimizacija | Gde pomaže | Očekivano |
| --- | --- | --- |
| SSE2 umesto softverskog FP (svaki PC) | grafika, zvuk, Kalkulator, skaliranje slika | 5 do 20 puta na samom računu, 2 do 4 puta na celim funkcijama |
| AVX2 + FMA3 (Zen 2 / Intel 10.) | iste funkcije, preko SSE2 | još 1,3 do 2 puta |
| Globalne stranice | promena procesa, poruke između servisa | 5 do 15% na porukama |
| PCID (samo Intel) | isto | još 10 do 30% na porukama, par % ukupno |
| Stranice od 1 GB | kernel mapa memorije | 1 do 3% |
| NX, SMEP, SMAP, UMIP | zaštita od napada i grešaka | bez ubrzanja; SMAP košta 0 do 2% |

Isto kao običan tekst:
- Najveći dobitak je hardverski račun (SSE2), koji ima svaki AMD64 PC, i minimum.
- AVX2 i FMA3 daju još 1,3 do 2 puta samo na Zen 2 i Intel 10. gen., uz SSE2 kao rezervu.
- MMU koraci ubrzavaju poruke i promene procesa u mikrokernelu za 5 do 15%; PCID pomaže samo na Intelu.
- NX, SMEP i SMAP su bezbednost, ne brzina.
- Na celoj radnoj površini u svakodnevnom radu očekujte oko 5 do 15%; grafika i zvuk dobijaju mnogo više.

## Šta je provereno

Vlasnik je poslao četiri screenshot-a odgovora drugog AI-ja kao primere. Oni nisu izvor istine; svaka tvrdnja je proverena pre upotrebe.

| Tvrdnja | Ocena | Izvor |
| --- | --- | --- |
| Zen 2 ima pravi 256-bitni FP i dve FMA jedinice | potvrđeno | AMD Zen 2 (Hot Chips 2019), Chips and Cheese |
| Zen 2 ima AVX2, FMA3, F16C, SMEP, SMAP, stranice od 1 GB | potvrđeno | CPUID zapis Ryzen 5 3600X (test podaci raw-cpuid) |
| Zen 2 ima PCID | **netačno**: Zen 2 nema PCID ni INVPCID; AMD ih je dodao u Zen 3 | isti CPUID zapis |
| Zen 2 je ubrzao AVX2 gather | **sumnjivo**: gather je na Zen 2 i dalje mikrokodiran i spor | uops.info, tabele Agnera Foga |
| Gather na Intel 10. gen. | usporen Downfall (GDS) mikrokod ispravkom, Intel 6. do 11. gen. | Downfall, CVE-2022-40982 |
| x87, 3DNow! i MMX dele registre; FEMMS; AMD je napustio 3DNow! | potvrđeno (Zen nema 3DNow!) | AMD priručnici, Wikipedia |
| Athlon 64 X2 ima SSE3; bazni AMD64 traži samo SSE2 | potvrđeno | AMD64 Architecture Programmer's Manual |
| Windows x64 prenosi decimalne brojeve u XMM; MSVC `long double` je 64-bitni | potvrđeno, ali o Windows-u, ne o NBPOS-u | Microsoft x64 calling convention |
| MSVC pravi FMA samo uz dodatne opcije | delimično: samo o Windows-u; u Rust-u se množenje-sabiranje piše kao `mul_add` | Rust i MSVC dokumentacija |
| NX bit u EFER; promena CR3, PGE, INVLPG | potvrđeno | AMD64 priručnik tom 2, Intel SDM tom 3 |
| TLB shootdown sa "LOCK + INVLPG" | **netačno**: IPI i INVLPG na svakom procesoru; LOCK tu nema ulogu | Intel SDM tom 3 |
| CLFLUSH je potreban za DMA bafere | **netačno na PC-u**: DMA je koherentan sa kešom za običnu memoriju; ograde su važne za write-combining memoriju | Intel SDM, PCIe |
| Hardverske Spectre ispravke uklanjaju usporenje | **preterano** | napomene proizvođača |
| Zen 2 L2 TLB ima 2048 unosa | potvrđeno | AMD Zen 2 vodič za optimizaciju |
| SME/SEV na Zen 2 | SME (Memory Guard) se navodi za Ryzen PRO i Threadripper PRO; SEV samo na EPYC; na vlasnikovom PC-u još nije provereno (`PROFILE` će pokazati) | AMD stranice proizvoda |
| QNX Hypervisor koristi AMD-V | **nije potvrđeno**: QNX dokumentacija kaže samo "x86-64 on x86 hardware" | QNX Hypervisor 8.0 dokumentacija |

Isto kao običan tekst: potvrđeni su Zen 2 vektorska jedinica, AVX2, FMA3, F16C, SMEP, SMAP, stranice od 1 GB, napomene o x87/MMX/3DNow!, SSE3 na Athlon 64 X2 i napomene o NX, CR3, PGE i INVLPG. Netačno je "Zen 2 ima PCID". Sumnjivo ili netačno: brz gather na Zen 2, "LOCK + INVLPG", CLFLUSH za DMA i "bez Spectre usporenja". Nije potvrđeno: AMD-V u QNX Hypervisoru. Napomene o Windows kompajlerima su tačne, ali nisu važne za NBPOS. Zadržano je samo ono što običan PC može da koristi; QNX kontekst je izostavljen.

## Srpski ugao

`PROFILE` i boot redovi dobijaju srpski tekst sa koracima za pun srpski jezik. Galaksija (1983) je decimalne brojeve računala softverski, u svom ROM BASIC-u, baš kao Fortress danas; korak 496 je korak od Galaksijinog računa do FPU-a.

## Inspirisano

- x86-64 nivoi mikroarhitekture v1 do v4 (GCC, LLVM i glibc, 2020).
- `/proc/cpuinfo` i `lscpu` (Linux, 1990-te i 2005); CPU-Z (Windows, 2001).
- CPU i FPU redovi u SysInfo (Amiga, 1990-te): Amiga je posebno pokazivala FPU 68881/68882 i MMU 68030/68040, kao i ova stranica.
- Više verzija funkcije (GCC 4.8, 2013) za izbor SSE2 ili AVX2 na startu.
- Upotreba PCID za Meltdown ispravke (Linux KPTI, 2018).

## Konceptni hardver (odvojeno)

> Konceptni računari Neo 500/2000/4000 su ARM sa FPGA (konceptni hardver, nije potreban); njihov FPU i MMU su opisani u [CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md). ARM profili (Pi 5 i drugi) dolaze kasnije i ostaju netestirani dok se ne javi ARM tester.
