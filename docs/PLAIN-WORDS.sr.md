# Obične reči u svakoj poruci (korak 1227, prvi deo)

Svaki tekst koji čovek čita u Neu (Neo DOS, radna površina, Dijanin
oblačić, programi) kaže **šta se desilo** i **šta dalje**, rečima koje svi
znaju. *Lako na vrhu, snaga ispod*: kod i tehnički detalji idu korak
dublje (STASAD, BUGREPORT, serijski zapis), nikad prvi.

| Umesto | Piši |
|---|---|
| `ENOENT`, *file not found (errno 2)* | *Nema tog fajla. DIR pokazuje šta je tu.* |
| *invalid handle* | *Fajl je zatvoren pre čitanja. Probaj opet.* |
| *segfault*, *null pointer* | *Program je stao. Tvoji fajlovi su na sigurnom. STASAD kaže šta dalje.* |
| *stack trace* | *izveštaj za programere (BUGREPORT)* |
| *syscall failed* | *Sistem je rekao ne. LEVEL pokazuje šta ovaj program sme.* |

Pravila:

1. Jedna rečenica za ono što se desilo, jedna za sledeći korak.
2. Naredba koju čovek može da otkuca piše se velikim slovima (DIR, STASAD).
3. Srpski i engleski kažu isto; bez žargona ni u jednom.
4. Brojevi i kodovi idu posle reči, u zagradi, ili korak dublje.

`scripts/check-plain-words.sh` radi u CI-ju (posao *format*) i pada kad
tekst pod navodnicima u `user/neodos` ili `user/display` sadrži neku od
navedenih programerskih reči.

Inspirisano: Apple Human Interface Guidelines o upozorenjima (1987),
GOV.UK vodič za poruke o greškama (2012).
