import numpy as np, hashlib, json, os, sys
from skimage.measure import marching_cubes
V=lambda *a:np.array(a,np.float32)
CACHE='./cache'; os.makedirs(CACHE,exist_ok=True)
def smin(a,b,k):
    h=np.clip(.5+.5*(b-a)/k,0,1); return b*(1-h)+a*h-k*h*(1-h)
def smax(a,b,k): return -smin(-a,-b,k)
def cone(P,a,b,ra,rb,sq=(1,1,1)):
    a=np.asarray(a,np.float32);b=np.asarray(b,np.float32)
    ab=b-a; t=np.clip(((P-a)@ab)/max(float(ab@ab),1e-9),0,1)
    d=(P-(a+t[...,None]*ab))/np.asarray(sq,np.float32)
    return np.sqrt((d*d).sum(-1))-(ra+(rb-ra)*t)
def ell(P,c,r):
    q=(P-np.asarray(c,np.float32)); r=np.asarray(r,np.float32)
    k0=np.sqrt(((q/r)**2).sum(-1)); k1=np.sqrt(((q/(r*r))**2).sum(-1))+1e-9
    return k0*(k0-1)/k1
def box(P,c,h,R=None,r=.01):
    q=P-np.asarray(c,np.float32)
    if R is not None: q=q@R
    q=np.abs(q)-(np.asarray(h,np.float32)-r)
    return np.sqrt((np.maximum(q,0)**2).sum(-1))+np.minimum(q.max(-1),0)-r
def cyl(P,a,b,r,rd=.005):
    a=np.asarray(a,np.float32);b=np.asarray(b,np.float32); ab=b-a; L=np.linalg.norm(ab); u=ab/L
    q=P-a; h=q@u; rad=np.sqrt(np.maximum((q*q).sum(-1)-h*h,0))
    dx=rad-r+rd; dy=np.abs(h-L/2)-L/2+rd
    return np.minimum(np.maximum(dx,dy),0)+np.sqrt(np.maximum(dx,0)**2+np.maximum(dy,0)**2)-rd
def tor(P,c,n,R,r):
    n=np.asarray(n,np.float32)/np.linalg.norm(n); q=P-np.asarray(c,np.float32); h=q@n
    rad=np.sqrt(np.maximum((q*q).sum(-1)-h*h,0)); return np.sqrt((rad-R)**2+h*h)-r
def rot(yaw=0,pitch=0,roll=0): # local->world, degrees
    y,p,r=np.radians([yaw,pitch,roll]); c,s=np.cos,np.sin
    Rz=np.array([[c(y),-s(y),0],[s(y),c(y),0],[0,0,1]]);Rx=np.array([[1,0,0],[0,c(p),-s(p)],[0,s(p),c(p)]]);Ry=np.array([[c(r),0,s(r)],[0,1,0],[-s(r),0,c(r)]])
    return (Rz@Rx@Ry).astype(np.float32)
def ik(a,t,l1,l2,pole):
    a,t,pole=map(lambda v:np.asarray(v,np.float32),(a,t,pole)); d=t-a; L=np.linalg.norm(d)
    if L>(l1+l2)*.999: t=a+d/L*(l1+l2)*.999; d=t-a; L=np.linalg.norm(d)
    u=d/L; x=(l1*l1-l2*l2+L*L)/(2*L); h=np.sqrt(max(l1*l1-x*x,0)); p=pole-(pole@u)*u; n=np.linalg.norm(p)
    p=p/n if n>1e-6 else V(1,0,0); return a+u*x+p*h,t
def mesh(f,lo,hi,res):
    lo,hi=np.asarray(lo,float)-.04,np.asarray(hi,float)+.04
    n=np.maximum(((hi-lo)/res).astype(int),4)
    ax=[np.linspace(lo[i],lo[i]+(n[i])*res,n[i]+1,dtype=np.float32) for i in range(3)]
    P=np.stack(np.meshgrid(*ax,indexing='ij'),-1); d=f(P).astype(np.float32)
    if d.min()>0 or d.max()<0: return None
    v,fa,_,_=marching_cubes(d,0,spacing=(res,)*3); return (v+lo).astype(np.float32),fa[:,::-1].astype(np.int32)
def bb(pts,pad): p=np.array(pts); return p.min(0)-pad,p.max(0)+pad

# ------------------------------------------------------------------ poses, in units of body height 1.7
POSES={
 'stand':dict(pel=(0,0,.86),chest=(0,-.01,1.2),sy=0,head=(0,-4,0),hL=(.30,-.04,.80),hR=(-.30,-.04,.80),fL=(.13,.0,.07),fR=(-.13,.02,.07),ty=(14,-14)),
 'hero':dict(pel=(.03,0,.86),chest=(-.01,-.02,1.2),sy=-16,head=(14,-4,2),hL=(.21,-.02,.92),hR=(-.40,-.16,.98),fL=(.20,-.05,.07),fR=(-.16,.08,.07),ty=(28,-30),eL=(1,.6,0)),
 'run':dict(pel=(0,.02,.82),chest=(0,-.16,1.13),sy=26,head=(-8,-2,0),hL=(.22,-.46,1.08),hR=(-.30,.30,.86),fL=(.07,.52,.34),fR=(-.06,-.42,.10),ty=(0,0),tp=(62,-12),eL=(.4,.2,-1),eR=(-.6,1,.1)),
 'swing':dict(pel=(0,.06,.80),chest=(.03,-.12,1.12),sy=38,head=(-14,-8,-6),hL=(.10,-.42,1.40),hR=(-.16,-.16,1.50),fL=(.24,-.34,.07),fR=(-.24,.34,.07),ty=(10,-60),eL=(1,.2,.4),eR=(-1,.2,.7)),
 'type':dict(pel=(0,.05,.84),chest=(0,-.05,1.17),sy=0,head=(0,-16,0),hL=(.16,-.42,1.02),hR=(-.16,-.42,1.02),fL=(.13,.05,.07),fR=(-.13,.0,.07),ty=(12,-12),eL=(.8,.6,-.7),eR=(-.8,.6,-.7)),
 'reach':dict(pel=(0,.03,.84),chest=(.02,-.10,1.17),sy=-34,head=(10,-4,6),hL=(.26,.10,.92),hR=(-.06,-.62,1.30),fL=(.16,.20,.07),fR=(-.14,-.22,.07),ty=(30,-8)),
 'kneel':dict(pel=(0,.10,.50),chest=(0,-.06,.82),sy=-10,head=(6,-18,0),hL=(.18,-.42,.58),hR=(-.16,-.46,.66),fL=(.16,-.22,.07),fR=(-.14,.42,.10),ty=(10,0),tp=(0,60),kR=(0,-1,-1)),
 'stagger':dict(pel=(.06,.10,.78),chest=(-.02,.34,1.06),sy=24,head=(-20,26,-16),hL=(.52,-.06,1.34),hR=(-.50,.06,1.22),fL=(.20,-.36,.12),fR=(-.18,.14,.07),ty=(20,-30),tp=(-30,0),eL=(.6,.4,-.6),eR=(-.6,.6,-.6)),
 'shoot':dict(pel=(0,.04,.83),chest=(0,-.05,1.17),sy=-50,head=(6,-4,8),hL=(.07,-.50,1.24),hR=(-.04,-.30,1.22),fL=(.20,-.24,.07),fR=(-.18,.24,.07),ty=(8,-50),eL=(1,0,-1),eR=(-1,.2,-.4)),
 'point':dict(pel=(0,0,.86),chest=(0,-.02,1.2),sy=-22,head=(0,-2,0),hL=(.26,.16,.90),hR=(-.20,-.62,1.28),fL=(.16,.06,.07),fR=(-.15,-.06,.07),ty=(24,-14),eL=(1,.7,0)),
 'crouch':dict(pel=(0,.12,.56),chest=(0,-.08,.86),sy=12,head=(-4,-2,0),hL=(.20,-.30,.60),hR=(-.26,-.26,.62),fL=(.20,-.12,.07),fR=(-.18,.14,.07),ty=(26,-26)),
 'brace':dict(pel=(0,.10,.78),chest=(0,-.04,1.08),sy=0,head=(0,6,0),hL=(.22,-.52,1.16),hR=(-.22,-.52,1.16),fL=(.20,-.12,.07),fR=(-.18,.40,.07),ty=(10,-24),eL=(.9,0,-.8),eR=(-.9,0,-.8)),
}
C=dict(ink='#1b1238',orange='#ff8a3d',ice='#d7fbff',cyan='#49cfe0',violet='#6d2c95',lav='#b9a8ff',banana='#ffe27a',pink='#ff9fd0',mag='#e0218a',blue='#365fc6',navy='#26306e',slate='#4b5680',white='#f2f6ff',steel='#8fa3c4',brown='#6b4030',tan='#e0a27c',fair='#f6c9ad',deep='#8a5238',red='#d8403c',wood='#d9a066',teal='#1f8a94',grey='#c9cfe0',char='#37325c')
CAST={
 'breaker':dict(h=1.80,b=1.14,skin='deep',hair=('swept','ice'),top='char',vest='orange',legs='navy',boots='ink',glove='banana',prop='bar'),
 'splicer':dict(h=1.50,b=.92,skin='fair',hair=('mop','violet'),top='char',poncho='banana',legs='slate',boots='mag',glove='char',prop='deck'),
 'medic':dict(h=1.70,b=.96,skin='tan',hair=('braid','mag'),top='white',coat='cyan',legs='char',boots='white',glove='white',prop='satchel'),
 'captain':dict(h=1.76,b=1.24,skin='fair',hair=('cap','grey'),top='white',coat='navy',legs='ink',boots='ink',glove='white',prop='buttons'),
 'signals':dict(h=1.62,b=.92,skin='brown',hair=('bob','ink'),top='lav',legs='violet',boots='ink',glove=None,prop='headset'),
 'engineer':dict(h=1.64,b=1.26,skin='tan',hair=('mask','brown'),top='blue',legs='blue',boots='brown',glove='orange',prop='wrench'),
}
def noise_fold(P,amp,f=1.):
    return amp*(np.abs(np.sin(P[...,2]*31*f+3.1*np.sin(P[...,0]*17*f+P[...,1]*13*f)))-.5)
def build(name,pose='stand',res=.012,ov=None):
    """-> list of (verts, faces, colourkey, tag). character faces -y, feet on z=0"""
    key=hashlib.md5(json.dumps([name,pose,res,ov,open(__file__).read()],sort_keys=True).encode()).hexdigest(); fn=f'{CACHE}/{key}.npz'
    if os.path.exists(fn):
        z=np.load(fn,allow_pickle=False); m=json.loads(str(z['meta'])); return [(z[f'v{i}'],z[f'f{i}'],c,t) for i,(c,t) in enumerate(m['g'])],m['info']
    ch=CAST[name]; s=ch['h']/1.7; b=ch['b']; p=dict(POSES[pose]); p.update(ov or {})
    S=lambda v:np.asarray(v,np.float32)*s
    pel,chest=S(p['pel']),S(p['chest']); up=chest-pel; up/=np.linalg.norm(up)
    Rs=rot(p['sy']); hip=rot(p['sy']*.25)
    shw=.185*b*s; neck=chest+up*.13*s
    shL=chest+Rs@V(shw,0,0)+up*.055*s; shR=chest-Rs@V(shw,0,0)+up*.055*s
    hL0=pel+hip@V(.088*b*s,0,-.02*s); hR0=pel-hip@V(.088*b*s,0,.02*s)
    elL,hL=ik(shL,S(p['hL']),.285*s,.265*s,p.get('eL',(.7,.9,-.5))); elR,hR=ik(shR,S(p['hR']),.285*s,.265*s,p.get('eR',(-.7,.9,-.5)))
    knL,fL=ik(hL0,S(p['fL'])+V(0,0,.03),.41*s,.40*s,p.get('kL',(.25,-1,0))); knR,fR=ik(hR0,S(p['fR'])+V(0,0,.03),.41*s,.40*s,p.get('kR',(-.25,-1,0)))
    hs=1.0*s**.30*1.22   # heads stay big on small people
    hy,hp,hr=p['head']; RH=rot(hy,hp,hr); hc=neck+up*.05*s+RH@V(0,-.015,.165*hs)
    G=[]; 
    def add(f,pts,pad,col,tag='',r=None):
        m=mesh(f,*bb(pts,pad),r or res)
        if m is not None: G.append((m[0],m[1],col,tag))
    H=lambda P:((P-hc)@RH)/hs       # world->head local
    Hw=lambda q:hc+RH@(V(*q)*hs)    # head local->world
    # head
    def fhead(P):
        q=H(P); d=ell(q,(0,.012,.03),(.132,.150,.142)); d=smin(d,ell(q,(0,-.040,-.075),(.095,.092,.095)),.05); d=smin(d,ell(q,(0,-.088,-.138),(.034,.030,.026)),.045)
        d=smin(d,cone(q,(0,-.140,.0),(0,-.168,-.040),.008,.015),.022)
        for sx in(1,-1): d=smin(d,ell(q,(sx*.134,.012,-.015),(.016,.030,.040)),.01); d=smax(d,-ell(q,(sx*.060,-.172,.012),(.046,.030,.026)),.03)
        return smin(d*hs,cone(P,neck-up*.03*s,hc+RH@V(0,.02,-.09),.058*s*b**.5,.055*s),.02)
    add(fhead,[hc,neck],.27*hs,ch['skin'],'face',min(res,.010))
    # hands
    def hand(a,w,side,fist=True):
        u=(w-a)/np.linalg.norm(w-a); 
        def f(P):
            c=w+u*.048*s; d=ell(P,c,(.058*s,.060*s,.062*s)); d=smin(d,cone(P,c+u*.03*s,c+u*.075*s,.034*s,.026*s),.03); 
            t=c+V(-side*.035,-.035,.01)*s; return smin(d,cone(P,c,t+u*.03*s,.022*s,.018*s),.015)
        return f
    for a,w,sd in((elL,hL,1),(elR,hR,-1)):
        add(hand(a,w,sd),[w],.15*s,ch['glove'] or ch['skin'],'hand')
        if ch['glove']: add(lambda P,a=a,w=w:cone(P,w-(w-a)*.16,w+(w-a)*.04,.060*s,.048*s),[w,a],.1*s,ch['glove'],'cuff')
    # legs
    def flegs(P):
        d=cone(P,hL0,hR0,.105*b*s,.105*b*s,(1,.92,1))
        for h0,k,f in((hL0,knL,fL),(hR0,knR,fR)):
            d=smin(d,smin(cone(P,h0,k,.098*b**.5*s,.068*s),cone(P,k,f,.070*s,.052*s),.03),.045)
        return d+noise_fold(P,.007*s)
    add(flegs,[hL0,hR0,knL,knR,fL,fR],.14*s,ch['legs'],'legs')
    tp=p.get('tp',(0,0))
    for (k,f,ty,t) in((knL,fL,p['ty'][0],tp[0]),(knR,fR,p['ty'][1],tp[1])):
        R=rot(ty,t); 
        def fb(P,f=f,k=k,R=R):
            q=(P-f)@R; d=ell(q,(0,-.085*s,-.035*s),(.058*s,.125*s,.055*s)); d=smin(d,ell(q,(0,.01*s,-.02*s),(.056*s,.066*s,.075*s)),.03)
            d=smin(d,cone(P,f,f+(k-f)*.42,.062*s,.072*s),.03); d=np.maximum(d,-(q[...,2]+.085*s))
            return d
        add(fb,[f,f+(k-f)*.45,f+R@V(0,-.2*s,0)],.13*s,ch['boots'],'boots')
    # torso + sleeves
    def ftop(P):
        d=cone(P,pel+up*.02*s,chest,.122*b*s,.150*b*s,(1,.80,1)); d=smin(d,cone(P,shL,shR,.078*s*b**.5,.078*s*b**.5),.07)
        for a,e,w in((shL,elL,hL),(shR,elR,hR)): d=smin(d,smin(cone(P,a,e,.074*s*b**.6,.058*s*b**.4),cone(P,e,w-(w-e)*.08,.060*s*b**.4,.050*s),.03),.045)
        d=smin(d,cone(P,chest,neck+up*.01*s,.10*s,.066*s),.05)
        return d+noise_fold(P,.0065*s)
    add(ftop,[pel,chest,neck,shL,shR,elL,elR,hL,hR],.2*s,ch['top'],'top')
    tb=lambda q:chest+Rs@(V(*q)*s)   # chest local (+x left, -y front)
    Tq=lambda P:((P-chest)@Rs)/s
    add(lambda P:tor(P,neck-up*.015*s+Rs@V(0,.005*s,0),up+Rs@V(0,-.35,0),.072*s,.028*s),[neck],.15*s,ch.get('vest') or ch.get('poncho') or ch.get('coat') or ch['top'],'collar')
    add(lambda P:tor(P,pel+up*.07*s,up,.124*b*s,.016*s),[pel],.24*s,'ink' if ch['top']!='ink' else 'brown','belt')
    if 'vest' in ch:
        def fv(P):
            q=Tq(P); d=ell(q,(0,0,-.045),(.212*b,.168,.205)); d=d+.011*np.abs(np.cos(q[...,2]*np.pi/.088))-.006
            d=np.maximum(d,-(np.hypot(q[...,0],(q[...,2]-.155))-.085)); d=np.maximum(d,-np.maximum(np.abs(q[...,0])-.008,q[...,1]+.02)); d=np.maximum(d,-.19-q[...,2])
            return np.maximum(d,q[...,2]-.11)*s*.8
        add(fv,[chest,pel],.34*s,ch['vest'],'vest')
        for sx in(1,-1): add(lambda P,sx=sx:np.maximum(box(P,tb((sx*.105,-.14,-.05)),V(.020,.045,.125)*s,Rs,.008),fv(P)-.010*s),[tb((sx*.1,-.16,-.04))],.2*s,'ice','strap')
    def skirt(top,hem,r0,r1,open_,fold,sway=(0,0)):
        ax=lambda t:(pel+up*top*s)[None,:]*(1-t)[...,None]+(np.array([pel[0]+sway[0]*s,pel[1]+sway[1]*s,hem*s],np.float32))[None,:]*t[...,None]
        def f(P):
            z0=(pel+up*top*s)[2]; t=np.clip((z0-P[...,2])/(z0-hem*s),0,1); c0=pel+up*top*s
            tt=t**1.3; cx=c0[0]+(pel[0]+sway[0]*s-c0[0])*tt; cy=c0[1]+(pel[1]+sway[1]*s-c0[1])*tt
            x=P[...,0]-cx; y=(P[...,1]-cy)/.86; th=np.arctan2(x,-y); rr=np.hypot(x,y)
            r=(r0+(r1-r0)*t**.9)*s*b**.8+fold*s*t*np.sin(th*6+1.3)*(.6+.4*np.sin(th*2.7))
            d=np.abs(rr-r)-.011*s; d=np.maximum(d,np.maximum(P[...,2]-z0,hem*s-P[...,2]))
            return np.maximum(d,(open_*(t**.6)*.5+.04-np.abs(th))*rr)*.8
        return f
    if 'coat' in ch:
        sw=p.get('sway',(0,.10)); hem=min(.34,pel[2]/s-.30) if pose in('kneel','crouch') else .36
        hem=max(hem,.06); add(skirt(.12,hem,.135,.27,.75,.030,sw),[pel+V(.4,.45,.2)*s,pel+V(-.4,-.45,-.1)*s,V(pel[0],pel[1],hem*s)],.02,ch['coat'],'coat')
        def fc(P):
            d=ftop(P)-.014*s; q=Tq(P); ux=np.abs(q[...,0])
            d=np.maximum(d,-np.maximum(ux-(.035+.22*np.clip(q[...,2]+.12,0,1)),q[...,1]+.03)*s)
            return d
        add(fc,[pel+up*.02*s,chest,neck-up*.03*s,shL,shR,elL,elR,hL,hR],.16*s,ch['coat'],'coat')
        for sx in(1,-1): add(lambda P,sx=sx:cone(P,tb((sx*.06,-.150,.10)),tb((sx*.055,-.160,-.10)),.030*s,.012*s,(1,.5,1)),[tb((sx*.06,-.15,0))],.2*s,'ice' if name=='medic' else 'violet','lapel')
    if 'poncho' in ch:
        def fp(P):
            z0=neck[2]+.015*s; z1=.50*s+ (0 if pose not in('kneel','crouch') else -.14*s); t=np.clip((z0-P[...,2])/(z0-z1),0,1)
            sw=p.get('sway',(0,.06)); cx=neck[0]*(1-t)+(pel[0]+sw[0]*s)*t; cy=neck[1]*(1-t)+(pel[1]+sw[1]*s)*t
            x=P[...,0]-cx; y=(P[...,1]-cy)/.84; th=np.arctan2(x,-y); rr=np.hypot(x,y)
            r=(.072+.265*t**.72)*s+.022*s*t*np.sin(th*5+.6)+.012*s*t*np.sin(th*11)
            d=np.abs(rr-r)-.011*s; zh=z1+.035*s*np.cos(th*3); d=np.maximum(d,np.maximum(P[...,2]-z0,zh-P[...,2]))*.75
            for a,e,w in((shL,elL,hL),(shR,elR,hR)): d=smin(d,cone(P,a,e+(w-e)*.35,.088*s,.105*s),.05); d=np.maximum(d,-cone(P,e,w,.066*s,.085*s))
            return d
        add(fp,[neck,V(.36,.36,.36)*s,V(-.36,-.36,.5)*s,elL,elR,hL,hR],.06*s,ch['poncho'],'poncho')
        add(lambda P:np.maximum(ell(P,neck+up*.03*s+Rs@V(0,.115*s,.0),(.15*s,.10*s,.12*s)),-ell(P,neck+up*.075*s+Rs@V(0,.04*s,0),(.115*s,.105*s,.12*s))),[neck],.28*s,ch['poncho'],'hood')
        add(lambda P:box(P,tb((0,-.185,-.02)),V(.016,.014,.10)*s,Rs,.006),[tb((0,-.18,-.02))],.16*s,'violet','toggle')
    # hair
    style,hcol=ch['hair']
    def capd(q,r=.012,cut=(0,-.185,-.075),cr=(.128,.135,.150)):
        return smax(ell(q,(0,.014,.036),(.132+r,.150+r,.144+r)),-ell(q,cut,cr),.02)
    def locks(L,base=None,k=.018):
        def f(P):
            q=H(P); d=base(q) if base else None
            for pts in L:
                for i in range(len(pts)-1):
                    (a,ra),(b2,rb)=pts[i],pts[i+1]; e=cone(q,a,b2,ra,rb); d=e if d is None else smin(d,e,k)
            return d*hs
        return f
    hp_=[Hw((0,0,.05))]
    if style=='swept':
        L=[]
        for i,(x,zz) in enumerate([(-.10,.11),(-.055,.15),(0,.165),(.055,.155),(.10,.12)]):
            L.append([((x,-.08,zz),.050),((x*1.15+.03,-.10+.03*abs(i-2),zz+.075),.040),((x*1.2+.09,-.03,zz+.115),.004)])
            L.append([((x,.03,zz+.02),.055),((x*1.1+.03,.08,zz+.065),.038),((x*1.1+.08,.16,zz+.06),.004)])
        for sx in(1,-1): L.append([((sx*.135,-.02,.06),.028),((sx*.146,-.035,-.02),.018),((sx*.140,-.045,-.06),.003)])
        L.append([((0,.15,.02),.06),((0,.19,-.05),.035),((.02,.21,-.10),.004)])
        add(locks(L,lambda q:capd(q,.008,(0,-.17,-.09),(.15,.14,.17))),hp_,.36*hs,hcol,'hair')
    if style=='mop':
        L=[]
        for i,x in enumerate(np.linspace(-.12,.12,6)): L.append([((x*.8,-.09,.15),.045),((x,-.165,.085),.036),((x*1.1+.012,-.172,.028+.012*(i%2)),.005)])
        for th in np.linspace(60,300,9):
            a=np.radians(th); L.append([((.12*np.sin(a),-.125*np.cos(a)+.01,.07),.05),((.165*np.sin(a),-.175*np.cos(a)+.01,-.02),.042),((.175*np.sin(a),-.19*np.cos(a)+.01,-.10),.006)])
        L.append([((0,0,.17),.03),((.02,.0,.225),.018),((.06,-.01,.245),.003)])
        add(locks(L,lambda q:capd(q,.016)),hp_,.34*hs,hcol,'hair')
        for sx in(1,-1):
            add(lambda P,sx=sx:tor(H(P),(sx*.056,-.168,.108),(sx*.2,-1,.45),.040,.012)*hs,hp_,.3*hs,'orange','goggle',min(res,.009)); add(lambda P,sx=sx:ell(H(P),(sx*.056,-.166,.107),(.036,.018,.036))*hs,hp_,.3*hs,'cyan','lens',min(res,.009))
    if style=='braid':
        L=[[((x,-.07,.155),.045),((x*1.5-.02,-.155,.09),.030),((x*1.9-.03,-.155,.02),.004)] for x in(-.07,-.03,.03)]
        L+=[[((.06,-.06,.15),.05),((.125,-.125,.07),.032),((.142,-.085,-.06),.020),((.135,-.07,-.17),.003)],[((-.07,-.05,.15),.05),((-.138,-.10,.04),.028),((-.142,-.075,-.10),.004)]]
        add(locks(L,lambda q:capd(q,.014,(0,-.18,-.085),(.135,.135,.155))),hp_,.34*hs,hcol,'hair')
        sw=p.get('sway',(0,.08)); B=[]; st=Hw((0,.165,-.03)); 
        for i in range(8):
            t=i/7; B.append(st+V(sw[0]*t*1.6+.03*np.sin(t*5),.045+.05*t+sw[1]*1.6*t*t,-.50*t)*s)
        def fbr(P):
            d=1e9
            for i,c in enumerate(B): d=smin(d,ell(P,c+V(.014*(-1)**i,0,0)*s,V(.050-.016*i/7,.042-.014*i/7,.048)*s),.008)
            return d
        add(fbr,B,.1*s,hcol,'hair'); add(lambda P:tor(P,B[-1]-V(0,0,.02)*s,(0,0,1),.026*s,.013*s),[B[-1]],.07*s,'banana','tie')
    if style=='bob':
        def fbob(q):
            d=smax(ell(q,(0,.018,.02),(.158,.172,.168)),-box(q,(0,-.20,-.085),(.092,.16,.125),None,.04),.015)
            d2=smax(cone(q,(0,.03,.0),(0,.03,-.10),.165,.158),-box(q,(0,-.20,-.085),(.100,.16,.145),None,.04),.015); return smax(smin(d,d2,.02),-(q[...,2]+.135),.02)
        add(lambda P:fbob(H(P))*hs,hp_,.32*hs,hcol,'hair')
        add(lambda P:np.maximum(tor(H(P),(0,.012,.02),(0,1,0),.180,.013),-(H(P)[...,2]+.02))*hs,hp_,.34*hs,'steel','headset')
        for sx in(1,-1): add(lambda P,sx=sx:cyl(H(P),(sx*.155,.01,-.015),(sx*.198,.01,-.015),.050,.012)*hs,hp_,.34*hs,'orange' if sx>0 else 'orange','headset')
        add(lambda P:np.minimum(cone(H(P),(.185,-.02,-.04),(.09,-.185,-.11),.008,.007),ell(H(P),(.075,-.19,-.112),(.022,.014,.014)))*hs,hp_,.34*hs,'steel','mic',min(res,.009))
        add(lambda P:cone(H(P),(-.185,.01,.02),(-.215,.03,.27),.009,.004)*hs,[Hw((-.2,.02,.15))],.2*hs,'steel','aerial',min(res,.009))
    if style=='cap':
        add(lambda P:np.minimum(cyl(H(P),(0,.01,.095),(0,.02,.150),.160,.012),smax(ell(H(P),(0,.02,.175),(.205,.205,.060)),-(H(P)[...,2]-.135),.01))*hs,hp_,.36*hs,'white','cap')
        add(lambda P:cyl(H(P),(0,.01,.088),(0,.012,.126),.166,.008)*hs,hp_,.36*hs,'ink','band')
        add(lambda P:np.maximum(ell(H(P),(0,-.135,.070),(.130,.105,.022)),H(P)[...,1]+.09)*hs,hp_,.36*hs,'ink','peak'); add(lambda P:ell(H(P),(0,-.175,.125),(.030,.012,.030))*hs,hp_,.36*hs,'orange','badge')
        L=[[((x,-.10,-.085),.040),((x*1.12,-.155,-.155),.040),((x*.75,-.165,-.235+.5*abs(x)),.008)] for x in(-.085,-.045,0,.045,.085)]
        L+=[[((sx*.118,.0,-.03),.030),((sx*.112,-.07,-.10),.040)] for sx in(1,-1)]+[[((0,-.165,-.068),.018),((sx*.065,-.158,-.085),.016),((sx*.095,-.145,-.10),.003)] for sx in(1,-1)]+[[((sx*.12,.05,.06),.04),((sx*.11,.11,-.04),.04)] for sx in(1,-1)]+[[((.08,.13,-.03),.04),((-.08,.13,-.03),.04)]]
        add(locks(L),hp_,.36*hs,hcol,'hair')
    if style=='mask':
        add(locks([[((x,-.09,.125),.038),((x*1.3,-.150,.075),.018),((x*1.4,-.155,.045),.003)] for x in(-.08,-.03,.03,.08)],lambda q:capd(q,.006,(0,-.17,-.075),(.145,.14,.165))),hp_,.3*hs,hcol,'hair')
        Rm=rot(0,62); 
        def fm(P):
            q=(H(P)-V(0,-.05,.18))@Rm; d=smax(ell(q,(0,0,0),(.150,.115,.165)),q[...,1]-.0,.01); d=np.maximum(d,-ell(q,(0,.025,0),(.135,.115,.15))); return d*hs*.8
        add(fm,hp_,.42*hs,'slate','mask'); add(lambda P:box((H(P)-V(0,-.05,.18))@Rm,(0,-.108,.035),(.080,.014,.034),None,.008)*hs,hp_,.42*hs,'orange','mask')
        add(lambda P:tor(H(P),(0,.01,.07),(0,.25,1),.150,.013)*hs,hp_,.3*hs,'slate','mask')
        L=[[((sx*.04,-.155,-.066),.014),((sx*.085,-.145,-.095),.008)] for sx in(1,-1)]; add(locks(L),hp_,.25*hs,hcol,'tache',min(res,.009))
    # props
    pr=ch['prop']; info={}
    ax=lambda a,b:(b-a)/np.linalg.norm(b-a)
    if pr=='bar' and (pose=='shoot' or p.get('gun')):   # a harpoon gun when she has to shoot
        d=ax(hR,hL) if pose=='shoot' and p.get('gun',1)!=2 else ax(elR,hR+V(0,0,.02)*s); up_=np.cross(Rs@V(1,0,0),d); up_/=np.linalg.norm(up_); up_*=1 if up_[2]>0 else -1; c=hR+up_*.06*s; m1=c+d*.10*s; e=c+d*.62*s
        add(lambda P:np.minimum(cyl(P,c-d*.06*s,e,.026*s),smin(cone(P,c-d*.04*s,c-d*.26*s-up_*.05*s,.030*s,.045*s),cone(P,c,hR-up_*.02*s,.028*s,.024*s),.02)),[c,e,c-d*.3*s],.1*s,'char','prop'); add(lambda P:cyl(P,c+d*.04*s-up_*.06*s,c+d*.30*s-up_*.06*s,.034*s),[c+d*.17*s],.22*s,'orange','prop')
        add(lambda P:np.minimum(cone(P,e,e+d*.16*s,.012*s,.012*s),cone(P,e+d*.12*s,e+d*.24*s,.040*s,.003*s)),[e,e+d*.24*s],.07*s,'steel','prop'); pr=''
    if pr=='bar':
        if pose in('swing','brace','shoot'): d=ax(hR,hL); a=hR-d*.22*s; e=hL+d*.50*s
        else: d=ax(V(0,0,0),V(.10,-.05,1)) if pose!='run' else ax(V(0,0,0),V(.1,-1,.35)); c=hR+(hR-elR)/np.linalg.norm(hR-elR)*.05*s; a=c-d*.42*s; e=c+d*.62*s
        sd=np.cross(d,V(0,0,1) if abs(d[2])<.9 else V(0,1,0)); sd/=np.linalg.norm(sd)
        add(lambda P:cyl(P,a,e,.018*s),[a,e],.08*s,'steel','prop')
        add(lambda P:smin(cone(P,e-d*.03*s,e+sd*.17*s+d*.02*s,.034*s,.010*s),cone(P,e-d*.02*s,e-sd*.09*s+d*.07*s,.032*s,.016*s),.02),[e],.24*s,'red','prop'); add(lambda P:smin(cone(P,a,a-d*.10*s+sd*.045*s,.022*s,.008*s),cone(P,a,a-d*.10*s-sd*.045*s,.022*s,.008*s),.01),[a],.17*s,'red','prop')
    if pr=='deck':
        if pose not in('run','stagger','reach'):
            c=(hL+hR)/2+V(0,-.05,.03)*s if pose=='type' else hR+V(0,-.06,.04)*s; R=rot(0,-35)
            if pose!='type': add(lambda P:box(P,c,V(.085,.014,.062)*s,R,.010),[c],.15*s,'char','prop'); add(lambda P:box(P,c+R@V(0,-.016,.006)*s,V(.066,.004,.040)*s,R,.003),[c],.12*s,'cyan','screen',min(res,.009))
        bk=tb((0,.23,-.05)); bn=Rs@V(1,0,0)
        add(lambda P:np.minimum(cyl(P,bk-bn*.095*s,bk-bn*.070*s,.135*s),cyl(P,bk+bn*.070*s,bk+bn*.095*s,.135*s)),[bk],.24*s,'char','spool'); add(lambda P:cyl(P,bk-bn*.07*s,bk+bn*.07*s,.105*s)+.006*np.abs(np.sin(((P-bk)@bn)*190/s)),[bk],.22*s,'mag','cable')
    if pr=='satchel':
        c=pel+hip@V(.20*b,-.06,-.03)*s; R=rot(60); add(lambda P:box(P,c,V(.115,.045,.085)*s,R,.022),[c],.2*s,'orange','bag'); add(lambda P:box(P,c+R@V(0,-.044,.02)*s,V(.105,.010,.052)*s,R,.008),[c],.2*s,'banana','bag')
        add(lambda P:np.minimum(cone(P,c+V(0,0,.07)*s,tb((-.02,-.165,-.02)),.013*s,.013*s),cone(P,tb((-.02,-.165,-.02)),shR+up*.065*s,.013*s,.013*s)),[c,shR,chest],.22*s,'orange','bag')
    if pr=='buttons':
        for sx in(1,-1):
            for z in(.03,-.06,-.15): add(lambda P,sx=sx,z=z:ell(P,tb((sx*.085*b,-.150*b-.004,z)),V(.016,.012,.016)*s),[tb((sx*.085*b,-.15*b,z))],.04*s,'banana','button',min(res,.008))
            add(lambda P,sx=sx:box(P,(shL if sx>0 else shR)+up*.078*s,V(.065,.05,.012)*s,Rs,.01),[shL if sx>0 else shR],.16*s,'banana','epaulette')
    if pr=='wrench':
        d=ax(elR,hR) if pose in('reach','point') else ax(V(0,0,0),V(-.15,-.45,.8)); c=hR+ax(elR,hR)*.05*s; a=c-d*.10*s; e=c+d*.34*s; sd=np.cross(d,V(1,0,0)); sd/=np.linalg.norm(sd)
        add(lambda P:np.minimum(cone(P,a,e,.020*s,.022*s),np.maximum(ell(P,e+d*.04*s,(.062*s,)*3),-cone(P,e+d*.04*s,e+d*.15*s,.028*s,.034*s))),[a,e],.14*s,'steel','prop')
        add(lambda P:box(P,tb((0,-.14*b,-.03)),V(.10,.016,.12)*s,Rs,.012),[tb((0,-.15,-.03))],.2*s,'navy','bib')
    info=dict(head=hc.tolist(),RH=RH.tolist(),hs=float(hs),chest=chest.tolist(),height=ch['h'],hR=hR.tolist(),hL=hL.tolist())
    np.savez(fn,meta=json.dumps(dict(g=[(c,t) for _,_,c,t in G],info=info)),**{f'v{i}':g[0] for i,g in enumerate(G)},**{f'f{i}':g[1] for i,g in enumerate(G)})
    return G,info
def doll(pose='stand',band='orange',res=.012,h=1.62,ov=None):
    """Artist's lay figure on a disc, posed by the same skeleton."""
    s=h/1.7; p=dict(POSES[pose]); p.update(ov or {}); S=lambda v:np.asarray(v,np.float32)*s
    pel,chest=S(p['pel']),S(p['chest']); up=chest-pel; up/=np.linalg.norm(up); Rs=rot(p['sy']); hip=rot(p['sy']*.25); neck=chest+up*.14*s
    shL=chest+Rs@V(.185*s,0,0)+up*.05*s; shR=chest-Rs@V(.185*s,0,0)+up*.05*s; hL0=pel+hip@V(.085*s,0,-.03*s); hR0=pel-hip@V(.085*s,0,.03*s)
    elL,hL=ik(shL,S(p['hL']),.285*s,.265*s,p.get('eL',(.7,.9,-.5)));elR,hR=ik(shR,S(p['hR']),.285*s,.265*s,p.get('eR',(-.7,.9,-.5)))
    knL,fL=ik(hL0,S(p['fL'])+V(0,0,.03),.41*s,.40*s,(.25,-1,0));knR,fR=ik(hR0,S(p['fR'])+V(0,0,.03),.41*s,.40*s,p.get('kR',(-.25,-1,0)))
    RH=rot(*p['head']); hc=neck+up*.04*s+RH@V(0,-.01,.15); G=[]
    def add(f,pts,pad,c,t=''):
        m=mesh(f,*bb(pts,pad),res); 
        if m: G.append((m[0],m[1],c,t))
    q=lambda P:(P-hc)@RH
    add(lambda P:smin(ell(q(P),(0,0,.02),(.115,.135,.15)),ell(q(P),(0,-.03,-.07),(.08,.09,.09)),.05),[hc],.22,'wood','head')
    Tq=lambda P:((P-chest)@Rs)/s
    add(lambda P:smin(ell(Tq(P),(0,0,.0),(.175,.115,.135)),ell(Tq(P),(0,0,-.10),(.12,.09,.08)),.05)*s,[chest],.3*s,band,'body'); add(lambda P:ell(P,pel+V(0,0,.0),V(.145,.105,.105)*s),[pel],.2*s,'wood','body'); add(lambda P:ell(P,(pel*.55+chest*.45),V(.085,.075,.085)*s),[(pel+chest)/2],.2*s,'wood','body')
    def seg(a,b,r0,r1,g=.10):
        d=b-a; a1,b1=a+d*g,b-d*g; m=(a1+b1)/2
        add(lambda P:smin(cone(P,a1,m,r0*.75,r0),cone(P,m,b1,r0,r1*.8),.02),[a,b],.09*s,'wood','limb')
    for a,e,w in((shL,elL,hL),(shR,elR,hR)): seg(a,e,.055*s,.045*s); seg(e,w,.047*s,.036*s); add(lambda P,w=w,e=e:ell(P,w+(w-e)*.16,V(.034,.040,.058)*s),[w],.14*s,'wood','hand')
    for a,k,f,t in((hL0,knL,fL,p['ty'][0]),(hR0,knR,fR,p['ty'][1])): 
        seg(a,k,.075*s,.052*s); seg(k,f,.058*s,.040*s); R=rot(t); add(lambda P,f=f,R=R:np.maximum(ell((P-f)@R,(0,-.05*s,-.04*s),V(.048,.115,.05)*s),-(P[...,2]-.012)),[f],.2*s,'wood','foot')
    J=[shL,shR,elL,elR,knL,knR,hL0,hR0,fL,fR,hL,hR,neck]
    add(lambda P:np.minimum.reduce([ell(P,j,(r*s,)*3) for j,r in zip(J,[.048,.048,.038,.038,.048,.048,.06,.06,.034,.034,.028,.028,.045])]),J,.08*s,'brown','joint')
    add(lambda P:tor(q(P),(0,0,.055),(0,0,1),.122,.013),[hc],.2,band,'band')
    return G,dict(head=hc.tolist(),RH=RH.tolist(),hs=1.,chest=chest.tolist(),height=h)
if __name__=='__main__':
    import time; t=time.time(); g,i=build('breaker','hero'); print(len(g),sum(len(x[1]) for x in g),time.time()-t)
