from proto import *
import shutil,os
OUT='./proto/'
FF=''.join(f"@font-face{{font-family:'{f}';font-weight:{w};src:url('fonts/{n}') format('woff2')}}" for f,w,n in(('Dela Gothic One',400,'dela.woff2'),('Zen Kaku Gothic New',500,'zen5.woff2'),('Zen Kaku Gothic New',700,'zen7.woff2'),('Zen Kaku Gothic New',900,'zen9.woff2')))
def fonts():
    os.makedirs(OUT+'fonts',exist_ok=True); b='./fonts/node_modules/@fontsource/'
    for s,d in(('dela-gothic-one/files/dela-gothic-one-latin-400-normal','dela'),('zen-kaku-gothic-new/files/zen-kaku-gothic-new-latin-500-normal','zen5'),('zen-kaku-gothic-new/files/zen-kaku-gothic-new-latin-700-normal','zen7'),('zen-kaku-gothic-new/files/zen-kaku-gothic-new-latin-900-normal','zen9')): shutil.copy(b+s+'.woff2',OUT+f'fonts/{d}.woff2')
JS="""{
const fit=()=>{const w=innerWidth,h=innerHeight,p=w<h*.9,a=document.getElementById('d'),b=document.getElementById('p');a.hidden=p;b.hidden=!p;const e=p?b:a,W=p?390:1440,H=p?844:810,k=Math.min(w/W,h/H);e.style.transform=`translate(${(w-W*k)/2}px,${(h-H*k)/2}px) scale(${k})`};
const go=s=>document.querySelectorAll('.st,.ph').forEach(e=>{e.className=e.className.split(' ')[0]+' s-'+s});
addEventListener('click',e=>{const b=e.target.closest('[data-go]');if(b)go(b.dataset.go)});
const K={1:'walk',2:'engage',3:'shoot',6:'order',m:'boat'};addEventListener('keydown',e=>{const s=document.querySelector('.st').className;if(K[e.key]&&!s.includes('s-r-'))go(K[e.key]);if(e.key===' '||e.key==='Enter'){const b=[...document.querySelectorAll(innerWidth<innerHeight*.9?'#p .go':'#d .go')].find(b=>b.offsetParent);if(b&&document.activeElement===document.body){e.preventDefault();b.click()}}});
addEventListener('resize',fit);fit();go(location.hash.slice(1)||'shoot')}"""
def page(pal='tideh',art='art'):
    b=lambda h:bind(h,lambda s:f'data-go="{s}"').replace('{{cls}}','s-shoot')
    h=f'''<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Submarine heist round</title><meta name="claude:search" content="A playable mockup of one round of a comic-page submarine heist tactics game. Plan an action with its odds, play the round as animated comic panels, and choose what to do when interrupted."><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><style>{FF}html,body{{margin:0;height:100%;overflow:hidden;background:#17211f}}#d,#p{{position:absolute;left:0;top:0;transform-origin:0 0}}[hidden]{{display:none}}{css(pal)}</style></head><body><main id="d">{b(desktop())}</main><main id="p" hidden>{b(phone())}</main><script>{JS}</script></body></html>'''
    return re.sub(r'@@([a-z0-9_A-Z]+)@@',lambda m:f'{art}/{m.group(1)}.webp',h)
if __name__=='__main__':
    fonts(); h=page(); open(OUT+'index.html','w').write(h); print(len(h)//1024,'KB')
