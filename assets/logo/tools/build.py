import re,sys,os
sys.path.insert(0,str(__import__('pathlib').Path(__file__).resolve().parent))
from text import text_path
import pathlib
HERE=pathlib.Path(__file__).resolve().parent
OUT=str(HERE.parent)
src=open(HERE/'dijana-src.svg').read()
src=re.sub(r'<metadata>.*?</metadata>','',src,flags=re.S)
DDEFS=re.search(r'<defs>(.*?)</defs>',src,re.S).group(1)
HEAD=src.split('<!-- vrat i podvoljak -->')[1].split('</svg>')[0]

DEFS=f'''<defs>
{DDEFS}
<linearGradient id="pt" x1="0" y1="0" x2=".35" y2="1"><stop offset="0" stop-color="#ffffff"/><stop offset=".35" stop-color="#d9dee6"/><stop offset=".55" stop-color="#9aa3b0"/><stop offset=".72" stop-color="#e8ebf0"/><stop offset="1" stop-color="#7d8796"/></linearGradient>
<linearGradient id="ptText" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffffff"/><stop offset=".48" stop-color="#d3d8e0"/><stop offset=".52" stop-color="#9ba4b1"/><stop offset="1" stop-color="#e9ecf1"/></linearGradient>
<radialGradient id="field" cx=".4" cy=".35" r=".75"><stop offset="0" stop-color="#16305c"/><stop offset="1" stop-color="#07112a"/></radialGradient>
<linearGradient id="orb" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#1f6bff" stop-opacity=".25"/><stop offset=".35" stop-color="#3d8bff"/><stop offset=".7" stop-color="#9cc8ff"/><stop offset="1" stop-color="#3d8bff" stop-opacity=".4"/></linearGradient>
<filter id="glow" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="3" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
<clipPath id="fieldClip"><circle cx="120" cy="120" r="84"/></clipPath>
<clipPath id="front"><rect x="-40" y="120" width="320" height="160"/></clipPath>
<clipPath id="back"><rect x="-40" y="-40" width="320" height="160"/></clipPath>
</defs>'''

def orbit(part,glow=True):
    clip='front' if part=='front' else 'back'
    f=' filter="url(#glow)"' if glow else ''
    return f'<g transform="rotate(-18 120 120)"><g clip-path="url(#{clip})"><ellipse cx="120" cy="120" rx="116" ry="30" fill="none" stroke="url(#orb)" stroke-width="7"{f}/></g></g>'

def disc(inner):
    return f'''<circle cx="120" cy="120" r="97" fill="url(#pt)"/>
<circle cx="120" cy="120" r="97" fill="none" stroke="#5b6573" stroke-width="1.5"/>
<circle cx="120" cy="120" r="85" fill="#5b6573"/>
<circle cx="120" cy="120" r="84" fill="url(#field)"/>
<g clip-path="url(#fieldClip)">{inner}</g>'''

# red satellite = Dijana's scarf colour, on the front of the orbit
SAT='<g transform="rotate(-18 120 120)"><circle cx="178" cy="146" r="8" fill="url(#dRed)" stroke="#fff" stroke-width="2"/></g>'

DIJ=f'<g transform="translate(40 -10) scale(1.22)">{HEAD}</g>'
NB='''<g transform="translate(-7 0)"><path fill="url(#ptText)" fill-rule="evenodd" d="M64 162V78H86L116 128V78H136V162H114L84 112V162Z
M136 78H160C178 78 187 89 187 100C187 109 182 115 175 118C185 121 191 130 191 141C191 154 181 162 163 162H136Z
M152 93V112H160C167 112 171 107 171 102.5C171 98 167 93 160 93Z M152 126V147H162C170 147 175 142 175 136.5C175 131 170 126 162 126Z"/></g>'''

def mark(inner,glow=True):
    return orbit('back',glow)+disc(inner)+orbit('front',glow)+SAT

def svg(w,h,body,bg=None,title='Neo Boing Platinum OS'):
    b=f'<rect width="{w}" height="{h}" fill="{bg}"/>' if bg else ''
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img" aria-label="{title}"><title>{title}</title>{DEFS}{b}{body}</svg>'

def save(n,s): open(f'{OUT}/{n}','w').write(s)

MA=mark(DIJ); MB=mark(NB)
save('A-dijana-pecat.svg',svg(240,240,MA,title='Neo Boing Platinum OS: Dijana pečat'))
save('B-nb-monogram.svg',svg(240,240,MB,title='Neo Boing Platinum OS: NB monogram'))

def lockup(markbody,l1,l2,cyr=False):
    p1,w1=text_path(l1,0,0,64,'Black',track=1)
    p2,w2=text_path(l2,0,0,22,'SemiBold',track=9)
    W=284+max(w1,w2)+30
    x=274
    rule_y=137
    body=f'<g transform="translate(10 10)">{markbody}</g>'
    body+=f'<path transform="translate({x} 118)" d="{p1}" fill="url(#ptText)" stroke="#5b6573" stroke-width=".6"/>'
    cx=x+w1/2
    body+=f'<path transform="translate({cx-w2/2} 176)" d="{p2}" fill="#c9d0da"/>'
    body+=f'<rect x="{x}" y="{rule_y+14}" width="{w1/2-w2/2-14:.1f}" height="2" fill="#3d8bff"/><rect x="{cx+w2/2+14:.1f}" y="{rule_y+14}" width="{w1/2-w2/2-14:.1f}" height="2" fill="#3d8bff"/>'
    return W,body
for tag,m in (('A',MA),('B',MB)):
    W,b=lockup(m,'NEO BOING','PLATINUM OS'); save(f'{tag}-lockup-lat.svg',svg(int(W),260,b,'#060b17'))
    W,b=lockup(m,'НЕО BOING','ПЛАТИНУМ ОС'); save(f'{tag}-lockup-cir.svg',svg(int(W),260,b,'#060b17'))
print('ok')

# ---- social / boot ----
BG='<radialGradient id="sky" cx=".5" cy=".45" r=".7"><stop offset="0" stop-color="#10264d"/><stop offset=".6" stop-color="#081227"/><stop offset="1" stop-color="#04080f"/></radialGradient>'
def withbg(w,h,body,title):
    s=svg(w,h,body,None,title)
    return s.replace('</defs>',BG+'</defs>',1).replace('</defs>',f'</defs><rect width="{w}" height="{h}" fill="url(#sky)"/>',1)
for tag,m in (('A',MA),('B',MB)):
    save(f'{tag}-avatar-800.svg',withbg(800,800,f'<g transform="translate(400 400) scale(2.9) translate(-120 -120)">{m}</g>','Neo Boing Platinum OS avatar'))
# banner 1500x500
p1,w1=text_path('NEO BOING',0,0,110,'Black',track=2)
p2,w2=text_path('PLATINUM OS',0,0,36,'SemiBold',track=16)
x=560; cx=x+w1/2
def banner(tag,l3):
    p3,w3=text_path(l3,0,0,30,'Medium',track=1)
    b=f'<g transform="translate(300 250) scale(1.75) translate(-120 -120)">{MA}</g>'
    b+=f'<path transform="translate({x} 220)" d="{p1}" fill="url(#ptText)" stroke="#5b6573" stroke-width=".8"/>'
    b+=f'<path transform="translate({cx-w2/2} 290)" d="{p2}" fill="#c9d0da"/>'
    rw=w1/2-w2/2-22
    b+=f'<rect x="{x}" y="276" width="{rw:.1f}" height="3" fill="#3d8bff"/><rect x="{cx+w2/2+22:.1f}" y="276" width="{rw:.1f}" height="3" fill="#3d8bff"/>'
    b+=f'<path transform="translate({cx-w3/2} 372)" d="{p3}" fill="#9cc8ff"/>'
    return withbg(1500,500,b,'Neo Boing Platinum OS baner')
save('A-baner-1500x500-sr.svg',banner('sr','OS sa ljudskim licem · ОС са људским лицем'))
save('A-baner-1500x500-en.svg',banner('en','The OS with a human face'))
# boot 1920x1080 using pixel mark
px=open(f'{OUT}/C-piksel-64.svg').read()
inner=re.search(r'</title>(.*)</svg>',px,re.S).group(1)
def boot(msg):
    pm,wm=text_path(msg,0,0,34,'Medium')
    q1,v1=text_path('NEO BOING',0,0,96,'Black',track=2)
    q2,v2=text_path('PLATINUM OS',0,0,32,'SemiBold',track=14)
    b=f'<rect width="1920" height="1080" fill="#000"/><g transform="translate(420 300) scale(6)" shape-rendering="crispEdges">{inner}</g>'
    tx=860; c=tx+v1/2
    b+=f'<path transform="translate({tx} 520)" d="{q1}" fill="#e6eaf0"/><path transform="translate({c-v2/2} 590)" d="{q2}" fill="#c9d0da"/>'
    b+=f'<path transform="translate({960-wm/2} 830)" d="{pm}" fill="#e6eaf0"/>'
    b+='<rect x="560" y="870" width="800" height="36" fill="none" stroke="#e6eaf0" stroke-width="4"/>'
    b+=''.join(f'<rect x="{568+i*20}" y="878" width="16" height="20" fill="{"#3d8bff" if i%8 else "#c62828"}"/>' for i in range(18))
    return svg(1920,1080,b,None,'Neo Boing Platinum OS boot')
save('C-boot-1920x1080-sr.svg',boot('Pokrećem Neo Boing Platinum OS …'))
save('C-boot-1920x1080-en.svg',boot('Booting Neo Boing Platinum OS …'))
