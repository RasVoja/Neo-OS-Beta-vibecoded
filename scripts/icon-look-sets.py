# Step 1437: the 33 look sets palettes. Prints the LOOK_SETS entries for
# user/neo-gfx/src/icons.rs to /tmp/gen/sets.rs (paste them in by hand).
base=[0x000000,0x959595,0xFFFFFF,0x3B67A2,0x7B7B7B,0xAFAFAF,0xAA907C,0xFFA997,0xC86F00,0x0D6F78,0x2E8B3A,0xC0302A,0xE8C547,0x6B4A2B,0x9FC6E8,0x3A3A50]
def rgb(c): return (c>>16&255,c>>8&255,c&255)
def pack(r,g,b): return (int(max(0,min(255,r)))<<16)|(int(max(0,min(255,g)))<<8)|int(max(0,min(255,b)))
def mix(a,b,t):
    A,B=rgb(a),rgb(b); return pack(*[A[i]+(B[i]-A[i])*t for i in range(3)])
def lum(c): r,g,b=rgb(c); return (0.3*r+0.59*g+0.11*b)/255
def near(c,pal):
    r,g,b=rgb(c); return min(pal,key=lambda p:(rgb(p)[0]-r)**2*3+(rgb(p)[1]-g)**2*4+(rgb(p)[2]-b)**2*2)
def sat(c,k):
    l=lum(c)*255; r,g,b=rgb(c); return pack(l+(r-l)*k,l+(g-l)*k,l+(b-l)*k)
def ov(p,d):
    p=list(p)
    for k,v in d.items(): p[k]=v
    return p
T=lambda col,t,keep=(0,):[c if i in keep else mix(c,col,t) for i,c in enumerate(base)]
Q=lambda pal:[near(c,pal) for c in base]
VGA=[0x000000,0x808080,0xC0C0C0,0xFFFFFF,0x000080,0x0000FF,0x008080,0x00FFFF,0x800000,0xFF0000,0x808000,0xFFFF00,0x008000,0x00FF00,0x800080,0xFF00FF]
WB=[0x000000,0x959595,0xFFFFFF,0x3B67A2,0x7B7B7B,0xAFAFAF,0xAA907C,0xFFA997]
ZX=[0x000000,0x0000D7,0xD70000,0xD700D7,0x00D700,0x00D7D7,0xD7D700,0xD7D7D7,0x0000FF,0xFF0000,0xFF00FF,0x00FF00,0x00FFFF,0xFFFF00,0xFFFFFF]
CPC=[pack(r,g,b) for r in (0,128,255) for g in (0,128,255) for b in (0,128,255)]
ST=[0xFFFFFF,0xFF0000,0x00FF00,0xFFFF00,0x0000FF,0xFF00FF,0x00FFFF,0xAAAAAA,0x555555,0xFF5555,0x55FF55,0xFFFF55,0x5555FF,0xFF55FF,0x55FFFF,0x000000]
HC=[0x000000,0xFFFFFF,0xFFFFFF,0xFFFF00,0x000000,0xFFFFFF,0xFFFFFF,0xFFFF00,0xFFFF00,0xFFFF00,0xFFFF00,0xFFFF00,0xFFFF00,0x000000,0xFFFFFF,0x000000]
G,F,P,N='Gradient','Flat','Pixel','Neon'
def grey(): return [c if i in (9,) else pack(*(lum(c)*255,)*3) for i,c in enumerate(base)]
def mono(): return [0x000000 if (lum(c)<0.55 or i==0) else 0xFFFFFF for i,c in enumerate(base)]
def sepia(): return [mix(0x1A1A1A,0xF2E8D0,lum(c)) if i else 0x1A1A1A for i,c in enumerate(base)]
def starke(): return [0x000000 if lum(c)<0.3 else (0xFFFFFF if lum(c)>0.62 else 0xD02040) for c in base]
def neon():
    p=[mix(0x14102A,c,0.3) for c in base]; return ov(p,{0:0x00E5FF,11:0xFF2E97,7:0xFF2E97,8:0xFF2E97,12:0xFFE45C,9:0x00E5FF,10:0x39FF88,2:0x3A3060})
def light(t): return [c if i==0 else mix(c,0xFFFFFF,t) for i,c in enumerate(base)]
sets=[
("retrofuture","Neo Retrofutura","Neo Retrofuture",G,base),
("ice","Led","Ice",F,ov(T(0xBFE3FF,0.45),{0:0x1F4E79})),
("roots","Koreni","Roots",G,ov(base,{1:0x8C6A3F,5:0xC9A66B,4:0x5A4024,3:0x1F7A2E,9:0xD4A017,14:0xE8D08A,6:0xA0522D})),
("ice8","Led 8","ICE 8",P,ov(Q([0x000000,0xFFFFFF,0x1F4E79,0x5FA8E8,0xBFE3FF,0x7F7F7F,0xD0D0D0,0xE8C547]),{10:0xE8C547,15:0x1F4E79})),
("office","Siva kancelarija","Grey Office",F,Q(VGA)),
("cleargrey","Čisto sivo","Clear Grey",F,grey()),
("srbija","Srbija","Serbia",G,ov(base,{3:0x0C4076,11:0xC6363C,6:0xE9DCC0,13:0x8B1E1E,9:0x0C4076,8:0xC6363C,1:0xB8AFA0,5:0xDCD3C2})),
("contrast","Visok kontrast","High contrast",F,HC),
("ambient","Ambient","Ambient",G,T(0xB8C4D8,0.25)),
("glow","Sjaj","Glow",G,[c if i==0 else sat(c,1.35) for i,c in enumerate(base)]),
("classic","Klasičnih 8 boja","Classic 8 colours",P,Q(WB)),
("aros","AROS","AROS",G,T(0x5F7FA8,0.3)),
("gold","Zlatni ormar","Gold Cabinet",G,ov(T(0xC9A227,0.35),{0:0x3A2410})),
("geos","GEOS","GEOS",P,ov(mono(),{10:0xFFFFFF})),
("spectrum","Spectrum","Spectrum",P,Q(ZX)),
("symbos","SymbOS","SymbOS",P,Q(CPC)),
("office2000","Kancelarija 2000","Grey Office 2000",G,T(0xD4D0C8,0.2)),
("glass","Staklo","Glass",G,T(0xCFE8F5,0.35)),
("retrowindow","Retro prozor","Retro Window",P,Q(VGA)),
("softdock","Meki dok","Soft Dock",G,[c if i==0 else mix(sat(c,1.15),0xFFFFFF,0.1) for i,c in enumerate(base)]),
("frost","Inje","Frost",G,ov(T(0xEAF4FF,0.45),{0:0x355C7D})),
("gem","GEM","GEM",P,Q([0x000000,0xFFFFFF,0x00A000,0xA0A0A0])),
("mint","MiNT","MiNT",F,ov(Q(ST),{10:0x55FF55,15:0x000000})),
("press","Štamparija","Press Desk",F,sepia()),
("lilac","Lila blok","Lilac Pad",G,T(0xB9A6D6,0.35)),
("turbo","Turbo crni","Turbo Black",G,ov(base,{1:0x2A2A2A,5:0x5A5A5A,4:0x1A1A1A,2:0xD8D8D8,3:0xB01818,9:0xC0C0C0,14:0x8A8A8A,6:0x3A3A3A,15:0x101010})),
("nightcat","Noćna mačka","Night Cat",F,ov(base,{0:0xE02020,1:0x202020,5:0x404040,4:0x101010,2:0xE0E0E0,3:0xD01010,9:0xD01010,6:0x302020,14:0x503030,15:0x181818})),
("starke","Jaka boja","One strong colour",F,starke()),
("brightpane","Svetlo okno","Bright Pane",F,ov(light(0.2),{0:0x6A7A8A})),
("firstdesk","Prvi sto","First Desk",P,Q(WB)),
("candy","Ratluk","Candy",G,ov(light(0.4),{3:0xF4A6C1,9:0xA8D8A0,0:0x7A5060})),
("neon","Noćni neon","Night Neon",N,neon()),
("kids","Dečji meki","Kids Soft",G,[c if i==0 else mix(sat(c,1.3),0xFFFFFF,0.15) for i,c in enumerate(base)]),
]
assert len(sets)==33
out=[]
for k,(w,sr,en,st,p) in enumerate(sets):
    assert len(p)==16
    cols=', '.join('0x%06X'%c for c in p)
    out.append(f'''    // {k}
    LookSet {{
        word: "{w}",
        sr: "{sr}",
        en: "{en}",
        style: Style::{st},
        palette: [{cols}],
    }},''')
__import__('os').makedirs('/tmp/gen',exist_ok=True) or open('/tmp/gen/sets.rs','w').write('\n'.join(out)+'\n')
print(len(out))
