# Production: manual

[Srpski](PRODUCTION.sr.md)

In Neo DOS the same chapter is `MANUAL PRODUCTION`, in the window F2. The lesson is `LEARN PRODUCTION` or Help › Lessons, the short help F1.

## User guide

- Production is the part of Hi Fi Sound Box where you make music. A song has four tracks: drums, bass, melody and chords.
- Opening: Neo menu › Programs › Hi Fi Sound Box › Make music, or PRODUCTION. PRODUCTION DEMO opens a ready čoček in 9/8 to change.
- Notes (1): one bar, called a pattern (A to P). Drums are squares; the other tracks a piano on its side: up is higher, left is earlier. A darker note is louder.
- Change it while it plays: the new is heard within half a second. D makes a copy of the pattern for a variation.
- Song (2): bars from left to right, 64 at most. A click puts the chosen pattern in a bar, again takes it out. At the bottom of a square is the loudness: V changes it, and the line goes from point to point (automation).
- Mixer (3): volume, place left-right, echo and tone of each track; Q mutes it, W plays only it. The window plays in mono; the WAV is stereo.
- Meters: 4/4, 2/4, 3/4, 7/8 (2+2+3), 9/8 (2+2+2+3) and 11/8. A thicker line starts a group. Scales: major, minor, hijaz, gypsy minor and more.
- A song is text (.neosong) in DH0:Music/: Quill opens it too. Without the window: PRODUCTION SET kolo tempo 150, SET kolo master 90, or SET kolo bass pattern A 0:4:40:100 (step:length:key:loudness).
- Out: E, or PRODUCTION EXPORT kolo WAV, STEMS (each track on its own), MIDI or ALL. The WAV is stereo, 24 kHz, 16 bits; longer songs come in parts of 40 seconds, as a file on DH0: holds 4 MB.
- In: a MIDI file (O, or PRODUCTION IMPORT name.mid). The drums, the lowest part as bass, the chords and the melody are found by themselves; notes go to the nearest sixteenth, and it says how many did not fit.
- Not yet: recording, audio clips, plug-ins (LV2, CLAP and VST3 wait for the Linux box) and DAWproject files.

## Keys

- Space plays and stops. In Notes the pattern goes round.
- 1 the notes, 2 the song, 3 the mixer. Tab: the next track.
- Notes: a click or Enter puts a note, again takes it away.
- , and . a note's length, + and - loudness, arrows the scale.
- N and B next and previous pattern (A to P), D copy, X empty.
- Song: Enter puts the pattern in a bar; V its loudness.
- Mixer: volume, left-right, echo, tone; Q mute, W solo.
- I the track's sound. T and Shift+T tempo, M meter, G swing.
- K the root, L the scale (hijaz and more); grey is outside it.
- U undoes (12 steps). S saves, O opens, MIDI too.
- E exports: WAV, every track on its own and MIDI, by the song.
- Esc closes; even what you did not save waits for you.
- The same without a window: PRODUCTION NEW, SET, EXPORT, IMPORT.
- Neo BASIC: PRODUCTION "PLAY cocek".

## Lesson: my first čoček

- 1/5: Type PRODUCTION DEMO and press Space: the čoček's drums go round.
- 2/5: While it plays, click an empty square in the Bell row, then click it again.
- 3/5: Tab twice: the melody. Click a note to take it away, then click the row above.
- 4/5: Press 2 and Space twice: the whole song. In 3 turn the bass down.
- 5/5: S saves, E makes WAV and MIDI. Hi Fi Sound Box plays it from DH0:Music/.

## The song file

A song is plain text, so a script or Quill can write it. A note is step:length:key:loudness; steps are sixteenths from 0, key 60 is C4, for drums it is the row (0 kick to 7 bell).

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

| Command | What it does |
| --- | --- |
| `PRODUCTION NEW kolo 160 7/8 A hijaz` | a new song |
| `PRODUCTION SET kolo bass volume=50 mute` | one change, a line of the file |
| `PRODUCTION SHOW kolo` | the song in short |
| `PRODUCTION EXPORT kolo ALL` | MIDI, WAV and each track on its own |
| `PRODUCTION IMPORT tune.mid` | MIDI into a song, under a free name |
