# Sonic Catcher: manual

[Srpski](CATCHER.sr.md)

In Neo DOS the same chapter is `MANUAL CATCHER`, in the window F2. The lesson is `LEARN CATCHER` or Help › Lessons, the short help F1.

## User guide

- Sonic Catcher is the recording part of Hi Fi Sound Box: a voice, an instrument, a turntable or a tape deck. Opening: Neo menu › Programs › Hi Fi Sound Box › Record sound, or CATCH.
- Privacy: Neo listens only while this window is open or a command records, and keeps only after R. PRIVACY ON forbids it altogether. A recording nobody reads stops by itself after three seconds.
- Inputs: I goes through the microphones and line inputs of the sound card and USB microphones (a webcam's too). Line in (blue) is for a tape deck, a synthesiser and an amplifier; the microphone jack (pink) for a microphone.
- Level: speak as you will in the recording and watch the meters. The loudest place should reach amber; if CLIP lights, lower the gain (-). The gain goes from 1 to 8 times.
- Quality: K changes between 48 kHz stereo (music, 11 MB a minute) and 24 kHz mono (speech, 3 MB a minute), both in 16 bits.
- Long takes: a file on DH0: holds 4 MB, so after 21 seconds of music or 87 of speech the take goes on in name_2, name_3, without a gap. Hi Fi Sound Box plays them in order.
- After recording: Space plays, L makes a louder copy (the first stays), E opens the first 20 seconds in Wave for cutting and effects, B the Hi Fi Sound Box, X deletes (to the Bin; RESTORE brings it back).
- Without the window: CATCH LIST, CATCH FROM 2, CATCH TEST 5, CATCH TO interview 60, CATCH WAIT ON (a take begins with the first sound). The same from Neo BASIC: CATCH "TO interview 60".
- Not yet: several tracks at once, recording along with a song, choosing the best parts, and takes as tracks in Production.

## Keys

- The window listens to show the level. Only R keeps the sound.
- R starts and ends a take; Space plays the chosen one.
- I chooses the input (microphone, line, USB), K the quality:
- 48 kHz stereo for music, 24 kHz mono for speech.
- + and - the gain. The loudest should be amber, not red.
- CLIP lights when the sound was cut: lower the gain.
- W: the take begins by itself, with the first sound.
- L makes a louder copy, E opens the take in Wave.
- X deletes the take; it goes to the Bin, RESTORE brings it back.
- Esc closes and stops listening. The same: CATCH TO name 10.
- F2: the manual. Any key closes the help.

## Lesson: my first recording

- 1/5: Plug in a microphone and type CATCH. Talk: the green meters jump.
- 2/5: If they stand still, press I for another input. If they are low, press + twice.
- 3/5: Press R, say the day and your name, then R again.
- 4/5: Space: you hear the take. L makes a louder copy, the first stays.
- 5/5: E opens the take in Wave to cut the silence; Esc closes and stops listening.

## Commands

| Command | What it does |
| --- | --- |
| `CATCH LIST`, `CATCH FROM 2` | the inputs, and which one to use |
| `CATCH TEST 5` | listens for 5 seconds and shows the level; keeps nothing |
| `CATCH TO interview 60` | a minute into DH0:Music/interview.wav |
| `CATCH QUALITY VOICE`, `CATCH QUALITY MUSIC` | 24 kHz mono, 48 kHz stereo |
| `CATCH GAIN 4` | four times louder (1 to 8) |
| `CATCH WAIT ON` | a take begins with the first sound |
