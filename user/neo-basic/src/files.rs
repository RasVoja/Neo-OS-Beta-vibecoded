//! Step 260, the rest (B19 to B27): file facts, `GET`/`PUT`, default
//! folders, wildcard care, the copy family and the network words, after
//! Toolkit II (QJump, 1986 on).

use super::*;

/// How many files one wildcard command takes at most.
const MATCHES: usize = 32;

/// `*` and `?` as in Neo DOS DIR, and the Amiga's `#?` for `*`; capitals
/// do not matter.
pub(crate) fn wild(p: &[u8], n: &[u8]) -> bool {
    if p.len() >= 2 && p[0] == b'#' && p[1] == b'?' {
        return wild_star(&p[2..], n);
    }
    match p.first() {
        None => n.is_empty(),
        Some(b'*') => wild_star(&p[1..], n),
        Some(b'?') => !n.is_empty() && wild(&p[1..], &n[1..]),
        Some(c) => !n.is_empty() && c.eq_ignore_ascii_case(&n[0]) && wild(&p[1..], &n[1..]),
    }
}

fn wild_star(rest: &[u8], n: &[u8]) -> bool {
    (0..=n.len()).any(|i| wild(rest, &n[i..]))
}

fn text(s: &[u8]) -> Text {
    let mut t = Text::new();
    t.push(s);
    t
}

/// "RAM:docs/a.txt" as ("RAM:", "docs/a.txt"); a name without a volume
/// is on the current one ("").
fn split_volume(path: &str) -> (&str, &str) {
    match path.find(':') {
        Some(i) => (&path[..=i], &path[i + 1..]),
        None => ("", path),
    }
}

impl<'p> Basic<'p> {
    /// A name as Neo DOS should see it: an `NFS_USE` name changed to its
    /// place, a name with a volume as it is, any other name in the
    /// `DATA_USE` folder (B23, B27).
    pub(crate) fn full(&self, name: Text) -> Text {
        let n = name.as_str();
        let (alias, place) = (self.alias.0.as_str(), self.alias.1.as_str());
        if let Some((vol, rest)) = n.split_once(':') {
            if !alias.is_empty() && vol.eq_ignore_ascii_case(alias) {
                let mut t = text(place.as_bytes());
                t.push(rest.as_bytes());
                return t;
            }
            return name;
        }
        let mut t = self.dirs[0];
        t.push(n.as_bytes());
        t
    }

    /// Step 260: the file care statements, or None when the statement is
    /// none of them. Before `files`, whose OPEN would take OPEN_DIR.
    #[inline(never)]
    pub(crate) fn file_care(&mut self, host: &mut dyn Host, p: usize, end: usize) -> Option<R<usize>> {
        if let Some(q) = self.kw(p, end, "OPEN_DIR") {
            return Some(self.open_dir(host, q, end));
        }
        if let Some(q) = self.kw(p, end, "FLUSH") {
            // Every write reaches the disk at once: nothing waits.
            let w = self.ws(q, end);
            if w < end && self.src[w] == b'#' {
                return Some(self.channel(host, w, end).map(|(_, q)| q));
            }
            return Some(Ok(q));
        }
        if let Some(q) = self.kw(p, end, "PUT") {
            return Some(self.put_values(host, q, end));
        }
        if let Some(q) = self.kw(p, end, "GET") {
            return Some(self.get_values(host, q, end));
        }
        for (k, w) in ["DATA_USE", "PROG_USE", "DEST_USE"].iter().enumerate() {
            if let Some(q) = self.kw(p, end, w) {
                return Some(self.use_dir(host, k, q, end));
            }
        }
        if let Some(q) = self.kw(p, end, "DLIST") {
            let words =
                if self.serbian { ["podaci:  ", "programi: ", "kopije:  "] } else { ["data: ", "prog: ", "dest: "] };
            for (w, d) in words.iter().zip(self.dirs) {
                host.print(w);
                host.print(d.as_str());
                host.print("\n");
            }
            return Some(Ok(q));
        }
        if let Some(q) = self.kw(p, end, "DUP") {
            self.dirs[0] = dir_up(self.dirs[0]);
            return Some(Ok(q));
        }
        for (k, w) in ["DDOWN", "DNEXT"].iter().enumerate() {
            if let Some(q) = self.kw(p, end, w) {
                return Some((|| {
                    let (v, q) = self.expr(host, q, end)?;
                    let Val::Str(t) = v else { return Err("type mismatch") };
                    let mut d = if k == 1 { dir_up(self.dirs[0]) } else { self.dirs[0] };
                    d.push(t.as_str().trim_end_matches('/').as_bytes());
                    d.push(b"/");
                    self.dirs[0] = d;
                    Ok(q)
                })());
            }
        }
        for (k, w) in ["WDIR", "WSTAT", "WCOPY", "WDEL", "WREN"].iter().enumerate() {
            if let Some(q) = self.kw(p, end, w) {
                return Some(self.wild_care(host, k, q, end));
            }
        }
        for (k, w) in ["COPY_O", "COPY_N", "COPY_H", "COPY", "RENAME"].iter().enumerate() {
            if let Some(q) = self.kw(p, end, w) {
                return Some(self.copy_words(host, k, q, end));
            }
        }
        if let Some(q) = self.kw(p, end, "SPLF").or_else(|| self.kw(p, end, "SPL")) {
            // Printed by Neo DOS PRINT (the printer's own queue keeps it
            // going in the background).
            return Some((|| {
                let (v, q) = self.expr(host, q, end)?;
                let Val::Str(t) = v else { return Err("type mismatch") };
                let mut line = text(b"PRINT ");
                line.push(self.full(t).as_str().as_bytes());
                host.dos(line.as_str());
                Ok(q)
            })());
        }
        if let Some(q) = self.kw(p, end, "NFS_USE") {
            return Some((|| {
                let (a, q) = self.expr(host, q, end)?;
                let q = self.ws(q, end);
                if q >= end || self.src[q] != b',' {
                    return Err("syntax error");
                }
                let (b, q) = self.expr(host, q + 1, end)?;
                let (Val::Str(a), Val::Str(b)) = (a, b) else { return Err("type mismatch") };
                self.alias = (text(a.as_str().trim_end_matches(':').as_bytes()), b);
                Ok(q)
            })());
        }
        if let Some(q) = self.kw(p, end, "FSERVE") {
            host.print(if self.serbian {
                "FSERVE: Neo mrežni disk još ne postoji (korak 243); fajlovi se ne dele.\n"
            } else {
                "FSERVE: the Neo network disk is not there yet (step 243); no files are shared.\n"
            });
            return Some(Ok(q));
        }
        None
    }

    /// `DATA_USE "RAM:docs"`: the folder for names without a volume (and
    /// PROG_USE, DEST_USE for programs and copies). Kept between programs.
    fn use_dir(&mut self, host: &mut dyn Host, k: usize, q: usize, end: usize) -> R<usize> {
        let w = self.ws(q, end);
        if w >= end || self.src[w] == b':' {
            self.dirs[k] = Text::new();
            return Ok(w);
        }
        let (v, q) = self.expr(host, q, end)?;
        let Val::Str(t) = v else { return Err("type mismatch") };
        let mut d = t;
        let s = t.as_str();
        if !s.is_empty() && !s.ends_with('/') && !s.ends_with(':') {
            d.push(b"/");
        }
        self.dirs[k] = d;
        Ok(q)
    }

    /// Step 260 (B19): `OPEN_DIR #n, "RAM:docs"`: INPUT #n gives the names
    /// in that folder one by one, EOF(#n) when there are no more.
    fn open_dir(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let (c, q) = self.channel(host, p, end)?;
        let q = self.ws(q, end);
        let (v, q) =
            if q < end && self.src[q] == b',' { self.expr(host, q + 1, end)? } else { (Val::Str(Text::new()), q) };
        let Val::Str(path) = v else { return Err("type mismatch") };
        self.open_dir_at(host, c, path)?;
        Ok(q)
    }

    pub(crate) fn open_dir_at(&mut self, host: &mut dyn Host, c: usize, path: Text) -> R<()> {
        let full = self.full(path);
        let mut path = full;
        let s = full.as_str();
        if !s.is_empty() && !s.ends_with(':') && !s.ends_with('/') {
            path.push(b"/");
        }
        let mut pat = path;
        pat.push(b"*");
        let mut size = 0;
        let mut at = 0;
        while let Some((_, next)) = self.nth_match(host, pat.as_str(), at) {
            size += 1;
            at = next;
        }
        self.chans[c] = Chan { path, mode: 3, pos: 0, size };
        Ok(())
    }

    /// INPUT # on a folder's channel: the next name, without the folder.
    pub(crate) fn dir_input(&mut self, host: &mut dyn Host, c: usize, var: (usize, bool), at: Option<usize>) -> R<()> {
        let ch = self.chans[c];
        let mut pat = ch.path;
        pat.push(b"*");
        // Skip the names already given.
        let mut index = 0;
        let mut found = None;
        for _ in 0..=ch.pos {
            found = self.nth_match(host, pat.as_str(), index);
            match found {
                Some((_, next)) => index = next,
                None => return Err("end of file"),
            }
        }
        let (name, _) = found.ok_or("end of file")?;
        let (_, folder) = split_volume(ch.path.as_str());
        let short = name.as_str().get(folder.len()..).unwrap_or("");
        self.chans[c].pos += 1;
        let v = if var.1 {
            Val::Str(text(short.as_bytes()))
        } else {
            func(6, &[Val::Str(text(short.as_bytes()))], self.marks)?
        };
        self.put(var, at, v)
    }

    /// The first file at or after list place `index` whose name matches
    /// `pattern` (with its volume, as Neo DOS takes it): the name within
    /// the volume, and the place after it.
    fn nth_match(&mut self, host: &mut dyn Host, pattern: &str, mut index: u64) -> Option<(Text, u64)> {
        let (vol, pat) = split_volume(pattern);
        let mut buf = [0u8; STR_MAX];
        loop {
            let n = host.file_list(vol, index, &mut buf);
            if n < 0 || index > 4096 {
                return None;
            }
            index += 1;
            let name = &buf[..(n as usize).min(STR_MAX)];
            if wild(pat.as_bytes(), name) {
                return Some((text(name), index));
            }
        }
    }

    /// Step 260 (B24): WDIR, WSTAT, WCOPY, WDEL, WREN with a pattern
    /// (`*`, `?`, `#?`); the last three ask for each file: Yes, No, All,
    /// Quit (in Serbian Da, Ne, Sve, Kraj).
    #[inline(never)]
    fn wild_care(&mut self, host: &mut dyn Host, k: usize, q: usize, end: usize) -> R<usize> {
        let w = self.ws(q, end);
        let (pat, mut q) = if w >= end || self.src[w] == b':' {
            (text(b"*"), w)
        } else {
            let (v, q) = self.expr(host, w, end)?;
            let Val::Str(t) = v else { return Err("type mismatch") };
            (t, q)
        };
        let mut pat = self.full(pat);
        if pat.as_str().ends_with(':') || pat.as_str().ends_with('/') {
            pat.push(b"*");
        }
        let mut to = None;
        if k >= 2 && k != 3 {
            let r = self.kw(q, end, "TO").or_else(|| {
                let r = self.ws(q, end);
                (r < end && self.src[r] == b',').then_some(r + 1)
            });
            let r = r.ok_or("syntax error")?;
            let (v, r) = self.expr(host, r, end)?;
            let Val::Str(t) = v else { return Err("type mismatch") };
            to = Some(self.full(t));
            q = r;
        }
        // The names first: deleting and renaming move the list.
        let mut names = [Text::new(); MATCHES];
        let mut n = 0;
        let mut at = 0;
        while let Some((name, next)) = self.nth_match(host, pat.as_str(), at) {
            if n == MATCHES {
                break;
            }
            names[n] = name;
            n += 1;
            at = next;
        }
        let (vol, pat_in) = split_volume(pat.as_str());
        let mut all = k < 2;
        for name in names.iter().take(n) {
            let mut from = text(vol.as_bytes());
            from.push(name.as_str().as_bytes());
            let dest = match (k, to) {
                (2, Some(d)) => {
                    // Into the folder named, without the pattern's folder.
                    let skip = pat_in.rfind('/').map_or(0, |i| i + 1);
                    let mut t = d;
                    t.push(name.as_str().get(skip..).unwrap_or("").as_bytes());
                    Some(t)
                }
                (4, Some(d)) => Some(renamed(pat.as_str(), d.as_str(), from.as_str()).ok_or("bad argument")?),
                _ => None,
            };
            if k == 0 {
                host.print(from.as_str());
                host.print("\n");
                continue;
            }
            if k == 1 {
                self.stat_line(host, from.as_str());
                continue;
            }
            if !all {
                let verb = match (k, self.serbian) {
                    (2, false) => "Copy ",
                    (2, true) => "Kopirati ",
                    (3, false) => "Delete ",
                    (3, true) => "Obrisati ",
                    (_, false) => "Rename ",
                    (_, true) => "Preimenovati ",
                };
                host.print(verb);
                host.print(from.as_str());
                if let Some(d) = dest {
                    host.print(if self.serbian { " u " } else { " to " });
                    host.print(d.as_str());
                }
                host.print(if self.serbian { "? (Da, Ne, Sve, Kraj) " } else { "? (Yes, No, All, Quit) " });
                let mut b = [0u8; 8];
                let got = host.read_line(&mut b);
                if got < 0 {
                    return Err("no keyboard");
                }
                match b.first().map(u8::to_ascii_lowercase) {
                    Some(b'a') | Some(b's') if got > 0 => all = true,
                    Some(b'y') | Some(b'd') if got > 0 => {}
                    Some(b'q') | Some(b'k') if got > 0 => return Ok(q),
                    _ => continue,
                }
            }
            match (k, dest) {
                (3, _) => {
                    let r = host.file_delete(from.as_str());
                    if r < 0 {
                        return Err(file_err(r));
                    }
                }
                (2, Some(d)) => self.copy_file(host, from, d, true)?,
                (_, Some(d)) => {
                    self.copy_file(host, from, d, false)?;
                    host.file_delete(from.as_str());
                }
                _ => {}
            }
        }
        Ok(q)
    }

    /// WSTAT's line: name, size and when it was written.
    fn stat_line(&mut self, host: &mut dyn Host, path: &str) {
        let mut b = [0u8; 24];
        host.print(path);
        host.print("  ");
        let size = host.file_size(path).max(0);
        host.print(dec(size, &mut b));
        host.print(if self.serbian { " bajtova" } else { " bytes" });
        let t = host.file_time(path);
        if t > 0 {
            let (y, mo, d, h, mi, _) = civil(t as u64);
            let mut s = [0u8; 16];
            let digits = [(y, 4), (mo, 2), (d, 2), (h, 2), (mi, 2)];
            let seps = [b'-', b'-', b' ', b':', 0];
            let mut k = 0;
            for ((v, w), sep) in digits.iter().zip(seps) {
                for i in (0..*w).rev() {
                    s[k] = b'0' + ((v / 10u64.pow(i)) % 10) as u8;
                    k += 1;
                }
                if sep != 0 {
                    s[k] = sep;
                    k += 1;
                }
            }
            host.print("  ");
            host.print(core::str::from_utf8(&s[..k]).unwrap_or(""));
        }
        host.print("\n");
    }

    /// Step 260 (B25): `COPY a TO b` (an error if b is there), `COPY_O`
    /// (over it), `COPY_N` and `COPY_H` (Neo files have no QL header, so
    /// both copy as COPY), `RENAME a TO b`. Without `TO`, the copy goes to
    /// the DEST_USE folder with the same name.
    fn copy_words(&mut self, host: &mut dyn Host, k: usize, q: usize, end: usize) -> R<usize> {
        let (a, q) = self.expr(host, q, end)?;
        let Val::Str(a) = a else { return Err("type mismatch") };
        let from = self.full(a);
        let r = self.kw(q, end, "TO").or_else(|| {
            let r = self.ws(q, end);
            (r < end && self.src[r] == b',').then_some(r + 1)
        });
        let (to, q) = match r {
            Some(r) => {
                let (b, r) = self.expr(host, r, end)?;
                let Val::Str(b) = b else { return Err("type mismatch") };
                let to = if b.as_str().contains(':') || self.dirs[2].n == 0 {
                    self.full(b)
                } else {
                    let mut t = self.dirs[2];
                    t.push(b.as_str().as_bytes());
                    t
                };
                (to, r)
            }
            None if k == 4 || self.dirs[2].n == 0 => return Err("syntax error"),
            None => {
                let f = from.as_str();
                let base = &f[f.rfind(['/', ':']).map_or(0, |i| i + 1)..];
                let mut t = self.dirs[2];
                t.push(base.as_bytes());
                (t, q)
            }
        };
        self.copy_file(host, from, to, k == 0)?;
        if k == 4 {
            let r = host.file_delete(from.as_str());
            if r < 0 {
                return Err(file_err(r));
            }
        }
        Ok(q)
    }

    /// Copies a file 256 bytes at a time (the disk writes whole files).
    pub(crate) fn copy_file(&mut self, host: &mut dyn Host, from: Text, to: Text, over: bool) -> R<()> {
        if from.as_str().eq_ignore_ascii_case(to.as_str()) {
            return Err("bad argument");
        }
        let size = host.file_size(from.as_str());
        if size < 0 {
            return Err(file_err(size));
        }
        if !over && host.file_size(to.as_str()) >= 0 {
            return Err("already exists");
        }
        let mut done = 0u64;
        let mut first = true;
        loop {
            let mut b = [0u8; 256];
            let got = if done >= size as u64 { 0 } else { host.file_read(from.as_str(), done, &mut b) };
            if got < 0 {
                return Err(file_err(got));
            }
            let w = host.file_write(to.as_str(), &b[..got as usize], !first);
            if w < 0 {
                return Err(file_err(w));
            }
            first = false;
            if got == 0 {
                return Ok(());
            }
            done += got as u64;
        }
    }

    /// Step 260 (B22): `PUT #n, 7, "ime"`: a number as 8 bytes (lowest
    /// first), a text as its length in 2 bytes (highest first, as on the
    /// QL) and its bytes; at the end of the file.
    #[inline(never)]
    fn put_values(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let (c, at, mut q) = self.channel_at(host, p, end)?;
        let ch = self.chans[c];
        if ch.mode != 2 {
            return Err("channel not open");
        }
        if at.is_some_and(|a| a != ch.size) {
            return Err("not allowed");
        }
        loop {
            q = self.ws(q, end);
            if q >= end || self.src[q] != b',' {
                return Ok(q);
            }
            let (v, r) = self.expr(host, q + 1, end)?;
            q = r;
            let mut b = [0u8; STR_MAX + 2];
            let n = match v {
                Val::Num(x) => {
                    b[..8].copy_from_slice(&x.to_le_bytes());
                    8
                }
                Val::Str(t) => {
                    let s = t.as_str().as_bytes();
                    b[..2].copy_from_slice(&(s.len() as u16).to_be_bytes());
                    b[2..2 + s.len()].copy_from_slice(s);
                    2 + s.len()
                }
            };
            let r = host.file_write(ch.path.as_str(), &b[..n], true);
            if r < 0 {
                return Err(file_err(r));
            }
            self.chans[c].size += n as u64;
        }
    }

    /// Step 260 (B22): `GET #n[\pos], a, b$`: values as PUT wrote them.
    #[inline(never)]
    fn get_values(&mut self, host: &mut dyn Host, p: usize, end: usize) -> R<usize> {
        let (c, at, mut q) = self.channel_at(host, p, end)?;
        if self.chans[c].mode != 1 {
            return Err("channel not open");
        }
        if let Some(at) = at {
            self.chans[c].pos = at.min(self.chans[c].size);
        }
        loop {
            q = self.ws(q, end);
            if q >= end || self.src[q] != b',' {
                return Ok(q);
            }
            let (var, r) = self.var(q + 1, end)?;
            let (el, r) = self.element(host, var, r, end)?;
            q = r;
            let ch = self.chans[c];
            let mut b = [0u8; STR_MAX + 2];
            let need = if var.1 { 2 } else { 8 };
            if ch.pos + need as u64 > ch.size {
                return Err("end of file");
            }
            let got = host.file_read(ch.path.as_str(), ch.pos, &mut b[..need]);
            if got < need as i64 {
                return Err(if got < 0 { file_err(got) } else { "end of file" });
            }
            let v = if var.1 {
                let len = (u16::from_be_bytes([b[0], b[1]]) as usize).min(STR_MAX);
                let got = host.file_read(ch.path.as_str(), ch.pos + 2, &mut b[2..2 + len]);
                if got < len as i64 {
                    return Err("end of file");
                }
                self.chans[c].pos += 2 + len as u64;
                Val::Str(text(&b[2..2 + len]))
            } else {
                self.chans[c].pos += 8;
                let mut x = [0u8; 8];
                x.copy_from_slice(&b[..8]);
                Val::Num(i64::from_le_bytes(x))
            };
            self.put(var, el, v)?;
        }
    }

    /// Step 260 (B20, B21): `FOP_DIR(path$)`, and the file facts of a
    /// channel (`#n`) or a file (`name$`): FNAME$, FTYP (0 a file, 255 a
    /// folder), FUPDT (when written, seconds since 1970, 0 unknown), FDAT,
    /// FXTRA and FBKDT (0: Neo files have no data space, extra or backup
    /// date). None when the word is none of these.
    #[inline(never)]
    pub(crate) fn file_fn(&mut self, host: &mut dyn Host, p: usize, end: usize) -> Option<R<(Val, usize)>> {
        const WORDS: [&str; 7] = ["FOP_DIR(", "FNAME$(", "FTYP(", "FUPDT(", "FDAT(", "FXTRA(", "FBKDT("];
        let (f, q) = WORDS.iter().enumerate().find_map(|(f, w)| self.kw(p, end, w).map(|q| (f, q)))?;
        Some((|| {
            let w = self.ws(q, end);
            let (path, folder, q) = if w < end && self.src[w] == b'#' {
                let (c, q) = self.channel(host, w, end)?;
                let ch = self.chans[c];
                if ch.mode == 0 {
                    return Err("channel not open");
                }
                (ch.path, ch.mode == 3, q)
            } else {
                let (v, q) = self.expr(host, q, end)?;
                let Val::Str(t) = v else { return Err("type mismatch") };
                (if f == 0 { t } else { self.full(t) }, false, q)
            };
            let q = self.ws(q, end);
            if q >= end || self.src[q] != b')' {
                return Err("syntax error");
            }
            let v = match f {
                0 => {
                    let Some(c) = (1..CHANNELS).find(|&c| self.chans[c].mode == 0) else {
                        return Ok((Val::Num(-err_number("bad channel")), q + 1));
                    };
                    self.open_dir_at(host, c, path)?;
                    Val::Num(c as i64)
                }
                1 => Val::Str(path),
                2 => Val::Num(if folder { 255 } else { 0 }),
                3 => Val::Num(host.file_time(path.as_str()).max(0)),
                _ => Val::Num(0),
            };
            Ok((v, q + 1))
        })())
    }
}

/// "RAM:a/b/" one folder up: "RAM:a/"; a volume stays as it is.
fn dir_up(d: Text) -> Text {
    let s = d.as_str().trim_end_matches('/');
    let cut = s.rfind(['/', ':']).map_or(0, |i| i + 1);
    text(&s.as_bytes()[..cut])
}

/// WREN's new name: `from_pat` and `to_pat` each have one `*`; the part
/// of `name` that the `*` stood for goes into `to_pat`'s.
fn renamed(from_pat: &str, to_pat: &str, name: &str) -> Option<Text> {
    let (a, b) = from_pat.split_once('*')?;
    let (c, d) = to_pat.split_once('*')?;
    if a.contains('*') || b.contains('*') || d.contains('*') {
        return None;
    }
    let mid = name.get(a.len()..name.len().checked_sub(b.len())?)?;
    let mut t = text(c.as_bytes());
    t.push(mid.as_bytes());
    t.push(d.as_bytes());
    Some(t)
}
