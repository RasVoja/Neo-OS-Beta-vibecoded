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
| Keep and export | Ctrl+S keeps the project. Ctrl+E also writes `<name>.mlt` for Shotcut and `melt`, with the titles joined in `<name>.ass`. Esc keeps and closes |

## Reference

| Command or key | What it does |
| --- | --- |
| `FILM [<name>]` | the window with the project `DH0:Videos/<name>.neofilm` |
| `FILM LOOK SIMPLE ON\|OFF` | the dark *Editing Room* look (on, the default) or the desk's colours (step 1093) |
| `FILM LEVEL QUICK\|FULL` | Quick: one video and one music track; Full: the title track too |
| `MANUAL FILM`, `LEARN FILM`, `HELP FILM` | this chapter, the lesson, the short help |
| Tab, arrows, Home, End | the bin or the timeline; choosing; the playhead |
| Enter, S, Del, Space | put on the track, cut, take out, play |
| Ctrl+U, Ctrl+R, Ctrl+S, Ctrl+E, F1, Esc | undo, redo, keep, export, help, keep and close |

## Under the hood

| Part | What it is |
| --- | --- |
| The project | Text, one line a piece: `V <file> <in ms> <out ms>`, `A <file> <in ms> <out ms>`, `T <file> <at ms> <length ms>` |
| The export | MLT XML 7: a producer a piece, the playlists *video* and *music*, a mix of the two, and the titles through the `avfilter.subtitles` filter |
| Lengths | From the file: MP4 and MOV boxes, MKV and WebM elements, the AVI header, the WAV `fmt ` and `data` parts |
| The picture | Comes with the video engine (step 1097); until then the viewer shows the clip's card, its time and the title |

Inspired by: Premiere Elements' Quick view (Adobe, 2004), Shotcut (Meltytech, 2011), the MLT framework (2004), Scala MM (Amiga, 1990s).
