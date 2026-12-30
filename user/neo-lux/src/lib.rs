//! neo-lux.library (alias rexxsyslib.library): the actions programs
//! declare, called the same way from Neo DOS, guides, Neo BASIC and Task
//! (step 864, docs/WIZARDS.md).
//!
//! A program says what it can do: the action's name, its parameters, a
//! sentence in Serbian and English, and how it is done today (a Neo DOS
//! command with `{1}`, `{2}` for the parameters). `LUX <program> <action>
//! ...` in Neo DOS, `DO LUX ...` in a guide and `LUX` in Neo BASIC all
//! reach the same action. When the Lux message ports (step 239) are
//! written, an action goes to the program's port instead of a command; the
//! callers do not change.
//!
//! Library-shaped (option C): a static crate now, `LIBS:neo-lux.library`
//! after Genode.
//!
//! Inspired by: ARexx ports (William Hawes, Amiga, 1987), AppleScript
//! dictionaries (Apple, 1993), App Intents (Apple, iOS 16, 2022).

#![no_std]

pub const NAME: &str = "neo-lux.library";
pub const ALIAS: &str = "rexxsyslib.library";
pub const VERSION: &str = "0.1";

/// One action a program declares.
#[derive(Clone, Copy, Debug)]
pub struct Action {
    pub program: &'static str,
    pub name: &'static str,
    /// The parameters, as a neo-dos.library template.
    pub params: &'static str,
    pub sr: &'static str,
    pub en: &'static str,
    /// How it is done now: a Neo DOS command, `{1}` the first parameter.
    pub command: &'static str,
}

const fn a(
    program: &'static str,
    name: &'static str,
    params: &'static str,
    sr: &'static str,
    en: &'static str,
    command: &'static str,
) -> Action {
    Action { program, name, params, sr, en, command }
}

/// The actions Neo's programs declare today.
pub const ACTIONS: [Action; 14] = [
    a("desk", "look", "LOOK/A", "Menja izgled radnog stola", "Changes the desk's look", "SETENV SAVE look {1}"),
    a("desk", "effects", "PROFILE/A", "Efekti: off, calm, full", "Effects: off, calm, full", "EFFECTS {1}"),
    a("desk", "goodbye", "ON|OFF/A", "Ekrani za rastanak", "Goodbye screens", "GOODBYE {1}"),
    a(
        "desk",
        "language",
        "LANG/A",
        "Jezik sistema: sr, cyr, en",
        "The system's language: sr, cyr, en",
        "SETENV SAVE lang {1}",
    ),
    a(
        "desk",
        "keyboard",
        "LAYOUT/A",
        "Raspored tastature: sr, cyr, us",
        "Keyboard layout: sr, cyr, us",
        "SETENV SAVE kbd {1}",
    ),
    a("sound", "test", "", "Pusti zvonce", "Plays the chime", "SOUND TEST"),
    a(
        "sound",
        "profile",
        "PROFILE/A",
        "Profil zvuka: everyday, studio",
        "Sound profile: everyday, studio",
        "SOUND {1}",
    ),
    a("sound", "cards", "", "Zvučne karte", "The sound cards", "SOUND CARDS"),
    a("guide", "run", "NAME/A", "Pušta vodič", "Runs a guide", "WIZARD {1}"),
    a("guide", "undo", "", "Vraća poslednji vodič", "Takes the last guide back", "WIZARD UNDO"),
    a("hw", "list", "", "Uređaji ovog računara", "This computer's devices", "HW"),
    a("caretaker", "show", "", "Domar: procesi i temperatura", "Caretaker: tasks and temperature", "CARETAKER"),
    a("state", "save", "", "Snima stanje sistema", "Saves the system's state", "STATE SAVE"),
    a("tester", "tasks", "", "Zadaci testera", "The tester's tasks", "TESTER TASKS"),
];

/// The programs that declare actions, each once.
pub fn programs() -> impl Iterator<Item = &'static str> {
    ACTIONS
        .iter()
        .enumerate()
        .filter(|(i, x)| !ACTIONS[..*i].iter().any(|y| y.program == x.program))
        .map(|(_, x)| x.program)
}

/// Finds an action.
pub fn find(program: &str, name: &str) -> Option<&'static Action> {
    ACTIONS.iter().find(|x| x.program.eq_ignore_ascii_case(program) && x.name.eq_ignore_ascii_case(name))
}

/// Why an action call cannot be built.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Problem {
    /// The action needs a parameter that was not given.
    Missing,
    TooLong,
}

/// The command for an action with its words (`{1}`, `{2}` filled);
/// returns the bytes written into `out`.
pub fn command(action: &Action, words: &str, out: &mut [u8]) -> Result<usize, Problem> {
    let needed = action.params.split(',').filter(|p| p.contains("/A")).count();
    let given = words.split_whitespace().count();
    if given < needed {
        return Err(Problem::Missing);
    }
    let mut n = 0;
    let mut rest = action.command;
    while let Some(i) = rest.find('{') {
        n = put(out, n, &rest[..i])?;
        let after = &rest[i + 1..];
        let close = after.find('}').unwrap_or(after.len());
        let k: usize = after[..close].parse().unwrap_or(0);
        n = put(out, n, words.split_whitespace().nth(k.wrapping_sub(1)).unwrap_or(""))?;
        rest = after.get(close + 1..).unwrap_or("");
    }
    put(out, n, rest)
}

fn put(out: &mut [u8], n: usize, s: &str) -> Result<usize, Problem> {
    if n + s.len() > out.len() {
        return Err(Problem::TooLong);
    }
    out[n..n + s.len()].copy_from_slice(s.as_bytes());
    Ok(n + s.len())
}
