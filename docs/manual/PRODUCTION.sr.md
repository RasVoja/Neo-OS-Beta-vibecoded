# Produkcija: priručnik

[English](PRODUCTION.md)

U Neo DOS-u isto poglavlje je `PRIRUCNIK PRODUKCIJA`, u prozoru F2. Lekcija je `UCI PRODUKCIJA` ili Pomoć › Lekcije, kratka pomoć F1.

## Vodič za korisnika

- Produkcija je deo Hi Fi Sound Box-a u kom praviš muziku. Pesma ima četiri trake: bubnjevi, bas, melodija i akordi.
- Otvaranje: Neo meni › Programi › Hi Fi Sound Box › Napravi muziku, ili PRODUKCIJA. PRODUKCIJA DEMO otvara gotov čoček u 9/8 da ga menjaš.
- Note (1): jedan takt, zove se patern (A do P). Bubnjevi su kvadratići; ostale trake su klavir na boku: gore je više, levo je ranije. Tamnija nota je jača.
- Dok svira, menjaj: novo se čuje posle pola sekunde. D pravi kopiju paterna za varijaciju.
- Pesma (2): taktovi sleva nadesno, najviše 64. Klik stavlja izabrani patern u takt, opet ga skida. Pri dnu polja je jačina: V je menja, a linija ide od tačke do tačke (automatizacija).
- Mikser (3): jačina, mesto levo-desno, odjek i ton svake trake; Q je utiša, W pušta samo nju. Prozor svira mono; WAV je stereo.
- Taktovi: 4/4, 2/4, 3/4, 7/8 (2+2+3), 9/8 (2+2+2+3) i 11/8. Deblja linija je početak grupe. Lestvice: dur, mol, hidžaz, ciganski mol i druge.
- Pesma je tekst (.neosong) u DH0:Music/: može i u Peru. Bez prozora: PRODUKCIJA SET kolo tempo 150, SET kolo master 90, ili SET kolo bass pattern A 0:4:40:100 (korak:dužina:ton:jačina).
- Napolje: E, ili PRODUKCIJA EXPORT kolo WAV, STEMS (svaka traka posebno), MIDI ili ALL. WAV je stereo, 24 kHz, 16 bita; duže pesme su u delovima od 40 sekundi, jer fajl na DH0: ima najviše 4 MB.
- Unutra: MIDI fajl (O, ili PRODUKCIJA IMPORT ime.mid). Bubnjevi, najniži deo kao bas, akordi i melodija se nađu sami; note idu na najbližu šesnaestinu, a koliko ih nije stalo piše.
- Još nema: snimanja, audio klipova, dodataka (LV2, CLAP, VST3 čekaju Linux kutiju) i DAWproject fajlova.

## Tasteri

- Razmak pušta i staje. U Notama se patern vrti u krug.
- 1 note, 2 pesma, 3 mikser. Tab: sledeća traka.
- Note: klik ili Enter stavlja notu, opet je skida.
- , i . dužina note, + i - jačina, strelice idu po lestvici.
- N i B sledeći i prethodni patern (A do P), D kopija, X prazan.
- Pesma: Enter stavlja patern u takt; V jačina od takta.
- Mikser: jačina, levo-desno, odjek, ton; Q tiho, W samo ona.
- I zvuk trake. T i Shift+T tempo, M takt, G sving.
- K osnovni ton, L lestvica (hidžaz i druge); siva polja su van nje.
- U poništava (12 koraka). S čuva, O otvara i MIDI.
- E izvozi: WAV, svaku traku posebno i MIDI, pored pesme.
- Esc zatvara; i nesačuvano te čeka sledeći put.
- Isto bez prozora: PRODUKCIJA NEW, SET, EXPORT, IMPORT.
- Neo BASIC: PRODUCTION "PLAY cocek".

## Lekcija: moj prvi čoček

- 1/5: Otkucaj PRODUKCIJA DEMO i pritisni Razmak: bubnjevi čočeka idu u krug.
- 2/5: Dok svira, klikni prazan kvadratić u redu Zvono, pa ga klikni opet.
- 3/5: Tab dvaput: melodija. Klikni jednu notu da nestane, pa klikni red iznad.
- 4/5: Pritisni 2 i Razmak dvaput: cela pesma. U 3 povuci basu jačinu dole.
- 5/5: S čuva, E pravi WAV i MIDI. Hi Fi Sound Box ga pušta iz DH0:Music/.

## Fajl pesme

Pesma je običan tekst, pa može i iz skripte ili Pera. Nota je korak:dužina:ton:jačina; koraci su šesnaestine od 0, ton 60 je C4, kod bubnjeva je to red (0 bas bubanj do 7 zvono).

```
neosong 1
tempo 140
meter 9/8
key D hijaz
swing 0
master 80

track drums ritam8 volume=80 pan=0 echo=0 tone=100
pattern A 0:1:0:120 4:1:1:100
order AAAB
points 0=40 6=100
```

| Komanda | Šta radi |
| --- | --- |
| `PRODUCTION NEW kolo 160 7/8 A hijaz` | nova pesma |
| `PRODUCTION SET kolo bass volume=50 mute` | jedna izmena, red iz fajla |
| `PRODUCTION SHOW kolo` | pesma ukratko |
| `PRODUCTION EXPORT kolo ALL` | MIDI, WAV i svaka traka posebno |
| `PRODUCTION IMPORT tune.mid` | MIDI u pesmu, pod slobodnim imenom |
