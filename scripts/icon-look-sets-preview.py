# Step 1437: a picture of the 33 look sets (12 icons each): python3 scripts/icon-look-sets-preview.py out.png
import re,sys

from PIL import Image,ImageDraw
exec(open(__file__.replace('-preview.py','.py')).read().split("out=[]")[0])
src=open('user/neo-gfx/src/icons.rs').read()
body=src[src.index('pub const SET'):src.index('/// The four sizes')]
icons=re.findall(r'en: "([^"]+)",\s*shapes: &\[(.*?)\],\s*\}',body,re.S)
pick=[0,1,2,3,6,8,14,15,20,23,9,32]
S=4;G=48;D=48
W=len(pick)*(D+8)+190; H=33*(D+8)+10
img=Image.new('RGB',(W,H),(0xEC,0xEC,0xEC)); dr=ImageDraw.Draw(img)
for row,(w,sr,en,st,pal) in enumerate(sets):
    y=6+row*(D+8)
    dr.text((6,y+18),f"{row:2} {en}",fill=(20,20,20)); dr.text((6,y+30),st.lower(),fill=(90,90,90))
    for j,k in enumerate(pick):
        sh=icons[k][1]
        ic=Image.new('RGBA',(G*S,G*S),(0,0,0,0)); d=ImageDraw.Draw(ic)
        for m in re.finditer(r'(Rect|Disc|Tri|Line)\(([^;]*?)\),\n',sh+'\n'):
            t=m.group(1); n=[int(x) for x in re.findall(r'-?\d+',m.group(2))]
            c=pal[n[-1]]; col=((c>>16)&255,(c>>8)&255,c&255,255)
            if t=='Rect': x,yy,ww,hh=n[:4]; d.rectangle([x*S,yy*S,(x+ww)*S-1,(yy+hh)*S-1],fill=col)
            if t=='Disc': x,yy,r=n[:3]; d.ellipse([(x-r)*S,(yy-r)*S,(x+r)*S,(yy+r)*S],fill=col)
            if t=='Tri': p=n[:6]; d.polygon([(p[0]*S,p[1]*S),(p[2]*S,p[3]*S),(p[4]*S,p[5]*S)],fill=col)
            if t=='Line': x1,y1,x2,y2,th=n[:5]; d.line([(x1*S,y1*S),(x2*S,y2*S)],fill=col,width=th*S)
        if st=='Pixel': ic=ic.resize((D//2,D//2),Image.BOX).resize((D,D),Image.NEAREST)
        else: ic=ic.resize((D,D),Image.LANCZOS)
        img.paste(ic,(190+j*(D+8),y),ic)
img.save(sys.argv[1])
