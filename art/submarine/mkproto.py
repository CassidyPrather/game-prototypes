from proto import *
import shutil,os
OUT='./proto/'
FF=''.join(f"@font-face{{font-family:'{f}';font-weight:{w};src:url('fonts/{n}') format('woff2')}}" for f,w,n in(('Dela Gothic One',400,'dela.woff2'),('Zen Kaku Gothic New',500,'zen5.woff2'),('Zen Kaku Gothic New',700,'zen7.woff2'),('Zen Kaku Gothic New',900,'zen9.woff2')))
def fonts(): shutil.copytree('../../docs/submarine/reference/fonts',OUT+'fonts',dirs_exist_ok=True)
JS="""{
const fit=()=>{const w=innerWidth,h=innerHeight,p=w<h*.9,a=document.getElementById('d'),b=document.getElementById('p');a.hidden=p;b.hidden=!p;const e=p?b:a,W=p?390:1440,H=p?844:810,k=Math.min(w/W,h/H);e.style.transform=`translate(${(w-W*k)/2}px,${(h-H*k)/2}px) scale(${k})`};
const go=s=>document.querySelectorAll('.st,.ph').forEach(e=>{e.className=e.className.split(' ')[0]+' s-'+s});
addEventListener('click',e=>{const b=e.target.closest('[data-go]');if(b)go(b.dataset.go)});
const K={1:'walk',2:'engage',3:'shoot',6:'order',m:'boat'};addEventListener('keydown',e=>{const s=document.querySelector('.st').className;if(K[e.key]&&!s.includes('s-r-'))go(K[e.key]);if(e.key===' '||e.key==='Enter'){const b=[...document.querySelectorAll(innerWidth<innerHeight*.9?'#p .go':'#d .go')].find(b=>b.offsetParent);if(b&&document.activeElement===document.body){e.preventDefault();b.click()}}});
addEventListener('resize',fit);fit();go(location.hash.slice(1)||'shoot')}"""
ORDER=['tideh','tide','tidep','fire','night','nook','five']
from palexport import NM
def vars_(pal):
    u=PALS[pal]; I=u.inks; return {'--ink':u.ui['text'],'--paper':u.ui['ground'],'--fire':u.hij,'--sea':u.crew,'--alarm':I.get('alarm',I.get('coral')),'--pick':u.ui['pick'],'--deep':u.ui['bar']}
PJS="""{const Q=%s;let n=0,job=0;const base=new Map;document.querySelectorAll('img').forEach(m=>base.set(m,m.getAttribute('src')));const packs={};
const load=async d=>{if(!packs[d])packs[d]=fetch(d+'.json').then(r=>{if(!r.ok)throw 0;return r.json()}).then(J=>Object.fromEntries(Object.entries(J).map(([k,s])=>[k,URL.createObjectURL(new Blob([Uint8Array.from(atob(s),c=>c.charCodeAt(0))],{type:'image/webp'}))])));return packs[d]};
const set=async i=>{n=(i+Q.length)%%Q.length;const q=Q[n],me=++job;document.querySelectorAll('.pl b').forEach(b=>b.textContent=q.n);let P=null;if(q.d){document.querySelectorAll('.pl').forEach(b=>b.classList.add('busy'));try{P=await load(q.d)}catch(e){}if(me!==job)return;document.querySelectorAll('.pl').forEach(b=>b.classList.remove('busy'));if(!P){document.querySelectorAll('.pl b').forEach(b=>b.textContent='Could not load, try again');delete packs[q.d];return}}
document.querySelectorAll('.st,.ph').forEach(e=>Object.entries(q.v).forEach(([k,v])=>e.style.setProperty(k,v)));base.forEach((s,m)=>{m.src=P?P[s.split('/').pop().replace('.webp','')]||s:s})};
addEventListener('click',e=>{if(e.target.closest('.pl'))set(n+1)});addEventListener('keydown',e=>{if(e.key==='p'||e.key==='P')set(n+(e.shiftKey?-1:1))})}"""
def page(pal='tideh',art='art',flip=True):
    b=lambda h:bind(h,lambda s:f'data-go="{s}"').replace('{{cls}}','s-shoot')
    d,p=b(desktop()),b(phone())
    if flip:
        B='<button type="button" class="pl" aria-label="Next palette"><i></i><i></i><i></i><b>'+NM[pal]+'</b></button>'
        d=d.replace('<span class="sp"></span>',B+'<span class="sp"></span>',1); p=p.replace('<div class="cam">',B+'<div class="cam">',1)
    ex='.pl.busy{opacity:.6}.pl{height:40px;margin-left:8px;padding:0 13px 0 10px!important;display:flex;align-items:center;gap:0;background:var(--white);border:3px solid var(--ink);font:700 15px/1 '+Z+'!important}.pl i{width:14px;height:18px}.pl i:nth-child(1){background:var(--fire)}.pl i:nth-child(2){background:var(--sea)}.pl i:nth-child(3){background:var(--deep)}.pl b{margin-left:10px}.ph .pl{position:absolute;left:10px;top:10px;margin:0;max-width:152px;height:44px;font-size:12px!important;line-height:1.15!important;text-align:left}'
    h=f'''<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Submarine heist round</title><meta name="claude:search" content="A playable mockup of one round of a comic-page submarine heist tactics game. Plan an action with its odds, play the round as animated comic panels, choose what to do when interrupted, and flip between seven colour palettes."><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><style>{FF}html,body{{margin:0;height:100%;overflow:hidden;background:#17211f}}#d,#p{{position:absolute;left:0;top:0;transform-origin:0 0}}[hidden]{{display:none}}{css(pal)}{ex if flip else ''}</style></head><body><main id="d">{d}</main><main id="p" hidden>{p}</main><script>{JS}{PJS%json.dumps([dict(n=NM[k],d='' if k=='tideh' else 'pack-'+k,v=vars_(k)) for k in ORDER],ensure_ascii=False) if flip else ''}</script></body></html>'''
    return re.sub(r'@@([a-z0-9_A-Z]+)@@',lambda m:f'{art}/{m.group(1)}.webp',h)
if __name__=='__main__':
    fonts(); h=page(); open(OUT+'index.html','w').write(h); print(len(h)//1024,'KB')
