# Clicks and types at random on the desk in QEMU, to find a click that ends it.
# python3 scripts/monkey.py <number> <seconds> [seed] [first line typed in Neo DOS]
# Needs /tmp/mk with fortress, boot.img and disk.img (copies of the built files);
# afterwards look for 'panic' in /tmp/mk/log<number>.
# Inspired by: The Monkey (Steve Capps, Macintosh, 1983).
import socket,time,sys,random,subprocess,os,shutil,re
n=int(sys.argv[1]); secs=float(sys.argv[2]); random.seed(int(sys.argv[3]) if len(sys.argv)>3 else n)
d='/tmp/mk'; sock=f'{d}/m{n}.sock'; log=f'{d}/log{n}'; tr=open(f'{d}/trace{n}','w')
shutil.copy(d+'/disk.img',f'{d}/disk{n}.img')
q=subprocess.Popen(['qemu-system-x86_64','-machine','q35','-m','512M','-display','none','-serial','file:'+log,'-no-reboot','-drive',f'file={d}/disk{n}.img,format=raw,if=none,id=d0','-device','virtio-blk-pci,drive=d0,disable-modern=on','-kernel',d+'/fortress','-initrd',d+'/boot.img','-append','neo.shell','-device','qemu-xhci,id=xhci','-device','usb-mouse,bus=xhci.0','-monitor',f'unix:{sock},server,nowait'],stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
time.sleep(6); s=socket.socket(socket.AF_UNIX); s.connect(sock)
def c(x,t=.03): s.send((x+'\n').encode()); time.sleep(t); tr.write(f'{time.time()-t0:.1f} {x}\n')
t0=time.time()
x=y=0
def go(X,Y):
    global x,y
    while (x,y)!=(X,Y):
        dx=max(-100,min(100,X-x)); dy=max(-100,min(100,Y-y)); c(f'mouse_move {dx} {dy}',.02); x+=dx;y+=dy
for _ in range(9): c('mouse_move -100 -100')
def typ(t):
    for ch in t: c('sendkey '+{' ':'spc','.':'dot',':':'shift-semicolon'}.get(ch,ch)+' 20',.04)
    c('sendkey ret 20',.3)
if len(sys.argv)>4: typ(sys.argv[4])
keys=['esc','ret','tab','up','down','left','right','spc','pgdn','pgup','home','end','delete','backspace','f1','f5','f10','a','s','m','meta_l','meta_l-tab','meta_l-left','ctrl-z','shift-tab','alt-tab']
try:
    while time.time()-t0<secs and q.poll() is None:
        r=random.random()
        zone=random.random()
        if zone<.25: go(random.randrange(800),random.choice([6,12,20,0]))
        elif zone<.45: go(random.randrange(800),random.randrange(560,600))
        else: go(random.randrange(800),random.randrange(600))
        if r<.5: c('mouse_button 1',.05); c('mouse_button 0',.1)
        elif r<.62: c('mouse_button 2',.05); c('mouse_button 0',.1)
        elif r<.7:
            for b in (1,0,1,0): c(f'mouse_button {b}',.04)
        elif r<.8: c('mouse_button 1',.05); go(random.randrange(800),random.randrange(600)); c('mouse_button 0',.1)
        elif r<.88: c('mouse_move 0 0 %d'%random.choice([-3,3]),.05)
        else: c('sendkey '+random.choice(keys)+' 20',.08)
        s.setblocking(False)
        try: s.recv(65536)
        except BlockingIOError: pass
        s.setblocking(True)
except (BrokenPipeError,ConnectionError): pass
print(n,'ended early' if q.poll() is not None else 'ran',round(time.time()-t0)); q.kill()
