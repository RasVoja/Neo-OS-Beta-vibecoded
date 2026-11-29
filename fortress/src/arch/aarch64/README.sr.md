# ARM / aarch64 — NETESTIRANO, NEISPRAVLJENO

[English](README.md)

Projekat nema ARM mašinu za testiranje (nema Raspberry Pi 5 niti drugu ARM
mašinu). Ovaj deo Tvrđave radi samo u QEMU-u (`virt`, u CI-ju kroz
`scripts/test-boot-aarch64.sh`); **nije testiran na pravom ARM hardveru**. Sve
što je urađeno za aarch64 važi kao netestirano na hardveru dok neki tester ne
javi drugačije.

**Poznat problem (nije ispravljen):** viđen je povremeni pad pri pokretanju:
izuzetak procesora „unknown instruction (synchronous) from EL1“, zatim data
abort-i, i red „Wrote 23 bytes to s/startup-sequence“ se nikad ne pojavi. Nije
ponovljen i nije ispravljen. (Test pokretanja i namerno izaziva „unknown
instruction“, u svom testu pada; problem je kad se pojavi gde ne treba.)

**Ako testiraš na Raspberry Pi 5 ili bilo kojoj ARM mašini, molim te prijavi
rezultate kao Issue** (može šablon *Real PC report*, vidi
[docs/REAL-PC-TEST.sr.md](../../../../docs/REAL-PC-TEST.sr.md)): ploča, firmver,
šta si video na ekranu ili serijskom portu, i fotografija ako stane.
