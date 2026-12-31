# Hi Fi Sound Box (was Gramophone): manual

[Srpski](GRAMOPHONE.sr.md)

*Since 30 December 2026 the program is called **Hi Fi Sound Box** (the owner's choice); its recording part, when it comes, is **Sonic Catcher**. `SOUNDBOX` opens it; `GRAMOPHONE` and `GRAMOFON` still work. The turntable stays as the skin of the Roots look; the other looks get the Hi-Fi line. Keys O (folder) and V (visualiser) are new.*

Gramophone is Neo's music program. Its first mode, Disc, is the CD player on the desk: a spinning disc, the list of tracks and big buttons. Easy on top: put music in a folder, open Gramophone, press Enter. Power underneath: any WAV is mixed to the sound card's rate, the place is kept in a plain setting, and the skins follow the looks.

In Neo DOS the same chapter is `MANUAL GRAMOPHONE`. The lesson is `LEARN GRAMOPHONE`, and the short help is F1 in the window or `HELP GRAMOPHONE`.

## User guide

| Task | How |
| --- | --- |
| Open Gramophone | Neo menu › Programs › Gramophone › *Gramophone · Disc (window)*, or `GRAMOPHONE [<folder>]` (SR `GRAMOFON`). Without a folder it takes the folder where you stopped, else `DH0:Music/` |
| Get music | Put WAV files in `DH0:Music/` (or any folder, such as one on a stick: `GRAMOPHONE USB0:Music/`). `SAMPLES MAKE` makes twelve short sounds in `DH0:samples/` to try with |
| Play | Up and down choose a track, Enter plays it. The disc turns and shows the track's number; the bar below shows the time, the flip cards the minutes and seconds, the VU needle how loud it is |
| Pause and go on | Space; Space again goes on from the same second |
| Next and previous | N and P; after the last track the disc stops |
| Move in a track | Left and right: 5 seconds back and forward |
| Stop | S |
| Use the mouse | A click on a track chooses it; the buttons (P prev, Space, N next, S stop, Enter play) press their key |
| The right-click menu | A right click on a track chooses it and opens the menu: Play the chosen one, Pause or Go on, Next, Previous, Stop, 5 seconds forward, The keys (F1), The manual (F2). The Menu key or Shift+F10 opens it too; the arrows and Enter pick, Esc closes |
| Close and come back | Esc keeps the folder, the track and the second, and closes. Next time Enter goes on from there: good for audio books and long mixes |
| Listen to the radio | The R key, Programs › Hi Fi Sound Box › *Radio · Serbian stations*, or `RADIO`. The first time Neo asks the open directory radio-browser.info for Serbian stations. Enter plays; the song's name is below and on the Bar. R again: a new list |
| Find other stations | `RADIO LIST bih` (a country), `RADIO GENRE jazz`, `RADIO FIND beograd`; then `RADIO PLAY 1` |
| Add your own station | `RADIO ADD http://… My station`; it stands first |
| Change the colours | `GRAMOPHONE SKIN PLATINUM`, `CDTV`, `CD32`, `3DO` or `WOOD` |

## Reference

| Command or key | What it does |
| --- | --- |
| `GRAMOPHONE [<folder>]` | the Disc window with the WAV files of the folder, by name |
| `GRAMOPHONE SKIN <name>` | the skin (look, wood, platinum, cdtv, cd32, 3do) |
| `RADIO` | the radio in the same window |
| `RADIO LIST [<country>]`, `FIND <word>`, `GENRE <kind>` | a new list of stations, 30 at most |
| `RADIO STATIONS`, `RADIO PLAY <number, words or http://…>`, `RADIO ADD http://… <name>` | the list, playing, a station of your own |
| R | the radio; in the radio, a new list |
| `GRAMOPHONE HELP` | one line on the command |
| `MANUAL GRAMOPHONE`, `LEARN GRAMOPHONE`, `HELP GRAMOPHONE` | this chapter, the lesson, the short help |
| Up, down, Enter | choose, play |
| Space, N, P, S | pause and go on, next, previous, stop |
| Left, right | 5 seconds back, forward |
| F1, F2, Esc | help, this manual in the window, keep the place and close |

## Under the hood

| Part | What it is |
| --- | --- |
| The tracks | The folder's `.wav` files (not those in folders under it), sorted by name, up to 40; the length comes from the WAV `fmt ` and `data` parts |
| The sound | neo-wave.library reads 8, 16, 24 or 32 bit PCM at any rate, mono or stereo, and mixes it to 24 kHz mono for the sound card; a quarter second at a time, kept at most 0.6 s ahead of the clock, so a pause stops it at once |
| No sound card | The clock still runs and the window says *no sound card: the time runs, no sound* |
| The place | `ENVARC:gramplace`, as `folder\|track\|milliseconds`; `TYPE ENVARC:gramplace` shows it |
| The skins | Kept in `ENVARC:gramskin` by `GRAMOPHONE SKIN`; *look* takes the Platinum colours |
| The radio | MP3 over http, with the song titles stations send (ICY); lists are plain M3U files in `DH0:radio/` (`mine.m3u`, `found.m3u`); `SETENV SAVE radioserver <name>` takes another directory. Neo sends the directory the country or the word you look for, nothing else. https and AAC stations are refused with a reason; nothing is recorded |
| Not yet | FLAC, Ogg and a real CD drive (they come with the Linux box and the disc driver), https and AAC radio, the production rooms |

Inspired by: the 3DO CD Player (The 3DO Company, 1993), the CDTV player (Commodore, 1991), the CD32 player (Commodore, 1993), Winamp (Nullsoft, 1997).
