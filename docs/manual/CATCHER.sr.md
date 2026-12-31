# Sonic Catcher: priručnik

[English](CATCHER.md)

U Neo DOS-u je isto poglavlje `PRIRUCNIK CATCHER`, u prozoru F2. Lekcija je `UCI CATCHER` ili Pomoć › Lekcije, kratka pomoć F1.

## Vodič za korisnika

- Sonic Catcher je deo Hi Fi Sound Box-a za snimanje: glas, instrument, gramofon ili kasetofon. Otvaranje: Neo meni › Programi › Hi Fi Sound Box › Snimi zvuk, ili UHVATI.
- Privatnost: Neo sluša samo dok je ovaj prozor otvoren ili dok komanda snima, a čuva tek posle R. PRIVACY ON to sasvim zabranjuje. Snimanje koje niko ne čita samo se gasi posle tri sekunde.
- Ulazi: I ide redom kroz mikrofone i linijske ulaze zvučne karte i USB mikrofone (i mikrofon veb kamere). Linijski (plavi) je za kasetofon, sintisajzer i pojačalo; mikrofon (roze) za mikrofon.
- Jačina: govori kao što ćeš snimati i gledaj merače. Najglasnije mesto neka dođe do žutog; ako PREK zasvetli, smanji pojačanje (-). Pojačanje ide od 1 do 8 puta.
- Kvalitet: K menja 48 kHz stereo (muzika, 11 MB u minutu) i 24 kHz mono (govor, 3 MB u minutu), sve u 16 bita.
- Dugi snimci: fajl na DH0: ima najviše 4 MB, pa se posle 21 sekunde muzike ili 87 sekundi govora nastavlja u ime_2, ime_3, bez rupe. Hi Fi Sound Box ih pušta redom.
- Posle snimanja: Razmak pušta, L pravi glasniju kopiju (original ostaje), E otvara prvih 20 sekundi u Talasu za sečenje i efekte, B otvara Hi Fi Sound Box, X briše (u Kantu; RESTORE vraća).
- Bez prozora: UHVATI SPISAK, UHVATI SA 2, UHVATI PROBA 5, UHVATI U intervju 60, UHVATI CEKAJ DA (snimak počinje od prvog zvuka). Isto iz Neo BASIC-a: CATCH "TO intervju 60".
- Još nema: više traka odjednom, snimanja uz pesmu, biranja najboljih delova i traka u Produkciji.

## Tasteri

- Prozor sluša da bi video jačinu. Čuva se tek kad pritisneš R.
- R počinje i završava snimak; Razmak pušta izabrani.
- I bira ulaz (mikrofon, linijski, USB), K kvalitet:
- 48 kHz stereo za muziku, 24 kHz mono za govor.
- + i - pojačanje. Najglasnije neka bude žuto, ne crveno.
- PREK svetli kad je zvuk presečen: smanji pojačanje.
- W: snimak počinje sam, od prvog zvuka.
- L pravi glasniju kopiju, E otvara snimak u Talasu.
- X briše snimak; ide u Kantu, RESTORE ga vraća.
- Esc zatvara i prestaje da sluša. Isto: UHVATI U ime 10.
- F2: priručnik. Bilo koji taster zatvara pomoć.

## Lekcija: moj prvi snimak

- 1/5: Priključi mikrofon i otkucaj UHVATI. Pričaj: zeleni merači skaču.
- 2/5: Ako stoje, pritisni I za drugi ulaz. Ako su niski, pritisni + dvaput.
- 3/5: Pritisni R, reci dan i svoje ime, pa opet R.
- 4/5: Razmak: čuješ snimak. L pravi glasniju kopiju, original ostaje.
- 5/5: E otvara snimak u Talasu da odsečeš tišinu; Esc zatvara i prestaje da sluša.

## Komande

| Komanda | Šta radi |
| --- | --- |
| `UHVATI SPISAK`, `UHVATI SA 2` | ulazi, i koji se koristi |
| `UHVATI PROBA 5` | sluša 5 sekundi i pokazuje jačinu; ništa ne čuva |
| `UHVATI U intervju 60` | minut u DH0:Music/intervju.wav |
| `UHVATI KVALITET GLAS`, `UHVATI KVALITET MUZIKA` | 24 kHz mono, 48 kHz stereo |
| `UHVATI POJACANJE 4` | četiri puta jače (1 do 8) |
| `UHVATI CEKAJ DA` | snimak počinje od prvog zvuka |
