from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
_c={}
def font(w):
    p=f'/usr/share/fonts/opentype/inter/InterDisplay-{w}.otf'
    if p not in _c: _c[p]=TTFont(p)
    return _c[p]
def text_path(s,x,y,size,weight='Black',track=0,anchor='start'):
    f=font(weight); gs=f.getGlyphSet(); cmap=f.getBestCmap(); upm=f['head'].unitsPerEm
    sc=size/upm; adv=[]
    names=[cmap.get(ord(ch),'space') for ch in s]
    total=sum(gs[n].width*sc+track for n in names)-track
    if anchor=='middle': x-=total/2
    elif anchor=='end': x-=total
    pen=SVGPathPen(gs); cx=x
    for n in names:
        tp=TransformPen(pen,(sc,0,0,-sc,cx,y)); gs[n].draw(tp); cx+=gs[n].width*sc+track
    return pen.getCommands(), total
