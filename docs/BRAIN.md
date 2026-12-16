# The Brain: learns with you, not for you

**English** · [Srpski](BRAIN.sr.md) · Plan, 16 December 2026 · **[lite]** memory in 1.1, speech in 1.2

> ***Learns with you, not for you.***

The **Brain** is the part of Neo Boing Platinum OS that remembers and connects: your projects, people, files, habits and what you already know. It runs entirely on your own computer, with no account and no cloud. It is **not a chatbot** and it is **not a model from a company's cloud**: no such model is built into NBPOS, by rule. When you want free conversation and voice, the Brain speaks through the **Neo Assistant** (*Ask Neo*), an open model on your own computer, off until you turn it on (version 1.2, steps 668 to 672, [FEATURES.md](FEATURES.md) section 3d).

Status: a plan. Nothing is coded yet; the exact steps are being decided and will be written into [ROADMAP-1.0.md](ROADMAP-1.0.md) once agreed.

## Two layers

| Layer | What it does | Needs an AI model | Version |
| --- | --- | --- | --- |
| **Memory** | A graph of facts and links: projects, people, files, habits (when you work, which programs you use together), your words and your level in each subject | No, runs on every PC | 1.1 |
| **Rules** | "When you do X, offer Y", once and quietly; suggestions from habits; it never starts anything by itself | No | 1.1 |
| **Speech** | Understands free text and voice and writes explanations | Yes, only the Neo Assistant on your computer, off by default | 1.2 |

## What you get

- **"Neo, do …"**: Serbian and English sentences such as *Neo, make an expenses table*. The Brain always shows the **plan** first and waits for your confirmation. Neo DOS twin: `NEO DO "…"`, `NEO PLAN "…"`.
- **Show me how**: menus and buttons light up step by step, down to the click, and you click. Or *Do it with me* (one step at a time), or *Do it* after one confirmation.
- **Works with your programs**: through program ports (the ARexx model), the Neo Plumber and DreamCatcher boards; the result comes back as a node on the board, with a *made from* link ([DREAMCATCHER.md](DREAMCATCHER.md)).
- **What I know about you**: a Settings page where you see, edit and delete everything the Brain remembers, with **Forget this** on every item. Neo DOS: `BRAIN SHOW`, `BRAIN FORGET`.
- **Your Brain is yours**: an encrypted file you can carry to another Neo computer; the key stays with you. Every profile (child, regular, professional) has its own Brain.
- **Dijana is the face**: a speech bubble, a sound, a look. Always clearly a program, never fake feelings.

## Against brain rot

| Rule | How it works |
| --- | --- |
| **You first** | In learning tasks the Brain first asks what you would try |
| **Help ladder** | Hint › Explanation › Example › Solution, one button at a time; never straight to the answer |
| **Reinforce** | What you learned comes back after 1, 3 and 7 days as a short question, only if you want it |
| **No addiction** | No streaks, no points, no notifications that pull you back; a daily limit if you want one |
| **By level** | A child gets hints; a regular user up to examples; a professional everything, including *Do it* |
| **Smart, not autonomous** | At most one quiet suggestion per hour per program, never a pop-up, never sends anything off the computer by itself; every change goes to the Caretaker log and can be undone |

The model is a good chess coach, not an oracle: it plays at your level, shows afterwards where you went wrong and why, and offers a better line, but it does not play for you.

## Mottos

| Motto | Where |
| --- | --- |
| **Learns with you, not for you.** | The Brain's own line, in About, Settings and the promo |
| **An OS with a human face.** | The vision of the whole system |
| **Grows with you. Made to measure.** | Adding and removing features, profiles by age and level |

## Serbian angle

- The Brain speaks Serbian, in Latin and Cyrillic, and remembers which script you use.
- **Tesla mode**: "see the machine before you build it", a first look at objects in space in the map view.
- Serbian Orthodox and state holidays in the calendar; Neo School examples from the Serbian curriculum.

## Inspired by

| Source | Platform | Year |
| --- | --- | --- |
| ARexx (programs talking to each other) | Amiga | 1987 |
| Apple Guide coach marks (*Show me*) | Mac OS 7.5 | 1994 |
| TheBrain (PersonalBrain), map of linked thoughts | Windows | 1998 |
| Leitner box (spaced review) | paper flash cards | 1972 |
| SuperMemo | DOS, Windows | 1987 |
| Plan 9 plumber | Plan 9 | 1992 |
| A good chess coach | everywhere | always |

## Where it lives in the system

- **Start menu**: Neo menu › Brain › *What I know about you*. **Pull-down menu**: every program, Help › *Show me how*.
- **Logical names**: `BRAIN:` (on `ENVARC:brain/`), library `neo-brain.library` in `LIBS:` (Amiga model, [AMIGA.md](AMIGA.md)).

See also: [DREAMCATCHER.md](DREAMCATCHER.md) · [LEARNING.md](LEARNING.md) · [KIDS.md](KIDS.md) · [FEATURES.md](FEATURES.md)
