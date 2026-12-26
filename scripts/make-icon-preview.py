#!/usr/bin/env python3
"""Neo icon set preview: one retro-futuristic base set, drawn on a 64 grid,
dressed by six theme packs. Writes a bilingual HTML page (SR or EN)."""
import sys, itertools

LANG = sys.argv[1] if len(sys.argv) > 1 else "sr"
OUT = sys.argv[2]

# ---------- theme packs ----------
THEMES = [
    dict(key="retrofutura", dark="#2a3040", sr="Neo Retrofutura (novi osnovni set)", en="Neo Retrofutura (new base set)",
         sr_note="Hrom i krem, tirkiz i ćilibar, lampica stanja, blag sjaj. Podrazumevan u svim izgledima.",
         en_note="Chrome and cream, teal and amber, a status lamp, a soft sheen. The default in every look.",
         bg="#d9dde3", tile="#eef0f3", line="#1d2430", body="#e8ecf1", body2="#8e98a8", hi="#ffffff",
         acc="#0d6f78", acc2="#c86f00", led="#38e0d0", paper="#f6f0de", ink="#3a3a50", red="#c0302a",
         grad=True, glow=None, sw=1.6, pixel=0, text="#1d2430"),
    dict(key="magicwb", dark="#000000", sr="Klasik 8 boja (MagicWB stil)", en="Classic 8 colours (MagicWB style)",
         sr_note="Osam boja, sivo-plavo-bež, pikseli na 32 px. Za Prvi sto i Workbench izgled.",
         en_note="Eight colours, grey-blue-beige, pixels at 32 px. For the First Desk and Workbench looks.",
         bg="#959595", tile="#aaaaaa", line="#000000", body="#afafaf", body2="#7b7b7b", hi="#ffffff",
         acc="#3b67a2", acc2="#aa907c", led="#ffa997", paper="#ffffff", ink="#000000", red="#ffa997",
         grad=False, glow=None, sw=2, pixel=32, text="#000000"),
    dict(key="glow", dark="#14223a", sr="Sjaj (GlowIcons stil)", en="Glow (GlowIcons style)",
         sr_note="Pune boje, žuti sjaj oko izabrane ikone. Za Amiga 4 i Reaction izgled.",
         en_note="Full colour, a yellow glow round the chosen icon. For the Amiga 4 and Reaction looks.",
         bg="#5a6f8f", tile="#6c82a3", line="#14223a", body="#f0f4fa", body2="#7f93b5", hi="#ffffff",
         acc="#2f74d0", acc2="#f0a020", led="#7cff6a", paper="#fffdf5", ink="#14223a", red="#e0402a",
         grad=True, glow="#ffe066", sw=1.4, pixel=0, text="#ffffff"),
    dict(key="neon", dark="#06060f", sr="Noćni neon", en="Night Neon",
         sr_note="Tamna tela, obrubi u ružičastom i tirkiznom neonu. Za korak 1409.",
         en_note="Dark bodies, outlines in pink and cyan neon. For step 1409.",
         bg="#0b0b18", tile="#141428", line="#ff4fd8", body="#1b1b33", body2="#101022", hi="#2a2a4a",
         acc="#22e6ff", acc2="#ff9a3c", led="#22e6ff", paper="#16162c", ink="#22e6ff", red="#ff4f6a",
         grad=False, glow="#ff4fd8", sw=1.8, pixel=0, text="#e8e8ff"),
    dict(key="galaksija", dark="#020a04", sr="Galaksija 83 (srpski ugao)", en="Galaksija 83 (Serbian angle)",
         sr_note="Zeleni fosfor na crnom, pikseli na 24 px, kao ekran Galaksije (Voja Antonić, 1983).",
         en_note="Green phosphor on black, pixels at 24 px, like the Galaksija screen (Voja Antonić, 1983).",
         bg="#020a04", tile="#061a0a", line="#7dff8a", body="#0b3a14", body2="#06240c", hi="#1f6a2a",
         acc="#7dff8a", acc2="#3fcf52", led="#c8ffcc", paper="#0b2a10", ink="#7dff8a", red="#7dff8a",
         grad=False, glow="#3fcf52", sw=2, pixel=24, text="#7dff8a"),
    dict(key="srbija", dark="#3a1a12", sr="Ја волим Србију (vez i trobojka)", en="Ја волим Србију (embroidery and tricolour)",
         sr_note="Crvena, plava i bela, krem platno kao pirotski ćilim. Za izgled koraka 590 do 597.",
         en_note="Red, blue and white, cream cloth like a Pirot kilim. For the look of steps 590 to 597.",
         bg="#f3e6cc", tile="#fbf3e2", line="#3a1a12", body="#fbf6ea", body2="#d9b98a", hi="#ffffff",
         acc="#1f4e9c", acc2="#c4262e", led="#c4262e", paper="#fffaf0", ink="#3a1a12", red="#c4262e",
         grad=True, glow=None, sw=1.6, pixel=0, text="#3a1a12"),
]

# ---------- icon drawings (64 x 64), colour keys in {braces} ----------
L = 'stroke="{line}" stroke-width="{sw}" stroke-linejoin="round" stroke-linecap="round"'

def page(extra, fold="{paper}"):
    return (f'<path d="M14 6h26l12 12v40H14z" fill="url(#P)" {L}/>'
            f'<path d="M40 6v12h12" fill="{{body2}}" {L}/>' + extra)

ICONS = [
    # drives
    ("hdd", "Disk (DH0:)", "Hard disk (DH0:)",
     f'<rect x="6" y="18" width="52" height="30" rx="7" fill="url(#B)" {L}/>'
     f'<rect x="10" y="38" width="36" height="5" rx="2.5" fill="{{body2}}"/>'
     '<path d="M12 24h28M12 29h22" stroke="{hi}" stroke-width="2" stroke-linecap="round"/>'
     f'<circle cx="50" cy="40.5" r="3.2" fill="{{led}}" {L}/>'
     '<path d="M44 22a10 10 0 0 1 10 6" stroke="{acc}" stroke-width="2.4" fill="none" stroke-linecap="round"/>'),
    ("nvme", "NVMe / SSD", "NVMe / SSD",
     f'<rect x="4" y="24" width="56" height="16" rx="3" fill="{{acc}}" {L}/>'
     f'<rect x="10" y="27" width="14" height="10" rx="1.5" fill="url(#B)" {L}/>'
     f'<rect x="27" y="27" width="14" height="10" rx="1.5" fill="url(#B)" {L}/>'
     '<path d="M48 27v10M51 27v10M54 27v10" stroke="{acc2}" stroke-width="2"/>'
     '<circle cx="8" cy="32" r="1.6" fill="{led}"/>'),
    ("usb", "USB stik", "USB stick",
     f'<rect x="14" y="20" width="34" height="24" rx="6" fill="url(#B)" {L}/>'
     f'<rect x="48" y="25" width="11" height="14" rx="1" fill="{{body2}}" {L}/>'
     '<rect x="51" y="28" width="3" height="3" fill="{line}"/><rect x="51" y="33" width="3" height="3" fill="{line}"/>'
     '<path d="M18 26h20" stroke="{hi}" stroke-width="2" stroke-linecap="round"/>'
     f'<circle cx="22" cy="37" r="2.6" fill="{{led}}" {L}/>'
     '<path d="M30 37h12" stroke="{acc}" stroke-width="3" stroke-linecap="round"/>'),
    ("cd", "CD / DVD", "CD / DVD",
     f'<circle cx="32" cy="32" r="25" fill="url(#B)" {L}/>'
     '<path d="M14 24a20 20 0 0 1 14-12" stroke="{acc}" stroke-width="4" fill="none" stroke-linecap="round"/>'
     '<path d="M50 40a20 20 0 0 1-14 12" stroke="{acc2}" stroke-width="4" fill="none" stroke-linecap="round"/>'
     f'<circle cx="32" cy="32" r="8" fill="{{body2}}" {L}/><circle cx="32" cy="32" r="3" fill="{{tile}}" {L}/>'),
    ("ram", "RAM disk (RAM:)", "RAM disk (RAM:)",
     '<path d="M14 16v-6M22 16v-6M30 16v-6M38 16v-6M46 16v-6M14 48v6M22 48v6M30 48v6M38 48v6M46 48v6" stroke="{line}" stroke-width="3"/>'
     f'<rect x="8" y="16" width="46" height="32" rx="4" fill="url(#B)" {L}/>'
     f'<path d="M34 20l-10 14h8l-4 12 12-16h-8l4-10z" fill="{{acc2}}" {L}/>'),
    ("net", "Mreža (NET:)", "Network (NET:)",
     f'<circle cx="32" cy="32" r="16" fill="{{acc}}" {L}/>'
     '<path d="M16 32h32M32 16c-7 8-7 24 0 32M32 16c7 8 7 24 0 32" stroke="{hi}" stroke-width="1.6" fill="none"/>'
     '<ellipse cx="32" cy="32" rx="28" ry="9" transform="rotate(-24 32 32)" fill="none" stroke="{acc2}" stroke-width="2.6"/>'
     f'<circle cx="55" cy="21" r="3.4" fill="{{led}}" {L}/>'),
    ("floppy", "Disketa (DF0:)", "Floppy (DF0:)",
     f'<path d="M10 8h40l6 6v42H10z" fill="{{acc}}" {L}/>'
     f'<rect x="20" y="8" width="24" height="16" fill="url(#B)" {L}/><rect x="36" y="11" width="5" height="10" fill="{{body2}}"/>'
     f'<rect x="16" y="32" width="34" height="24" rx="1" fill="{{paper}}" {L}/>'
     '<path d="M21 40h24M21 46h18" stroke="{ink}" stroke-width="2" stroke-linecap="round"/>'),
    ("phone", "Telefon", "Phone",
     f'<rect x="19" y="5" width="26" height="54" rx="6" fill="url(#B)" {L}/>'
     f'<rect x="22" y="12" width="20" height="36" rx="2" fill="{{acc}}" {L}/>'
     '<path d="M25 18h10M25 23h14" stroke="{hi}" stroke-width="2" stroke-linecap="round"/>'
     f'<circle cx="32" cy="53" r="2.6" fill="{{led}}" {L}/>'),
    ("printer", "Štampač (PRT:)", "Printer (PRT:)",
     f'<rect x="18" y="6" width="28" height="18" fill="{{paper}}" {L}/>'
     f'<rect x="6" y="22" width="52" height="24" rx="6" fill="url(#B)" {L}/>'
     f'<rect x="16" y="38" width="32" height="20" fill="{{paper}}" {L}/>'
     '<path d="M21 45h22M21 51h16" stroke="{ink}" stroke-width="2" stroke-linecap="round"/>'
     f'<circle cx="50" cy="30" r="2.6" fill="{{led}}" {L}/>'),
    ("bin", "Kanta", "Bin",
     f'<path d="M14 18h36l-4 40H18z" fill="url(#B)" {L}/>'
     f'<rect x="10" y="12" width="44" height="7" rx="3" fill="{{body2}}" {L}/>'
     f'<path d="M26 12v-4h12v4" fill="none" {L}/>'
     '<path d="M24 26l2 26M32 26v26M40 26l-2 26" stroke="{acc}" stroke-width="2.4" stroke-linecap="round"/>'),
    ("binfull", "Kanta, puna", "Bin, full",
     f'<path d="M14 22h36l-4 36H18z" fill="url(#B)" {L}/>'
     f'<path d="M18 22l6-12 8 6 6-10 10 16z" fill="{{paper}}" {L}/>'
     f'<rect x="10" y="20" width="44" height="6" rx="3" fill="{{body2}}" {L}/>'
     '<path d="M24 31l2 22M32 31v22M40 31l-2 22" stroke="{acc2}" stroke-width="2.4" stroke-linecap="round"/>'),
    # drawers
    ("drawer", "Fioka", "Drawer",
     f'<path d="M6 16h20l5 6h27v34H6z" fill="{{acc2}}" {L}/>'
     f'<rect x="6" y="24" width="52" height="32" rx="3" fill="url(#B)" {L}/>'
     f'<rect x="22" y="34" width="20" height="7" rx="3.5" fill="{{body2}}" {L}/>'
     '<path d="M10 28h44" stroke="{hi}" stroke-width="2" stroke-linecap="round"/>'),
    ("drawerdocs", "Dokumenti", "Documents",
     f'<path d="M6 16h20l5 6h27v34H6z" fill="{{acc2}}" {L}/>'
     f'<rect x="16" y="10" width="30" height="24" fill="{{paper}}" {L}/>'
     '<path d="M21 17h20M21 22h16" stroke="{ink}" stroke-width="2"/>'
     f'<rect x="6" y="26" width="52" height="30" rx="3" fill="url(#B)" {L}/>'
     f'<rect x="22" y="36" width="20" height="7" rx="3.5" fill="{{body2}}" {L}/>'),
    ("drawermusic", "Muzika", "Music",
     f'<path d="M6 16h20l5 6h27v34H6z" fill="{{acc2}}" {L}/>'
     f'<rect x="6" y="24" width="52" height="32" rx="3" fill="url(#B)" {L}/>'
     f'<path d="M28 50V32l14-4v16" fill="none" stroke="{{acc}}" stroke-width="3"/>'
     '<circle cx="25" cy="50" r="4" fill="{acc}"/><circle cx="39" cy="45" r="4" fill="{acc}"/>'),
    # file types
    ("text", "Tekst", "Text",
     page('<path d="M20 26h24M20 32h24M20 38h24M20 44h16" stroke="{ink}" stroke-width="2.2" stroke-linecap="round"/>')),
    ("pero", "Pero dokument", "Quill document",
     page('<path d="M20 30h14M20 36h12M20 42h16" stroke="{ink}" stroke-width="2.2" stroke-linecap="round"/>'
          f'<path d="M54 18c-10 2-16 12-18 26l4-2c2-10 8-18 14-24z" fill="{{acc}}" {L}/>'
          '<path d="M36 44l-4 8" stroke="{line}" stroke-width="2"/>')),
    ("picture", "Slika", "Picture",
     f'<rect x="6" y="10" width="52" height="44" rx="3" fill="url(#B)" {L}/>'
     f'<rect x="11" y="15" width="42" height="34" fill="{{acc}}" {L}/>'
     '<circle cx="40" cy="30" r="8" fill="{acc2}"/>'
     '<path d="M32 30h16M33 34h14" stroke="{acc}" stroke-width="2"/>'
     f'<path d="M11 49l14-16 10 10 6-5 12 11z" fill="{{body2}}" {L}/>'),
    ("audio", "Zvuk", "Audio",
     f'<circle cx="30" cy="34" r="24" fill="{{dark}}" {L}/>'
     '<circle cx="30" cy="34" r="17" fill="none" stroke="{body2}" stroke-width="1"/>'
     '<circle cx="30" cy="34" r="12" fill="none" stroke="{body2}" stroke-width="1"/>'
     f'<circle cx="30" cy="34" r="7" fill="{{acc2}}" {L}/><circle cx="30" cy="34" r="1.6" fill="{{line}}"/>'
     f'<path d="M50 6v18" stroke="{{line}}" stroke-width="2.4"/><path d="M50 6l8 4" stroke="{{acc}}" stroke-width="3" stroke-linecap="round"/>'
     f'<circle cx="47" cy="25" r="4" fill="{{acc}}" {L}/>'),
    ("video", "Video", "Video",
     f'<rect x="6" y="12" width="52" height="40" rx="5" fill="{{dark}}" {L}/>'
     '<path d="M10 16h4M10 24h4M10 32h4M10 40h4M10 46h4M50 16h4M50 24h4M50 32h4M50 40h4M50 46h4" stroke="{paper}" stroke-width="3"/>'
     f'<rect x="18" y="16" width="28" height="32" fill="{{acc}}" {L}/>'
     f'<path d="M27 24l12 8-12 8z" fill="{{acc2}}" {L}/>'),
    ("archive", "Arhiva (zip)", "Archive (zip)",
     f'<path d="M8 20l24-10 24 10v28l-24 10-24-10z" fill="url(#B)" {L}/>'
     f'<path d="M8 20l24 10 24-10M32 30v28" fill="none" {L}/>'
     f'<path d="M20 15l24 10v8" fill="none" stroke="{{acc2}}" stroke-width="4"/>'
     '<path d="M32 34v4M32 42v4M32 50v4" stroke="{acc}" stroke-width="3"/>'),
    ("pdf", "PDF", "PDF",
     page(f'<rect x="10" y="30" width="34" height="14" rx="2" fill="{{red}}" {L}/>'
          '<text x="27" y="41" text-anchor="middle" font-family="DejaVu Sans,Arial" font-weight="700" font-size="10" fill="{paper}">PDF</text>'
          '<path d="M20 50h24" stroke="{ink}" stroke-width="2"/>')),
    ("script", "Skripta", "Script",
     f'<rect x="6" y="10" width="52" height="44" rx="5" fill="{{dark}}" {L}/>'
     f'<rect x="6" y="10" width="52" height="9" rx="4" fill="url(#B)" {L}/>'
     '<circle cx="12" cy="14.5" r="1.8" fill="{acc2}"/><circle cx="18" cy="14.5" r="1.8" fill="{led}"/>'
     '<path d="M14 28l8 6-8 6" fill="none" stroke="{led}" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>'
     '<path d="M26 42h14" stroke="{led}" stroke-width="3" stroke-linecap="round"/>'),
    ("basic", "Neo BASIC program", "Neo BASIC program",
     page('<text x="17" y="32" font-family="DejaVu Sans Mono,monospace" font-weight="700" font-size="8" fill="{acc}">10 PRINT</text>'
          '<text x="17" y="42" font-family="DejaVu Sans Mono,monospace" font-weight="700" font-size="8" fill="{acc}">20 GOTO</text>'
          f'<rect x="17" y="46" width="6" height="7" fill="{{acc2}}"/>')),
    ("program", "Program (raketa)", "Program (rocket)",
     f'<path d="M32 4c10 8 12 22 8 36H24c-4-14-2-28 8-36z" fill="url(#B)" {L}/>'
     f'<circle cx="32" cy="22" r="5" fill="{{acc}}" {L}/>'
     f'<path d="M24 32l-10 12 12-2zM40 32l10 12-12-2z" fill="{{acc2}}" {L}/>'
     f'<path d="M26 40h12l-2 6h-8z" fill="{{body2}}" {L}/>'
     '<path d="M29 48l3 12 3-12" fill="{led}" stroke="{acc2}" stroke-width="1.4"/>'),
    ("font", "Font", "Font",
     page('<text x="32" y="46" text-anchor="middle" font-family="DejaVu Serif,Georgia,serif" font-weight="700" font-size="22" fill="{acc}">Aa</text>'
          '<text x="20" y="28" font-family="DejaVu Sans,Arial" font-weight="700" font-size="8" fill="{acc2}">Жж</text>')),
    ("theme", "Izgled (tema)", "Look (theme)",
     f'<path d="M32 6C16 6 6 18 6 32s10 26 22 26c4 0 5-3 3-6s0-6 4-6h8c9 0 15-6 15-14C58 18 46 6 32 6z" fill="url(#B)" {L}/>'
     '<circle cx="18" cy="30" r="4.5" fill="{acc}"/><circle cx="24" cy="18" r="4.5" fill="{acc2}"/>'
     '<circle cx="38" cy="15" r="4.5" fill="{red}"/><circle cx="48" cy="26" r="4.5" fill="{led}"/>'),
    ("iso", "Slika diska (ISO)", "Disk image (ISO)",
     f'<rect x="8" y="8" width="44" height="48" rx="3" fill="{{acc}}" {L}/>'
     f'<circle cx="36" cy="32" r="18" fill="url(#B)" {L}/>'
     '<path d="M24 24a14 14 0 0 1 8-6" stroke="{acc2}" stroke-width="3" fill="none" stroke-linecap="round"/>'
     f'<circle cx="36" cy="32" r="4" fill="{{acc}}" {L}/>'),
    ("sheet", "Tabela", "Spreadsheet",
     page(f'<rect x="19" y="24" width="28" height="28" fill="{{paper}}" {L}/>'
          '<path d="M19 31h28M19 38h28M19 45h28M28 24v28M37 24v28" stroke="{acc}" stroke-width="1.6"/>'
          '<rect x="28" y="38" width="9" height="7" fill="{acc2}"/>')),
    ("unknown", "Nepoznat fajl", "Unknown file",
     page('<text x="33" y="48" text-anchor="middle" font-family="DejaVu Sans,Arial" font-weight="700" font-size="24" fill="{acc}">?</text>')),
]

uid = itertools.count()

def svg(icon_body, t, size=64):
    n = next(uid)
    c = dict(t)
    c["sw"] = t["sw"]
    body = icon_body.replace("{", "{{").replace("}", "}}")
    # restore our colour keys
    for k in ("line", "body", "body2", "hi", "acc", "acc2", "led", "paper", "ink", "red", "tile", "dark", "sw"):
        body = body.replace("{{" + k + "}}", "{" + k + "}")
    body = body.format(**c)
    B, P = f"B{n}", f"P{n}"
    body = body.replace("url(#B)", f"url(#{B})").replace("url(#P)", f"url(#{P})")
    if t["grad"]:
        defs = (f'<linearGradient id="{B}" x1="0" y1="0" x2="0" y2="1">'
                f'<stop offset="0" stop-color="{t["hi"]}"/><stop offset=".45" stop-color="{t["body"]}"/>'
                f'<stop offset="1" stop-color="{t["body2"]}"/></linearGradient>'
                f'<linearGradient id="{P}" x1="0" y1="0" x2="1" y2="1">'
                f'<stop offset="0" stop-color="{t["hi"]}"/><stop offset="1" stop-color="{t["paper"]}"/></linearGradient>')
    else:
        defs = (f'<linearGradient id="{B}"><stop offset="0" stop-color="{t["body"]}"/></linearGradient>'
                f'<linearGradient id="{P}"><stop offset="0" stop-color="{t["paper"]}"/></linearGradient>')
    filt = ""
    if t["glow"]:
        defs += (f'<filter id="G{n}" x="-30%" y="-30%" width="160%" height="160%">'
                 f'<feDropShadow dx="0" dy="0" stdDeviation="2.2" flood-color="{t["glow"]}" flood-opacity=".9"/></filter>')
        filt = f' filter="url(#G{n})"'
    shadow = '' if t["glow"] else '<ellipse cx="33" cy="60" rx="20" ry="2.6" fill="#000" opacity=".18"/>'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="{size}" height="{size}">'
            f'<defs>{defs}</defs>{shadow}<g{filt}>{body}</g></svg>')

T = {
    "sr": dict(title="Neo ikone: osnovni set i setovi po temama (predlog)",
               sub="Isti crtež od 29 ikona (diskovi, fioke, vrste fajlova), šest setova po temama. Vektor na mreži 64, pa svaka veličina od 16 do 96 px; Klasik i Galaksija namerno crtani u pikselima.",
               foot="Neo Boing Platinum OS · predlog, nije kodirano · crteži su naši, samo inspirisani MagicWB-om, NewIcons-om i GlowIcons-om"),
    "en": dict(title="Neo icons: the base set and theme packs (proposal)",
               sub="One drawing of 29 icons (drives, drawers, file types), six theme packs. Vector on a 64 grid, so every size from 16 to 96 px; Classic and Galaksija drawn in pixels on purpose.",
               foot="Neo Boing Platinum OS · proposal, not coded · our own drawings, only inspired by MagicWB, NewIcons and GlowIcons"),
}[LANG]

sections = []
for t in THEMES:
    cells = []
    for key, sr, en, body in ICONS:
        label = sr if LANG == "sr" else en
        s = svg(body, t)
        if t["pixel"]:
            inner = f'<canvas class="px" data-px="{t["pixel"]}" data-svg="{s.replace(chr(34), "&quot;")}" width="64" height="64"></canvas>'
        else:
            inner = s
        cells.append(f'<div class="cell"><div class="ic">{inner}</div><div class="lb" style="color:{t["text"]}">{label}</div></div>')
    name = t[LANG]
    note = t[LANG + "_note"]
    sections.append(
        f'<section style="background:{t["bg"]}"><h2 style="color:{t["text"]}">{name}</h2>'
        f'<p style="color:{t["text"]}">{note}</p><div class="grid">{"".join(cells)}</div></section>')

html = f'''<!DOCTYPE html><html lang="{LANG}"><head><meta charset="utf-8"><title>{T["title"]}</title>
<style>
body{{margin:0;font-family:"DejaVu Sans",Arial,sans-serif;background:#c9ced6;color:#1d2430}}
header{{padding:22px 28px 8px}} h1{{margin:0 0 6px;font-size:26px}} header p{{margin:0;font-size:14px;max-width:1200px}}
section{{margin:14px 20px;padding:12px 18px 16px;border-radius:14px;box-shadow:0 2px 10px rgba(0,0,0,.18)}}
h2{{margin:2px 0 2px;font-size:18px}} section p{{margin:0 0 10px;font-size:12.5px;opacity:.9}}
.grid{{display:grid;grid-template-columns:repeat(15,1fr);gap:6px 4px}}
.cell{{text-align:center}} .ic{{height:64px;display:flex;align-items:center;justify-content:center}}
.lb{{font-size:10px;line-height:1.15;margin-top:3px;min-height:24px}}
canvas.px{{image-rendering:pixelated;width:64px;height:64px}}
footer{{padding:4px 28px 18px;font-size:11px;opacity:.75}}
</style></head><body>
<header><h1>{T["title"]}</h1><p>{T["sub"]}</p></header>
{"".join(sections)}
<footer>{T["foot"]}</footer>
<script>
window.__done = 0;
const cs=[...document.querySelectorAll('canvas.px')];
cs.forEach(c=>{{const n=+c.dataset.px;const img=new Image();img.onload=()=>{{
 const t=document.createElement('canvas');t.width=n;t.height=n;const x=t.getContext('2d');x.imageSmoothingEnabled=true;x.drawImage(img,0,0,n,n);
 const d=x.getImageData(0,0,n,n);for(let i=3;i<d.data.length;i+=4)d.data[i]=d.data[i]>110?255:0;x.putImageData(d,0,0);
 c.width=n;c.height=n;c.getContext('2d').drawImage(t,0,0);window.__done++;}};
 img.src='data:image/svg+xml;charset=utf-8,'+encodeURIComponent(c.dataset.svg);}});
window.__need=cs.length;
</script></body></html>'''
open(OUT, "w").write(html)
print("ok", OUT, len(ICONS), "icons")
