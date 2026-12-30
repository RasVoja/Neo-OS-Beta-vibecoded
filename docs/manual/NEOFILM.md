# NeoFilm: manual

[Srpski](NEOFILM.sr.md)

NeoFilm is the video program: a small cutting room on the desk. Easy on top: put clips in a row, cut, add a title and music, export. Power underneath: the project is a text file, and the export is MLT XML that Shotcut and `melt` open.

In Neo DOS the same chapter is `MANUAL FILM`. The lesson is `LEARN FILM`, and the short help is F1 in the window or `HELP FILM`.

## User guide

| Task | How |
| --- | --- |
| Open NeoFilm | Neo menu › Programs › Pictures and knowledge › NeoFilm, or `FILM [<name>]` (the project is `DH0:Videos/<name>.neofilm`, `film` when no name is given) |
| Get clips | Put videos (MP4, MOV, MKV, WebM, AVI) in `DH0:Videos/` and music (WAV) in `DH0:Music/`. Make titles with `VIDEO TITLE SLAVA <text>` (they go to `DH0:Videos/titles/`) |
| Put a clip on the timeline | Choose it on the left with the arrows, press Enter. Video goes on V, music on A, a title on T where the playhead is (four seconds) |
| Move on the timeline | Tab, then the left and right arrows (a second; with Shift ten), Home, End; up and down choose the track |
| Cut | S cuts the clip under the playhead in two; Del takes the piece out and the gap closes |
| Undo | Ctrl+U undoes, Ctrl+R redoes (no keys on Z or Y) |
| Play | Space moves the playhead in real time; the viewer shows the clip and the title |
| Make a title | T, then 1 to 6 (Slava, Wedding, Graduation, School show, 1980s news, Yugo VHS), type the text, Tab for Cyrillic, Enter: the title is written to `DH0:Videos/titles/` and goes on T where the playhead is. In Neo DOS: `VIDEO TITLE <kind> [CIR] <text>` |
| Use the mouse | A click on a clip chooses it; a click on a track chooses the track and puts the playhead there; the buttons under the viewer (S cut, Del take out, Space play, T title, G guide, Ctrl+E export) press their key |
| The right-click menu | A right click first chooses the place, as a left click does, then opens the menu for it. On a clip in the bin: To the track, Title…, Guide…, To the timeline, Undo, Redo, Save, Export, The keys, The manual, Close. On the timeline: Cut here, Take out the part, Play / stop, Title…, Music under the voice, Undo, Save, Export, To the bin, The keys, The manual. The Menu key or Shift+F10 opens it too |
| Follow a guide | Press G (or `FILM LEVEL GUIDED`, then the picker opens by itself) and choose 1 *Cut the boring part*, 2 *Add a title* or 3 *Music under speech*. The strip under the viewer says the next step and moves on by itself when the timeline shows it done |
| Music under speech | M lowers the music by 12 dB while the video talks; track A then reads A-. M again brings it back |
| Keep and export | Ctrl+S keeps the project. Ctrl+E also writes `<name>.mlt` for Shotcut and `melt`, with the titles joined in `<name>.ass`, and `<name>.render.sh`, the `melt` line that makes the MP4 on this PC's engine. Esc keeps and closes |

## Reference

| Command or key | What it does |
| --- | --- |
| `FILM [<name>]` | the window with the project `DH0:Videos/<name>.neofilm` |
| `FILM LOOK SIMPLE ON\|OFF` | the dark *Editing Room* look (on, the default) or the desk's colours (step 1093) |
| `FILM LEVEL QUICK\|FULL\|GUIDED` | Quick: one video and one music track; Full: the title track too; Guided: Full with the guide picker (step 1094) |
| `FILM ENGINE [AUTO\|CPU\|GPU]` | the video engine layer by layer: decoding, processing, display, encoding, on the graphics card (Intel oneVPL, AMD VA-API, NVIDIA NVENC) or the processor (FFmpeg, SVT-AV1); CPU keeps it on the processor, AUTO and GPU use the card (step 1097) |
| `MANUAL FILM`, `LEARN FILM`, `HELP FILM` | this chapter, the lesson, the short help |
| Tab, arrows, Home, End | the bin or the timeline; choosing; the playhead |
| Enter, S, Del, Space | put on the track, cut, take out, play |
| G, M | the guide picker, music under speech |
| T, the mouse | a new title on T; a clip or a place on the timeline |
| Ctrl+U, Ctrl+R, Ctrl+S, Ctrl+E, F1, Esc | undo, redo, keep, export, help, keep and close |

## Under the hood

| Part | What it is |
| --- | --- |
| The project | Text, one line a piece: `V <file> <in ms> <out ms>`, `A <file> <in ms> <out ms>`, `T <file> <at ms> <length ms>` |
| The export | MLT XML 7: a producer a piece, the playlists *video* and *music*, a mix of the two, and the titles through the `avfilter.subtitles` filter |
| Lengths | From the file: MP4 and MOV boxes, MKV and WebM elements, the AVI header, the WAV `fmt ` and `data` parts |
| The picture | The Linux box makes it (Shotcut, `melt`); the viewer shows the clip's card, its time and the title |
| Titles | ASS files (1920x1080) with the kind's font, colour and place; Yugo VHS adds *PLAY ▶* in the top left corner; Cyrillic goes through the same Latin to Cyrillic rule as CLIPS (lj, nj, dž one letter), the file name gets `cir-` |
| The guide | Each step is a check on the timeline: more V pieces after S, fewer after Del, a T piece, an A piece, the music lowered, Space pressed |
| The export on the processor | `<name>.render.sh` gives melt `real_time=-<cores - 1>`: all cores but one, so the desk never stutters; `FILM ENGINE` shows the cores and whether AVX2 and AVX-512 are there (SVT-AV1 picks its paths by them) |
| Music under speech | The line `duck on` in the project; in the export a `volume` filter with `gain` 0.25 on the *music* playlist |
| The engine | Chosen from the graphics card on the PCI bus; `<name>.render.sh` runs `melt <name>.mlt -consumer avformat:<name>.mp4 vcodec=<av1_qsv\|av1_vaapi\|av1_nvenc\|libsvtav1> acodec=libopus` |

Inspired by: Premiere Elements' Quick view (Adobe, 2004), Shotcut (Meltytech, 2011), the MLT framework (2004), Scala MM (Amiga, 1990s).
