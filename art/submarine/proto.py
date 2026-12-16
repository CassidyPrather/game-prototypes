"""The merged direction as working screens. One markup, all states on the root's class, all motion in CSS, so the same code runs on the canvas, in a browser and in the repository."""
import json,re,sys
sys.path.insert(0,'.')
from kit import IC,icon as _ic,runes,LOJ
from pal import PALS
M=json.load(open('./proto/strips.json'))
D="'Dela Gothic One', 'Arial Black', sans-serif"; Z="'Zen Kaku Gothic New', 'Hiragino Sans', sans-serif"
IC.update(order='M4 5h16v10h-8l-4.500 4v-4H4zM12 7.500v3.200M12 12.600v.1',water='M3 9c2 0 2-1.500 4.500-1.500S10 9 12 9s2-1.500 4.500-1.500S19 9 21 9M3 14c2 0 2-1.500 4.500-1.500S10 14 12 14s2-1.500 4.500-1.500S19 14 21 14M3 19c2 0 2-1.500 4.500-1.500S10 19 12 19s2-1.500 4.500-1.500S19 19 21 19',boat='M3 13c0-3 3.500-4.500 9-4.500s9 1.500 9 4.500-3.500 4.500-9 4.500S3 16 3 13zM10 8.500V5h4v3.500M8 13h.01M12 13h.01M16 13h.01',turnl='M5 12a7 4 0 0 1 14 0c0 2.200-3 4-7 4M8 9.500 5 12.500 2 9.500',turnr='M19 12a7 4 0 0 0-14 0c0 2.200 3 4 7 4M16 9.500l3 3 3-3',lamp='M8 4h8l2 7H6zM12 11v3M9.500 17l-1.500 3M14.500 17l1.500 3M12 17v3')
icon=lambda n,s=24,c='currentColor',w=2.2,f='none':_ic(n,s,c,w,f)
HOLD=dict(breach=[170,150,330,70,60,110,150,0],hear=[420,300,140,0],helm=[130,130,130,0],medic=[110]*5+[0],patch=[110]*4,grab=[160,130,90,110,130,0],shot=[420,120,120,110,200,0],free=[260,140,120,160,0],call=[170,170,170,220,0],engage=[130,130,80,120,150,0],dash=[120,120,120,120,220,0],obey=[330,260,150,160,0])
def dur(s): return sum(HOLD[s])
def keyframes():
    o=[]
    for s,(n,w,h) in M.items():
        H=HOLD[s]; T=sum(H) or 1
        if s=='patch': o.append(f"@keyframes a-{s}{{"+''.join(f"{i*25}%{{transform:translateY({-100*i/n:.4f}%)}}" for i in range(4))+"100%{transform:translateY(0)}}"); continue
        t=0; q=[]
        for i in range(n): q.append(f"{100*t/T:.2f}%{{transform:translateY({-100*i/n:.4f}%)}}"); t+=H[i]
        o.append(f"@keyframes a-{s}{{"+''.join(q)+"}")
    return '\n'.join(o)
def strip(s,w,h,px=50,py=50,zoom=1.,at=0,states='*'):
    """a moving picture, covering w x h. at = seconds after its panel lands"""
    n,fw,fh=M[s]; k=max(w/fw,h/fh)*zoom; W,Hh=fw*k,fh*k; l=-(W-w)*px/100; t=-(Hh-h)*py/100
    return f'<div class="cut" style="left:{l:.0f}px;top:{t:.0f}px;width:{W:.0f}px;height:{Hh:.0f}px"><img class="sh sh-{s}" src="@@{s}@@" alt="" style="--d:{at}s"></div>'
def pic(n,w,h,iw,ih,px=50,py=50,zoom=1.,cls=''):
    k=max(w/iw,h/ih)*zoom; W,Hh=iw*k,ih*k; return f'<img class="still {cls}" src="@@{n}@@" alt="" style="left:{-(W-w)*px/100:.0f}px;top:{-(Hh-h)*py/100:.0f}px;width:{W:.0f}px;height:{Hh:.0f}px">'
def panel(x,y,w,h,inner,clip=None,cls='',over='',d=None,frm='slam'):
    c=f';clip-path:polygon({clip})' if clip else ''; a=f';--in:{d}s;--from:{frm}' if d is not None else ''
    return f'<div class="pn {cls}" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px{a}"><div class="ed" style="{c[1:]}"><div class="wi" style="{c[1:]}">{inner}</div></div>{over}</div>'
def pips(n,of,c): return '<span class="pips">'+''.join(f'<i class="{c if i<n else ""}"></i>' for i in range(of))+'</span>'
def bal(x,y,t,size=12,tail=24,flip=1,d=0): return f'<div class="bal" style="left:{x}px;top:{y}px;--b:{d}s"><div>{runes(t,size,"var(--ink)",max(2.6,size*.22))}</div><svg aria-hidden="true" width="50" height="28" viewBox="0 0 50 28" style="margin-left:{tail}px;transform:scaleX({flip})"><path d="M12 0 2 25 42 0" fill="#fffdf4" stroke="var(--ink)" stroke-width="4" stroke-linejoin="round"></path><path d="M9-3h38v5H9z" fill="#fffdf4"></path></svg></div>'
def sfx(t,x,y,size,rot,d): return f'<div class="sfx" style="left:{x}px;top:{y}px;--r:{rot}deg;--b:{d}s">{runes(t,size,"var(--ink)",size*.40,gap=1.12)}<div>{runes(t,size,"var(--fire)",size*.2,gap=1.12)}</div></div>'
def roll(p,r,d,x=14,y=12,w=190): # the odds, and where the roll landed
    return f'<div class="roll" style="left:{x}px;top:{y}px;width:{w}px;--p:{p}%;--r:{r}%;--b:{d}s"><b>{p}%</b><span><i></i></span></div>'
FAM=dict(walk='move',engage='force',shoot='force',breach='force',use='mach',order='word',focus='calm')
NAME=dict(walk='Walk',engage='Engage',shoot='Shoot',breach='Breach',use='Use',order='Order',focus='Focus')
def key(i,k,cls=''): return f'<button type="button" class="key f-{FAM[k]} k-{k} {cls}" {"@"+k+"@" if k in("walk","engage","shoot","order") else "disabled"}><kbd>{i}</kbd><span class="bd">{icon(k,26 if k!="focus" else 20,"#fffdf4",2.3)}</span><span>{NAME[k]}</span></button>'
ODD=dict(
 engage=('Captain','Engage',70,'He’s pinned this round','He grabs you first',[('+20','You move first'),('+10','He’s watching Splicer'),('−10','He’s bigger')]),
 shoot=('Comms lamp','Shoot',75,'Comms goes dark','You hit the cabinets',[('+25','Clear shot'),('+10','Braced in the hatch'),('−10','Small target')]),
 order=('Signals','Order',60,'She steps away from the desk','She keeps typing',[('+25','Harpoon on her'),('+15','No way out'),('+10','She’s alone'),('−10','Thinks you’ll sink them')]))
def card(k,phone=False):
    n,v,p,g,b,why=ODD[k]
    W=''.join(f'<li class="{"up" if a[0]=="+" else "dn"}"><b>{a}</b>{t}</li>' for a,t in why)
    m='<div class="says"><button type="button" class="on">Step away<b>60%</b></button><button type="button">Open the far hatch<b>70%</b></button><button type="button">Stop the beacon<b>35%</b></button></div>' if k=='order' else ''
    return f'<section class="card c-{k}"><h2>{n}</h2>{m}<div class="odds"><div class="win" style="flex:{p}"><b>{p}%</b></div><div class="lose" style="flex:{100-p}"><b>{100-p}%</b></div></div><p class="out w"><i></i>{g}</p><p class="out l"><i></i>{b}</p>'+('' if phone else f'<ul>{W}</ul>')+'</section>'
def ring(x,y,w,h,cls=''): return f'<svg class="aim {cls}" aria-hidden="true" style="left:{x}px;top:{y}px" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><g fill="none" stroke-linejoin="miter"><path class="o" d="M4 {h*.22:.0f}V4H{w*.3:.0f}M{w*.7:.0f} 4H{w-4}V{h*.22:.0f}M{w-4} {h*.78:.0f}V{h-4}H{w*.7:.0f}M{w*.3:.0f} {h-4}H4V{h*.78:.0f}"></path><path class="n" d="M4 {h*.22:.0f}V4H{w*.3:.0f}M{w*.7:.0f} 4H{w-4}V{h*.22:.0f}M{w-4} {h*.78:.0f}V{h-4}H{w*.7:.0f}M{w*.3:.0f} {h-4}H4V{h*.78:.0f}"></path></g></svg>'
SK='0 0,100% 0,calc(100% - 18px) 100%,0 100%'; SM='18px 0,100% 0,calc(100% - 18px) 100%,0 100%'; SE='18px 0,100% 0,100% 100%,0 100%'
VS=['walk','engage','shoot','order']
def mini(x,y,w,h,img,cap,odds=None,clip=None,cls='',at=(50,20),iw=420,ih=300):
    o=f'<em>{odds}%</em>' if odds else ''
    return panel(x,y,w,h,pic(img,w-6,h-6,iw,ih,*at),clip,'mini '+cls,f'<p class="cap">{cap}{o}</p>')
def group(x,y,w,h,face,name,a,b,on=False):
    """one hijacker: who, then their two actions"""
    fw=70; pw=(w-fw+12)/2
    tab=f'<button type="button" class="who {"on" if on else ""}" style="left:{x}px;top:{y}px;width:{fw+6}px;height:{h}px"><img src="@@{face}@@" alt=""><span>{name}</span></button>'
    return tab+a(x+fw,y,pw,h)+b(x+fw+pw-12,y,pw,h)
def small(img,cap,odds,at,cls='',ih=300): return lambda first:(lambda x,y,w,h:mini(x,y,w,h,img,cap,odds,SK if first else SE,cls,at,420,ih))
def groups(X,y,w,h):
    t=lambda s:round(420*M[s][2]/M[s][1])
    s1=lambda x,y_,w_,h_:small('t_helm','Set the course',80,(60,10),ih=t('helm'))(True)(x,y_,w_,h_); s2=lambda x,y_,w_,h_:mini(x,y_,w_,h_,'lock','Lock the mess',None,SE,'',(62,50),700,538)
    m1=lambda *a:small('t_medic','Run to ballast',None,(50,0),ih=t('medic'))(True)(*a); m2=lambda *a:small('t_patch','Patch the leak',65,(10,5),ih=t('patch'))(False)(*a)
    b1=lambda *a:small('t_breach','Breach comms',85,(40,5),ih=t('breach'))(True)(*a)
    B={'walk':('t_dash','Cross the room',None,(80,10),'dash'),'engage':('t_engage','Engage the captain',70,(60,10),'engage'),'shoot':('t_shot','Shoot the lamp',75,(50,10),'shot'),'order':('t_obey','Order Signals',60,(60,0),'obey')}
    b2=lambda *a:''.join(small(B[v][0],B[v][1],B[v][2],B[v][3],f'v v-{v}',ih=t(B[v][4]))(False)(*a) for v in VS)
    return group(X[0],y,w,h,'face_h','Splicer',s1,s2)+group(X[1],y,w,h,'face_m','Medic',m1,m2)+group(X[2],y,w,h,'face_k','Breaker',b1,b2,True)
def head(phone=False):
    fl='<span class="flood">'+icon('water',20 if not phone else 18)+('<span>Ballast</span>' if not phone else '')+'<span class="lv"><i class="f"></i><i class="f"></i><i></i></span></span>'
    g=lambda i,n,a,b,c:f'<span class="ga">{icon(i,20 if not phone else 18)}'+('' if phone else f'<span>{n}</span>')+pips(a,b,c)+'</span>'
    r='' if phone else f'<button type="button" class="tx" @boat@>{icon("boat",24)}Whole boat</button><button type="button" class="tx">{icon("undo",22)}Undo</button>'
    return f'<header><h1>Round 5</h1>{g("course","Course",2,4,"a")}{g("beacon","Beacon",1,3,"b")}{fl}<span class="sp"></span>{r}</header>'
def big(w,h,phone=False):
    """the live panel: the follow camera"""
    if phone:
        W=pic('walk',w,h,2160,720,43,30,1.02,'zin'); E=pic('over',w,h,1400,868,78,0,1.03,'zin'); S=pic('shoot',w,h,2160,741,71,50,1.0,'zin'); O=pic('shoot',w,h,2160,741,93,50,1.0,'zin')
        A=ring(134,30,160,230); L=ring(76,6,88,76); Q=ring(84,48,140,190)
    else:
        W=pic('walk',w,h,2160,720,50,50,1.0,'zin'); E=pic('pl_engage',w,h,2000,924,50,2,1.0,'zin'); S=pic('shoot',w,h,2160,741,50,50,1.0,'zin'); O=S.replace('zin','zin zo')
        A=ring(838,10,222,448); L=ring(780,4,110,80); Q=ring(998,74,170,330)
    cam=f'<div class="cam"><button type="button" aria-label="Turn the camera left">{icon("turnl",24)}</button><button type="button" aria-label="Turn the camera right">{icon("turnr",24)}</button></div>'
    v=lambda k,c:f'<div class="v v-{k}">{c}</div>'
    inner=v('walk',W+('' if phone else ''))+v('engage',E+A)+v('shoot',S+L)+v('order',O+Q)
    cards=''.join(v(k,card(k,phone)) for k in('engage','shoot','order'))
    return inner,cards+cam
READS=dict(walk='r-dash',engage='r-engage',shoot='r-grab',order='r-obey')
def desktop():
    inner,over=big(1388,470)
    plan='<div class="v v-plan">'+head()+groups((20,491,962),54,458,142)+panel(20,208,1400,482,inner,None,'big',over)+'<footer>'+key(1,'walk')+key(2,'engage')+key(3,'shoot')+key(4,'breach')+key(5,'use')+key(6,'order','ctx')+key(7,'focus','sm')+'<span class="sp"></span>'+''.join(f'<button type="button" class="go v v-{v}" @{READS[v]}@>{icon("play",24,"var(--pick)",2,"var(--pick)")}Play it</button>' for v in VS)+'</footer></div>'
    lab=lambda x,y,t,c='':f'<span class="rm {c}" style="left:{x}px;top:{y}px">{t}</span>'
    boat='<div class="v v-boat">'+head()+panel(20,60,1400,630,pic('boat',1388,618,2160,885,50,50,1.0,'zin'),None,'big')+'<footer><p class="hint">'+'</p><span class="sp"></span>'+f'<button type="button" class="go" @shoot@>{icon("undo",24,"var(--pick)")}Back</button></footer></div>'
    # the page, read
    P=lambda *a,**k:panel(*a,**k)
    r1=P(14,14,590,284,strip('breach',582,276,30,14,1.0,.35),'0 0,100% 0,calc(100% - 44px) 100%,0 100%','p1',sfx('vgr',30,64,62,-14,1.02)+roll(85,41,.95),.1)+P(572,14,290,284,strip('hear',282,276,40,12,1.0,.25),'44px 0,100% 0,100% 100%,0 100%','p2',bal(96,10,LOJ['what'],11,40,1,.95),1.5,'drop')+P(872,14,554,284,strip('helm',546,276,60,6,1.0,.2),None,'p3',bal(372,16,LOJ['yay'],15,0,1,.75)+roll(80,22,.6),2.7,'side')
    grab=lambda d,h=292:P(14,310,600,h,strip('grab',592,h-8,50,16,1.0,.3),'0 0,100% 0,calc(100% - 40px) 100%,0 100%','p4',bal(196,10,LOJ['stop'],13,8,1,.5),d,'slam')
    R=lambda s,d,o='',px=50,py=20:P(586,310,840,292,strip(s,832,284,px,py,1.0,.3),'40px 0,100% 0,100% 100%,0 100%','p5',o,d,'tilt')
    tail=lambda d,x=14,w=470:P(14,614,470,182,strip('medic',462,174,50,3,1.0,.2),'0 0,100% 0,calc(100% - 26px) 100%,0 100%','p6','',d,'side')+P(470,614,440,182,strip('patch',432,174,50,12,1.0,0),'26px 0,100% 0,100% 100%,0 100%','p7',bal(200,8,LOJ['help'],11,10,1,.6)+roll(65,58,.7,14,10,150),d+1.1,'drop')+P(920,614,506,182,pic('eye',498,174,1800,750,50,54,1.06,'iris')+'<i class="lid up"></i><i class="lid lo"></i>',None,'p8',f'<div class="bal see" style="left:330px;top:20px;--b:1.7s">{runes(LOJ["see"],15,"var(--pick)",3.2)}</div>',d+2.4,'slam')
    stamp=lambda t,d,x=560,y=222:f'<p class="stamp" style="left:{x}px;top:{y}px;--b:{d}s">{t}</p>'
    ch=[('r-shot','shoot','Keep the shot',45,'Comms goes dark','It goes wide'),('r-free','walk','Break free',70,'You’re loose','He holds on'),('r-call','order','Call the Medic',None,'She comes up and helps','The leak keeps running')]
    def choice(c,i,x,y,w,h):
        g,ic,n,p,a,b=c; od=f'<div class="odds"><div class="win" style="flex:{p}"><b>{p}%</b></div><div class="lose" style="flex:{100-p}"><b>{100-p}%</b></div></div>' if p else '<div class="odds"><div class="win all" style="flex:1"><b>Always works</b></div></div>'
        k=dict(zip(('r-shot','r-free','r-call'),('shot','free','call')))[g]; im=pic('t_'+k,w-8,168,420,round(420*M[k][2]/M[k][1]),50,20)
        return f'<button type="button" class="ch" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;--b:{4.9+.14*i:.2f}s" @{g}@><span class="im">{im}</span><strong>{icon(ic,26,"var(--ink)",2.4)}{n}</strong>{od}<span class="out w"><i></i>{a}</span><span class="out l"><i></i>{b}</span></button>'
    inter='<h2 class="int" style="--b:4.6s;left:640px;top:318px">He’s got you!</h2>'+''.join(choice(c,i,640+i*264,374,252,352) for i,c in enumerate(ch))
    again=f'<button type="button" class="go nx" style="--b:@@T@@s" @shoot@>Round 6</button>'
    one=lambda cls,x,nx:f'<div class="v v-{cls}">{x}{again.replace("@@T@@",str(nx))}</div>'
    tall=lambda k,o,frm,px=50,py=20:P(14,310,700,486,strip(k,692,478,px,py,1.0,.3),None,'p4',o,4.0,frm)
    side=lambda d:P(724,310,346,250,strip('medic',338,242,48,0,1.0,.2),'0 0,100% 0,calc(100% - 26px) 100%,0 100%','p6','',d,'side')+P(1054,310,372,250,strip('patch',364,242,50,10,1.0,0),'26px 0,100% 0,100% 100%,0 100%','p7',bal(176,8,LOJ['help'],10,10,1,.6)+roll(65,58,.7,30,10,130),d+1.1,'drop')+P(724,570,702,226,pic('eye',694,218,1800,750,50,54,1.06,'iris')+'<i class="lid up"></i><i class="lid lo"></i>',None,'p8',f'<div class="bal see" style="left:480px;top:24px;--b:1.7s">{runes(LOJ["see"],17,"var(--pick)",3.6)}</div>',d+2.4,'slam')
    read=one('r-dash',r1+tall('dash','','side')+side(5.6),10)+one('r-engage',r1+tall('engage',sfx('gap',500,90,50,10,.75)+roll(70,33,.6)+stamp('Pinned',1.1,500,400),'slam')+side(5.8),10.4)+one('r-obey',r1+tall('obey',roll(60,47,.6)+stamp('She does it',1.4,450,400),'slam')+side(6.0),10.6)+f'<div class="v v-r-grab">{r1}{grab(4.0,486)}{inter}</div>'
    still='<div class="done">'+r1+grab(0)+'</div>'
    read+=one('r-shot',still+R('shot',.1,sfx('rat',470,50,56,-8,.85)+roll(45,31,.7,60)+stamp('Lights out',1.5,610),50,20)+tail(2.4),7)+one('r-free',still+R('free',.1,roll(70,52,.5,60)+stamp('Loose',1.0,690),50,16)+tail(2.2),6.8)+one('r-call',still+R('call',.1,stamp('The leak runs on',1.4,540),50,16)+tail(2.4),7)
    return f'<div class="st {{{{cls}}}}">{plan}{boat}{read}</div>'
def phone():
    inner,over=big(362,412,True)
    tabs=''.join(f'<button type="button" class="tab {"on" if n=="Breaker" else ""}" aria-label="{n}"><img src="@@{f}@@" alt=""><span><b>{n}</b><i class="f"></i><i class="f"></i></span></button>' for f,n in(('face_h','Splicer'),('face_m','Medic'),('face_k','Breaker')))
    t=lambda s:round(420*M[s][2]/M[s][1]); B={'walk':('t_dash','Cross the room',None,(80,10),'dash'),'engage':('t_engage','Engage him',70,(60,10),'engage'),'shoot':('t_shot','Shoot the lamp',75,(50,10),'shot'),'order':('t_obey','Order Signals',60,(60,0),'obey')}
    strip2=small('t_breach','Breach comms',85,(40,5),ih=t('breach'))(True)(10,112,194,92)+''.join(small(B[v][0],B[v][1],B[v][2],B[v][3],f'v v-{v}',ih=t(B[v][4]))(False)(192,112,188,92) for v in VS)
    plan='<div class="v v-plan">'+head(True)+f'<div class="tabs">{tabs}</div>'+strip2+panel(10,212,370,420,inner,None,'big',over)+'<footer>'+''.join(key(i+1,k,'ctx' if k=='order' else '') for i,k in enumerate(('walk','engage','shoot','order')))+key(5,'breach')+key(6,'use')+'<div class="ft">'+f'<button type="button" class="foc">{icon("focus",20)}Focus</button><button type="button" class="foc" aria-label="Whole boat">{icon("boat",24)}</button>'+''.join(f'<button type="button" class="go v v-{v}" @{READS[v]}@>{icon("play",22,"var(--pick)",2,"var(--pick)")}Play it</button>' for v in VS)+'</div></footer></div>'
    P=panel
    r1=P(8,8,374,206,strip('breach',366,198,30,14,1.0,.35),'0 0,100% 0,100% calc(100% - 20px),0 100%','p1',sfx('vgr',20,58,40,-14,1.02)+roll(85,41,.95,10,10,130),.1)+P(8,204,178,150,strip('hear',170,142,40,12,1.0,.25),'0 20px,100% 10px,100% 100%,0 100%','p2','',1.5,'side')+P(194,194,188,160,strip('helm',180,152,66,6,1.0,.2),'0 10px,100% 0,100% 100%,0 100%','p3',roll(80,22,.6,10,118,110),2.5,'drop')
    grab=lambda d:P(8,362,374,226,strip('grab',366,218,50,16,1.0,.3),None,'p4',bal(110,8,LOJ['stop'],11,4,1,.5),d,'slam')
    def choice(g,ic,n,p,a,i): return f'<button type="button" class="ch" style="left:8px;top:{644+i*64}px;width:374px;height:58px;--b:{4.5+.12*i:.2f}s" @{g}@><strong>{icon(ic,24,"var(--ink)",2.4)}{n}</strong><span class="sub">{a}</span><em>{str(p)+"%" if p else "Always"}</em></button>'
    ch='<h2 class="int" style="--b:4.2s;left:12px;top:600px">He’s got you!</h2>'+choice('r-shot','shoot','Keep the shot',45,'Comms goes dark',0)+choice('r-free','walk','Break free',70,'The shot is lost',1)+choice('r-call','order','Call the Medic',None,'The leak keeps running',2)
    stamp=lambda t,d:f'<p class="stamp" style="right:10px;bottom:12px;--b:{d}s">{t}</p>'
    tail=lambda d:P(8,314,374,170,strip('medic',366,162,50,3,1.0,.2),None,'p6','',d,'side')+P(8,492,374,170,strip('patch',366,162,50,12,1.0,0),None,'p7',bal(150,8,LOJ['help'],10,4,1,.6)+roll(65,58,.7,10,10,120),d+1.1,'side')+P(8,670,374,166,pic('eye',366,158,1800,750,50,54,1.06,'iris')+'<i class="lid up"></i><i class="lid lo"></i>',None,'p8','',d+2.4,'slam')
    again=lambda t:f'<button type="button" class="go nx" style="--b:{t}s" @shoot@>Round 6</button>'
    one=lambda cls,x,nx:f'<div class="v v-{cls}">{x}{again(nx)}</div>'
    Rr=lambda s,o,d=.1:P(8,8,374,298,strip(s,366,290,50,20,1.0,.3),None,'p5',o,d,'tilt')
    mid=lambda s,o:P(8,362,374,300,strip(s,366,292,50,20,1.0,.3),None,'p4',o,3.6,'slam')+P(8,670,186,166,strip('medic',178,158,50,2,1.0,.2),None,'p6','',5.2,'side')+P(202,670,180,166,strip('patch',172,158,20,10,1.0,0),None,'p7',roll(65,58,.7,8,8,110),6.2,'drop')
    read=f'<div class="v v-r-grab">{r1}{grab(3.6)}{ch}</div>'+one('r-dash',r1+mid('dash',''),7.4)+one('r-engage',r1+mid('engage',roll(70,33,.6,10,10,130)+stamp('Pinned',1.1)),7.6)+one('r-obey',r1+mid('obey',roll(60,47,.6,10,10,130)+stamp('She does it',1.4)),7.7)+one('r-shot',Rr('shot',roll(45,31,.7,10,10,130)+stamp('Lights out',1.5))+tail(2.3),7)+one('r-free',Rr('free',roll(70,52,.5,10,10,130)+stamp('Loose',1.0))+tail(2.2),7)+one('r-call',Rr('call',stamp('The leak runs on',1.4))+tail(2.3),7)
    return f'<div class="ph {{{{cls}}}}">{plan}{read}</div>'
STATES=['walk','engage','shoot','order','boat','r-dash','r-engage','r-grab','r-obey','r-shot','r-free','r-call']
def css(pal='tideh'):
    p=PALS[pal]; u=p.ui; I=p.inks
    V=dict(ink=u['text'],paper=u['ground'],white='#fffdf4',fire=p.hij,sea=p.crew,alarm=I.get('alarm',I.get('coral')),pick=u['pick'] if pal.startswith('tide') else u['pick'],deep=u['bar'])
    vis=''.join(f".s-{s} .v-{s}{{display:block}}" for s in STATES)+''.join(f".s-{s} .v-plan{{display:block}}.s-{s} .go.v-{s}{{display:flex}}.s-{s} .k-{s}{{background:var(--pick);box-shadow:0 -8px 0 var(--fire)}}" for s in VS)
    play=''.join(f".sh-{s}{{height:{M[s][0]*100}%;transform:translateY({-100*(M[s][0]-1)/M[s][0]:.4f}%);animation:a-{s} {dur(s)/1000:.2f}s step-end calc(var(--in) + var(--d)) both{' infinite' if s=='patch' else ''}}}" for s in M)
    return ":root{"+';'.join(f'--{a}:{b}' for a,b in V.items())+"}"+f"""
.st,.ph{{--ink:{V['ink']};--paper:{V['paper']};--white:{V['white']};--fire:{V['fire']};--sea:{V['sea']};--alarm:{V['alarm']};--pick:{V['pick']};--deep:{V['deep']};position:relative;overflow:hidden;background:var(--paper);color:var(--ink);font-family:{Z}}}
.st{{width:1440px;height:810px}}.ph{{width:390px;height:844px}}
.st *,.ph *{{box-sizing:border-box;margin:0}}
.st button,.ph button{{font-family:inherit;color:var(--ink);cursor:pointer;padding:0}}
button:focus-visible{{outline:4px solid var(--alarm);outline-offset:2px}}
.v{{display:none}}{vis}
header{{position:absolute;left:20px;top:0;width:1400px;height:52px;display:flex;align-items:center;gap:30px;font:700 16px/1 {Z}}}
header h1{{font:400 25px/1 {D}}}.sp{{flex:1}}.ga,.flood{{display:flex;align-items:center;gap:8px}}
.pips{{display:flex;gap:4px}}.pips i{{width:13px;height:13px;transform:rotate(45deg) scale(.84);border:2.5px solid var(--ink)}}.pips .a{{background:var(--fire)}}.pips .b{{background:var(--sea)}}
.flood{{background:var(--deep);color:var(--white);padding:7px 12px 7px 9px}}.lv{{display:flex;gap:3px;align-items:flex-end;height:18px}}.lv i{{width:9px;border:2px solid var(--white);height:8px}}.lv i:nth-child(2){{height:13px}}.lv i:nth-child(3){{height:18px}}.lv .f{{background:var(--sea);border-color:var(--sea)}}.lv i:nth-child(2){{animation:rise 1.4s ease-in-out infinite alternate}}
@keyframes rise{{from{{opacity:.35}}to{{opacity:1}}}}
.tx{{height:44px;display:flex;align-items:center;gap:8px;background:none;border:0;font:700 16px/1 {Z}}}
.pn{{position:absolute}}.ed{{position:absolute;inset:0;background:var(--ink)}}.wi{{position:absolute;inset:4px;overflow:hidden;background:var(--deep)}}.big .wi{{inset:6px}}
.cut{{position:absolute;overflow:hidden}}.sh{{position:absolute;left:0;top:0;width:100%;display:block}}.still{{position:absolute;display:block;max-width:none}}
.cap{{position:absolute;left:8px;bottom:8px;padding:4px 8px 5px;background:var(--white);border:3px solid var(--ink);font:700 14px/1.15 {Z};white-space:nowrap;display:flex;gap:8px;align-items:center}}.cap em{{font:400 14px/1 {D};font-style:normal}}.mini.v .cap{{background:var(--pick)}}
.mini .cap{{left:6px}}
.who{{position:absolute;background:var(--white);border:4px solid var(--ink);overflow:hidden;z-index:2}}.who img{{position:absolute;left:50%;top:0;height:102px;transform:translateX(-50%);max-width:none}}.who span{{position:absolute;left:0;right:0;bottom:0;background:var(--white);border-top:4px solid var(--ink);padding:7px 0 8px;font:900 14px/1 {Z};text-align:center}}.who.on span{{background:var(--fire)}}
.zin{{animation:zin .5s cubic-bezier(.2,.9,.3,1) both}}.zo{{animation-name:zinb}}
@keyframes zin{{from{{transform:scale(1.16) translateX(5%);filter:none}}to{{transform:none}}}}@keyframes zinb{{from{{transform:scale(1.10) translateX(-6%)}}to{{transform:none}}}}
.aim{{position:absolute;animation:aim .9s ease-in-out .3s infinite alternate}}.aim .o{{stroke:var(--ink);stroke-width:13}}.aim .n{{stroke:var(--pick);stroke-width:6.5}}@keyframes aim{{from{{transform:scale(1.05)}}to{{transform:scale(.99)}}}}
.card{{position:absolute;width:268px;background:var(--white);border:4px solid var(--ink);padding:13px 15px 14px;animation:pop .28s .16s cubic-bezier(.2,1.3,.4,1) both}}.card h2{{font:400 22px/1.1 {D}}}
@keyframes pop{{from{{opacity:0;transform:scale(.86) rotate(-2deg)}}to{{opacity:1;transform:none}}}}
.c-engage{{left:1092px;top:22px}}.c-shoot{{left:18px;top:18px}}.c-order{{left:664px;top:20px;width:304px}}
.odds{{display:flex;height:36px;margin-top:11px;border:3px solid var(--ink);background:var(--ink);gap:3px}}.odds b{{font:400 18px/30px {D};padding-left:8px;white-space:nowrap}}.win{{background:var(--fire)}}.lose{{background:var(--paper)}}.lose b{{font-size:14px}}
.out{{display:flex;gap:8px;align-items:baseline;font:700 15px/1.3 {Z};margin-top:9px;text-align:left}}.out+.out{{margin-top:3px}}.out i{{width:11px;height:11px;border:2.5px solid var(--ink);flex:none;transform:translateY(1px)}}.out.w i{{background:var(--fire)}}
.card ul{{list-style:none;padding:9px 0 0;margin-top:11px;border-top:3px solid var(--ink);font:500 14px/1.5 {Z}}}.card li{{display:flex;gap:10px}}.card li b{{font-weight:900;width:30px}}
.says{{display:flex;flex-direction:column;gap:4px;margin-top:9px}}.says button{{display:flex;justify-content:space-between;align-items:center;height:44px;padding:0 10px;background:var(--white);border:3px solid var(--ink);font:700 15px/1 {Z}}}.says .on{{background:var(--pick)}}
.c-order .odds{{display:none}}
.cam{{position:absolute;right:18px;bottom:18px;display:flex;gap:6px}}.cam button{{width:46px;height:46px;display:grid;place-items:center;background:var(--white);border:4px solid var(--ink)}}
footer{{position:absolute;left:20px;top:704px;width:1400px;height:92px;display:flex;align-items:flex-end;gap:10px}}
.key{{position:relative;width:112px;height:86px;background:var(--white);border:4px solid var(--ink);display:flex;flex-direction:column;align-items:center;justify-content:center;gap:5px;font:700 15px/1 {Z}}}.key:disabled{{opacity:.42;cursor:default}}.key kbd{{position:absolute;left:7px;top:6px;font:900 13px/1 {Z}}}
.bd{{width:42px;height:42px;display:grid;place-items:center}}.f-move .bd{{background:#2f6f9f;border-radius:50%}}.f-force .bd{{background:#c2441f;clip-path:polygon(50% 0,100% 50%,50% 100%,0 50%);width:50px;height:50px;margin:-6px 0 -3px}}.f-mach .bd{{background:#1f7a72;border-radius:4px}}.f-word .bd{{background:#5b3a6e;border-radius:12px 12px 12px 2px}}.f-calm .bd{{background:#5d6470;border-radius:50%;width:30px;height:30px}}
.ctx{{animation:pop .4s .5s both}}.sm{{width:78px;height:66px;font-size:13px}}
.go{{height:86px;min-width:178px;padding:0 24px!important;background:var(--ink);border:0;color:var(--white)!important;align-items:center;justify-content:center;gap:12px;font:400 22px/1 {D}!important}}.go:not(.v){{display:flex}}
.nx{{position:absolute;right:26px;bottom:26px;height:56px;min-width:0;z-index:9;border:4px solid var(--white);animation:pop .3s var(--b) both}}
.v-r-dash .pn,.v-r-engage .pn,.v-r-grab .pn,.v-r-obey .pn,.v-r-shot .pn,.v-r-free .pn,.v-r-call .pn{{animation:.42s cubic-bezier(.2,.9,.3,1) var(--in) both;animation-name:var(--from)}}
@keyframes slam{{0%{{opacity:0;transform:scale(1.5) rotate(5deg)}}60%{{opacity:1;transform:scale(.98)}}100%{{opacity:1;transform:none}}}}@keyframes side{{0%{{opacity:0;transform:translateX(90%)}}70%{{opacity:1;transform:translateX(-1.5%)}}100%{{opacity:1;transform:none}}}}@keyframes drop{{0%{{opacity:0;transform:translateY(-110%)}}70%{{opacity:1;transform:translateY(2%)}}100%{{opacity:1;transform:none}}}}@keyframes tilt{{0%{{opacity:0;transform:translateX(30%) rotate(14deg) scale(1.3)}}55%{{opacity:1;transform:rotate(-3deg)}}100%{{opacity:1;transform:none}}}}
{play}
.sh-helm{{animation-name:a-helm,b-helm;animation-duration:.39s,.5s;animation-iteration-count:2,1;animation-delay:calc(var(--in) + var(--d)),calc(var(--in) + var(--d) + .78s);animation-fill-mode:backwards,none}}@keyframes b-helm{{from{{transform:translateY(-75%)}}to{{transform:translateY(-75%)}}}}
.done .pn{{animation:none!important}}.done .sh,.done .bal,.done .sfx,.done .sfx div,.done .roll,.done .roll i{{animation:none!important}}.done .sh-patch{{animation:a-patch .44s step-end infinite!important}}
{keyframes()}
.bal{{position:absolute;animation:pop .26s calc(var(--in) + var(--b)) cubic-bezier(.2,1.4,.4,1) both;z-index:3}}.bal>div{{background:#fffdf4;border:4px solid var(--ink);border-radius:24px;padding:8px 12px 6px}}.bal svg[width="50"]{{display:block;margin-top:-5px;position:relative}}
.sfx{{position:absolute;transform:rotate(var(--r));animation:sfx .34s calc(var(--in) + var(--b)) cubic-bezier(.2,1.5,.4,1) both;z-index:3}}.sfx>div{{position:absolute;left:0;top:0}}@keyframes sfx{{from{{opacity:0;transform:rotate(calc(var(--r) - 16deg)) scale(2.2)}}to{{opacity:1;transform:rotate(var(--r))}}}}
.roll{{position:absolute;height:34px;background:var(--white);border:4px solid var(--ink);display:flex;align-items:center;gap:8px;padding:0 8px;z-index:3;animation:pop .2s var(--in) both}}.roll b{{font:400 15px/1 {D}}}.roll span{{position:relative;flex:1;height:10px;background:linear-gradient(90deg,var(--fire) var(--p),#cfc7ad var(--p));border:2px solid var(--ink)}}.roll i{{position:absolute;top:-7px;left:var(--r);width:5px;height:20px;margin-left:-2px;background:var(--ink);animation:roll .9s calc(var(--in) + var(--b) - .5s) cubic-bezier(.2,.8,.3,1) both}}@keyframes roll{{0%{{left:0}}30%{{left:98%}}60%{{left:8%}}85%{{left:calc(var(--r) + 8%)}}100%{{left:var(--r)}}}}
.stamp{{position:absolute;padding:8px 14px 9px;background:var(--pick);border:4px solid var(--ink);font:400 20px/1.1 {D};white-space:nowrap;animation:sfx .3s calc(var(--in) + var(--b)) cubic-bezier(.2,1.5,.4,1) both;--r:-3deg;transform:rotate(-3deg);z-index:4}}
.int{{position:absolute;font:400 34px/1.1 {D};color:var(--ink);animation:sfx .32s var(--b) cubic-bezier(.2,1.5,.4,1) both;--r:0deg}}
.ch{{position:absolute;background:var(--white);border:4px solid var(--ink);padding:14px 15px!important;display:flex;flex-direction:column;text-align:left;animation:pop .28s var(--b) cubic-bezier(.2,1.3,.4,1) both}}.ch .im{{position:relative;display:block;height:168px;margin:-14px -15px 13px;border-bottom:4px solid var(--ink);overflow:hidden;background:var(--deep)}}.ch strong{{font:400 18px/1.15 {D};display:flex;gap:9px;align-items:center}}.ch:hover{{background:var(--pick)}}.win.all b{{font-size:15px}}
.lid{{position:absolute;left:-12%;width:124%;height:74%;background:var(--ink)}}.lid.up{{top:-26%;border-radius:0 0 50% 50%;animation:lidu 2.4s calc(var(--in) + .5s) cubic-bezier(.5,0,.1,1) both}}.lid.lo{{bottom:-26%;border-radius:50% 50% 0 0;animation:lidl 2.4s calc(var(--in) + .5s) cubic-bezier(.5,0,.1,1) both}}@keyframes lidu{{0%{{transform:none}}35%{{transform:translateY(-18%)}}50%{{transform:translateY(-6%)}}100%{{transform:translateY(-82%)}}}}@keyframes lidl{{0%{{transform:none}}35%{{transform:translateY(14%)}}50%{{transform:translateY(4%)}}100%{{transform:translateY(82%)}}}}.lid.up{{transform:translateY(-82%)}}.lid.lo{{transform:translateY(82%)}}
.iris{{animation:iris 3s calc(var(--in) + 1.6s) ease-out both}}@keyframes iris{{from{{transform:scale(1.14)}}to{{transform:none}}}}
.ph header{{left:12px;width:366px;height:48px;gap:14px}}.ph header h1{{font-size:18px}}.ph .pips i{{width:10px;height:10px}}.ph .flood{{padding:5px 8px;margin-left:auto}}.ph header .sp{{display:none}}
.tabs{{position:absolute;left:10px;top:48px;width:370px;display:flex;gap:6px}}.tab{{flex:1;height:56px;display:flex;background:var(--white);border:4px solid var(--ink);overflow:hidden;align-items:stretch;text-align:left}}.tab img{{width:44px;height:48px;object-fit:cover;object-position:50% 12%;border-right:4px solid var(--ink)}}.tab span{{padding:7px 0 0 6px!important;font:900 13px/1 {Z}}}.tab b{{display:block;margin-bottom:7px;font-weight:900}}.tab i{{display:inline-block;width:15px;height:9px;margin-right:3px;border:2px solid var(--ink)}}.tab .f{{background:var(--fire)}}.tab.on{{background:var(--pick)}}
.ph .cap{{font-size:13px}}.ph .card{{left:10px!important;top:auto!important;bottom:10px;width:350px;padding:10px 12px 11px}}.ph .card h2{{font-size:18px;display:inline-block}}.ph .odds{{margin-top:7px;height:32px}}.ph .odds b{{line-height:26px;font-size:16px}}.ph .out{{font-size:14px;margin-top:5px}}.ph .out+.out{{margin-top:1px}}.ph .cam{{right:10px;top:10px;bottom:auto}}.ph .cam button{{width:44px;height:44px}}
.ph .c-order .says{{margin-top:6px}}.ph .c-order .out{{display:none}}
.ph footer{{left:0;top:640px;width:390px;height:204px;background:var(--deep);padding:10px 10px 12px;display:grid;grid-template-columns:repeat(6,minmax(0,1fr));gap:6px;align-items:stretch}}.ph .key{{width:auto;height:88px;font-size:12px}}.ph .key kbd{{display:none}}.ph .key:disabled{{opacity:.5}}
.ft{{grid-column:1/-1;display:flex;gap:8px}}.ft .go{{flex:1;height:64px;background:var(--pick);color:var(--ink)!important}}.ft .go svg path{{fill:var(--ink);stroke:var(--ink)}}.foc{{height:64px;padding:0 14px!important;background:transparent;border:3px solid var(--white);color:var(--white)!important;display:flex;align-items:center;gap:8px;font:700 15px/1 {Z}}}
.ph .s-x{{}}.ph .bal>div{{border-radius:18px;padding:6px 9px 4px;border-width:3px}}.ph .roll{{height:28px;border-width:3px;padding:0 6px}}.ph .roll b{{font-size:12px}}.ph .int{{font-size:24px}}.ph .ch{{flex-direction:row;align-items:center;gap:10px;padding:0 12px!important}}.ph .ch strong{{font-size:15px;flex:none}}.ph .ch .sub{{font:500 13px/1.2 {Z};flex:1}}.ph .ch em{{font:400 17px/1 {D};font-style:normal}}.ph .nx{{right:18px;bottom:18px;height:50px;font-size:18px!important}}.ph .stamp{{font-size:17px}}
@media (prefers-reduced-motion:reduce){{.st *,.ph *{{animation-duration:.01s!important;animation-delay:0s!important;animation-iteration-count:1!important}}}}
"""
def bind(html,f): return re.sub(r'(?<!@)@((?:r-)?[a-z]+)@(?!@)',lambda m:f(m.group(1)),html)
