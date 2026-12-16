"""Palettes as data, one printer. Every picture = material ids + light + lines; a palette says which inks, and how much paint against how much hatching."""
from ink import *
import cast,importlib
from p4 import kuwa,grain
def themes():
    import ast,re
    out={}
    for f in('s1','s4','s5'):
        s=open(f'./{f}.py').read(); m=re.search(r'^T=dict\((.*?)\)$',s,re.M); out[f]=eval('dict('+m.group(1)+')')
    return out
TH=themes()
def lab(c): return cv2.cvtColor(np.clip(c,0,1).astype('f4').reshape(-1,1,3),cv2.COLOR_RGB2LAB).reshape(-1,3)
class Pal:
    def __init__(s,key,name,inks,shade,high,cast_,set_,warm=None,cold=None,paint=0.,sea=('ink','ink','ink'),hij=None,crew=None,note='',ui=None,level=(.16,.42,1.7),exp=1.,back=None,push=.34,setline=.55,seth=.75):
        s.key,s.name,s.inks,s.N=key,name,inks,list(inks); s.ix={k:i for i,k in enumerate(s.N)}; s.P=np.stack([hx(inks[k]) for k in s.N]); s.shade,s.high,s.cast,s.set=shade,high,cast_,set_; s.warm,s.cold,s.paint,s.sea,s.hij,s.crew,s.note,s.ui,s.level,s.exp=warm,cold,paint,sea,hij,crew,note,ui or {},level,exp; s._l={}; s.back,s.push,s.setline,s.seth=back,push,setline,seth; s.B=s.P*(1-push)+(hx(back) if back else s.P[s.ix[sea[1]]])*push
        s.SH=np.array([s.ix[shade.get(k,k)] for k in s.N]); s.DP=np.array([s.ix[shade.get(shade.get(k,k),shade.get(k,k))] for k in s.N]); s.HI=np.array([s.ix[high.get(k,k)] for k in s.N])
    def lut(s,kind):
        if kind not in s._l:
            src=s.cast if kind=='cast' else s.set; base=cast.C if kind=='cast' else TH[kind]; ks=[k for k in src if k in base and isinstance(base[k],str)]; K=lab(np.stack([hx(base[k]) for k in ks])); t=np.array([s.ix[src[k]] for k in ks])
            g=(np.stack(np.meshgrid(*[np.arange(40)]*3,indexing='ij'),-1).reshape(-1,3)+.5)/40; L=lab(g); s._l[kind]=t[((L[:,None]-K[None])**2).sum(-1).argmin(1)].reshape(40,40,40).astype('uint8')
        return s._l[kind]
    def q(s,A,kind): v=np.clip(A*40,0,39).astype(int); return s.lut(kind)[v[...,0],v[...,1],v[...,2]]
def hatch(shape,ang,pitch):
    h,w=shape; y,x=np.mgrid[0:h,0:w].astype('f4'); a=np.radians(ang); return .5+.5*np.cos(2*np.pi*(-x*np.sin(a)+y*np.cos(a))/pitch)
def cross(n,d,k,p=8.5):
    """ink coverage for darkness d, as cross-hatching that turns with the surface"""
    h,w=d.shape; ax=np.argmax(np.abs(n),-1); out=np.zeros((h,w),'f4'); p=p*k
    for i,(a,b) in enumerate(((-28,40),(62,-12),(-74,18))):
        m=ax==i
        if not m.any(): continue
        g1,g2=hatch((h,w),a,p),hatch((h,w),b,p); i1=np.clip((g1-(1-np.clip(d*1.15,0,1)*.92))*p*.8+.5,0,1); i2=np.clip((g2-(1-np.clip(d*2-.95,0,1)*.80))*p*.8+.5,0,1); out=np.where(m,np.maximum(i1,i2),out)
    return out
def look(P,pal,k=1.,theme='s1',gain=1.,fd=(-.45,-.75,.5),cold=None,lo=.02,span=6.2,outline=True,sea=True,sides=False,dark=0.,albw=.45):
    h,w=P['z'].shape; fig=P['oi']>.5; L=lightcol(P)*gain*pal.exp; l=cv2.GaussianBlur(lum(L).astype('f4'),(0,0),1.6*k); A=l2s(P['alb']); R=pal.P; Q=pal.B; dk=R[0]
    qs=pal.q(A,theme); qc=pal.q(A,'cast'); fl=figlight(P,fd)
    hue=cv2.GaussianBlur(((L[...,2]-L[...,0])/np.maximum(lum(L),.02)).astype('f4'),(0,0),6*k); c_=(hue>.12) if cold is None else np.full((h,w),bool(cold))
    if pal.paint<1: # printed
        if pal.warm:
            v=np.clip(np.log2(np.maximum(l,1e-3)/lo)/span,0,1)*((1-albw)+albw*np.clip(lum(A)/.55,.3,1.15)); e=np.clip(v,0,.999)*5; f=np.floor(e).astype(int); t=1-cross(P['n'],1-np.clip((e-f-.12)/.76,0,1),k)
            W=np.array([pal.ix[x] for x in pal.warm]); C=np.array([pal.ix[x] for x in pal.cold]); a=np.where(c_,C[f],W[f]); f2=np.minimum(f+1,5); b=np.where(c_,C[f2],W[f2]); t=1-(1-t)*(1-(1-pal.seth)*.5); c=Q[a]*(1-t[...,None])+Q[b]*t[...,None]
        else:
            t0,t1,t2=pal.level; g=np.log2(np.maximum(l,1e-3)); B=lambda a,b:np.clip((g-np.log2(a))/(np.log2(b)-np.log2(a)),0,1)
            m0,m1,m2=B(t0*.45,t0*1.7),B(t1*.55,t1*1.7),B(t2*.7,t2*2.4); D,S,M,H=Q[pal.DP[qs]],Q[pal.SH[qs]],Q[qs],Q[pal.HI[qs]]; D=np.where((m0<.02)[...,None],D*.8+dk*.2,D); S=S*.8+M*.2
            X=lambda m:(1-cross(P['n'],1-m,k))[...,None]; c=D+(S-D)*X(m0); c=c+(M-c)*X(m1); c=c+(H-c)*X(m2)*.9
        turn=np.clip((.66-fl)/.18,0,1)*(fl>.48); g=hatch((h,w),38,7.5*k); hh=np.clip((g-(1-turn*.75))*6*k+.5,0,1)[...,None]; s1,s0=step(fl,.48,.02),step(fl,.17,.02)
        Bc,Sc,Dc=R[qc],R[pal.SH[qc]],R[pal.DP[qc]]; cf=Dc+(Sc-Dc)*s0; cf=cf+(Bc-cf)*s1; cf=cf*(1-hh)+Sc*hh; pr=np.where(fig[...,None],cf,c)
    if pal.paint>0: # painted: the same inks as pigment, light does the mixing
        G=grain(h,w); q=np.clip(l,0,1.6); n=5; e=q*n+G*.16; f=np.floor(e); l2=(f+np.clip((e-f-.5)/.16+.5,0,1))/n; L2=L*((.35*q+.65*l2)/np.maximum(q,.02))[...,None]; amb=s2l(R[pal.ix[pal.sea[1]]])*.36; Al=s2l(np.where(fig[...,None],R[qc],Q[qs]))
        warm=s2l(np.array([1.,.93,.78])); cc=Al*(L2*1.0*np.where(c_[...,None],1.,warm)+amb); cf=Al*(.30+.75*step(fl,.50,.05))*(.55+.45*np.clip(L,.35,1.1)); cc=l2s(np.where(fig[...,None],cf,cc)); cc=kuwa(cc.astype('f4'),max(2,int(6*k)))
        sh=np.clip((.42-l)/.34,0,1)*~fig; cc=cc*(1-(cross(P['n'],sh*.62,k)*np.clip(G*.4+.85,0,1))[...,None]*.42); cc=np.clip(cc*(1+G[...,None]*.028),0,1); c=cc if pal.paint>=1 else pr*(1-pal.paint)+cc*pal.paint
    else: c=pr
    em=lum(P['em'])>.05; eh=P['em'][...,2]>P['em'][...,0]*1.02; hi=pal.ui; c=np.where(em[...,None],np.where(eh[...,None],hx(hi['screen']),hx(hi['light'])),c)
    if dark: c=c*(1-dark)+dk*dark
    f7=cv2.dilate(fig.astype('uint8'),np.ones((7,7)))>0; sl=lines(P,3.0*k,1.3*k); fl_=lines(P,6.4*k,2.4*k,n_th=.15,mat=True); ink=np.where(f7,fl_,sl)[...,None]; dim=(np.clip((.055-l)/.05,0,1)*(~fig))[...,None]; soft=dk*pal.setline+pal.B[pal.ix[pal.sea[1]]]*(1-pal.setline); li=np.where(f7[...,None],dk,soft*(1-dim)+pal.B[pal.ix[pal.sea[2]]]*.8*dim)
    if sea: al=P['a'][...,None]; c=c*al+seaback(h,w,k,pal)*(1-al)
    c=c*(1-ink)+li*ink
    if outline:
        rim=lambda i:(pal.hij if i<3.5 else pal.crew) if sides else hi['rim']
        for i in np.unique(P['oi'].round()):
            if i<.5: continue
            m=P['oi'].round()==i; d=cv2.distanceTransform((~m).astype('uint8'),cv2.DIST_L2,5); o=(np.clip(10.5*k-d+.5,0,1)*(~fig))[...,None]; c=c*(1-o)+hx(rim(i))*o
        o=lines(dict(P,z=P['z']*0+1,n=P['n']*0+1),6.*k,0,mat=False)[...,None]*f7[...,None]; c=c*(1-o)+dk*o
    return np.clip(c,0,1).astype('f4')
def seaback(h,w,k,pal):
    y,x=np.mgrid[0:h,0:w].astype('f4'); v=(1-y/h)*2.0; f=np.floor(v).astype(int).clip(0,1); g=hatch((h,w),-8,9*k); m=np.clip((g-(1-(v-f)*.9))*6*k+.5,0,1)[...,None]; R=np.stack([pal.P[pal.ix[x]] for x in pal.sea]); return R[f]*(1-m)+R[np.minimum(f+1,2)]*m
def peel(P0,P1,P2,pal,k=1.,theme='s4',cx=.50,cy_=.50,rx=.37,ry=.40,**kw):
    """The follow camera: the hull dissolves around whoever you're with; people behind things show as hatched shapes in their side's colour."""
    a,b=look(P0,pal,k,theme,**kw),look(P1,pal,k,theme,**kw); h,w=a.shape[:2]; y,x=np.mgrid[0:h,0:w].astype('f4'); u=(x/w-cx)/rx; v=(y/h-cy_)/ry; m=np.clip((1.10-np.sqrt(u*u+v*v))/.26,0,1); dt=dither(m*m*(3-2*m),max(2,int(6*k)))[...,None]; c=a*(1-dt)+b*dt
    hid=(P2['oi']>.5)&(np.abs(P1['oi'].round()-P2['oi'].round())>.5); hd=cv2.morphologyEx(hid.astype('uint8'),cv2.MORPH_OPEN,np.ones((3,3)))>0
    col=np.where((P2['oi'].round()<3.5)[...,None],hx(pal.hij),hx(pal.crew)); H=hd[...,None]*(.30+.45*halftone((h,w),np.full((h,w),.5,'f4'),10*k,45,line=True)[...,None]); c=c*(1-H)+col*H; e=lines(P2,5*k,0)[...,None]*cv2.dilate(hd.astype('uint8'),np.ones((3,3)))[...,None]; return (c*(1-e)+col*e).astype('f4')
SK=dict(umber='#7f4632',tan='#dd9b73',fair='#f8cfb3')
def mk(d): return {**d,'tan':'tan','brown':'umber','deep':'umber','fair':'fair'}
QUIET=1
SETK='hull keel wall wain cap floora floorc floorb sill frame door metal pipe accent accent2 console screen lampcol wood paper cloth dark core algae leaf tank water foam ok no'.split()
PALS={}
def add(p): PALS[p.key]=p
I1=dict(ink='#14123a',abyss='#2b2c72',plum='#5d2a70',sea='#2a78ac',shallows='#62c6d8',foam='#c6eff4',paper='#f7faff',lamp='#ffe27a',flame='#ff9440',alarm='#e5383b',**SK)
add(Pal('fire','Fire and sea',I1,dict(abyss='ink',plum='abyss',sea='abyss',shallows='sea',foam='shallows',paper='foam',lamp='flame',flame='plum',alarm='plum',umber='plum',tan='umber',fair='tan'),{},
 mk(dict(orange='flame',ice='foam',cyan='paper',violet='plum',lav='shallows',banana='lamp',mag='flame',blue='sea',navy='abyss',slate='sea',white='paper',steel='foam',red='alarm',wood='tan',teal='sea',grey='foam',char='abyss',ink='ink')),{k:'paper' for k in SETK},
 warm=['ink','abyss','sea','shallows','foam','paper'],cold=['ink','abyss','abyss','sea','shallows','foam'],sea=('ink','abyss','sea'),back='#6f9cc4',push=.38,hij='#ff9440',crew='#62c6d8',ui=dict(rim='#f7faff',screen='#c6eff4',light='#f7faff',ground='#f7faff',text='#14123a',accent='#ff9440',pick='#ffe27a',bar='#14123a')))
I4=dict(ink='#17211f',navy='#24344c',pine='#1c4a4a',teal='#2c7470',sage='#93b59d',cream='#f3e9cc',brass='#e3ad45',ember='#ea8630',rust='#c9552c',alarm='#e2341d',wood='#b08a63',walnut='#5b3822',mint='#a4efcb',blue='#3f84b8',umber='#7a4630',tan='#d9986c',fair='#f3c8a4')
S4=dict(hull='teal',keel='pine',wall='cream',wain='teal',cap='sage',floora='wood',floorc='wood',floorb='walnut',sill='wood',frame='pine',door='sage',metal='sage',pipe='teal',accent='sage',accent2='wood',console='pine',screen='mint',lampcol='cream',ok='mint',no='walnut',wood='wood',paper='cream',cloth='walnut',dark='ink',core='cream',algae='sage',leaf='pine',tank='sage',water='teal',foam='cream')
C4=mk(dict(orange='ember',ice='cream',cyan='cream',violet='navy',lav='mint',banana='brass',mag='rust',blue='blue',navy='navy',slate='blue',white='cream',steel='sage',red='alarm',wood='wood',teal='teal',grey='cream',char='navy',ink='ink'))
SH4=dict(navy='ink',pine='ink',teal='pine',sage='teal',cream='sage',brass='rust',ember='rust',rust='walnut',alarm='walnut',wood='walnut',walnut='ink',mint='teal',blue='navy',umber='walnut',tan='umber',fair='tan')
U4=dict(rim='#f8f0d8',screen='#a4efcb',light='#f3e9cc',ground='#f3e9cc',text='#17211f',accent='#e2341d',pick='#e0a53c',bar='#1c4a4a')
for k_,n_,pt,ex in(('tide','Brass and tide, hatched',0.,1.5),('tideh','Brass and tide, half painted',.5,1.6),('tidep','Brass and tide, painted',1.,1.75)): add(Pal(k_,n_,I4,SH4,dict(wood='brass',teal='sage',sage='cream'),C4,S4,paint=pt,exp=ex,sea=('ink','pine','teal'),hij='#ffb04a',crew='#a4efcb',ui=U4,back='#6d9a8c',push=.22))
I5=dict(ink='#0d0824',indigo='#241a5e',violet='#4b3399',plum='#8a2f8a',coral='#e6744a',amber='#ffc24a',cream='#fff0c4',aqua='#63dccf',lilac='#b9a2ff',alarm='#ff3f5e',**SK)
add(Pal('night','Night shift',I5,dict(indigo='ink',violet='indigo',plum='indigo',coral='plum',amber='coral',cream='lilac',aqua='violet',lilac='violet',alarm='plum',umber='plum',tan='umber',fair='tan'),{},
 mk(dict(orange='coral',ice='cream',cyan='cream',violet='violet',lav='lilac',banana='amber',mag='coral',blue='violet',navy='indigo',slate='violet',white='cream',steel='lilac',red='alarm',wood='tan',teal='aqua',grey='cream',char='indigo',ink='ink')),{k:'cream' for k in SETK},
 warm=['ink','indigo','violet','lilac','lilac','cream'],cold=['ink','indigo','indigo','violet','aqua','cream'],sea=('ink','indigo','violet'),back='#4b3f8f',push=.42,hij='#ffc24a',crew='#b9a2ff',ui=dict(rim='#fff0c4',screen='#63dccf',light='#fff0c4',ground='#d3c8fb',text='#0d0824',accent='#e6744a',pick='#ffc24a',bar='#241a5e')))
I2=dict(ink='#271452',violet='#6d2c95',iris='#8f7be6',lav='#cdc2ff',ice='#dffaff',white='#ffffff',peach='#ffcf9f',orange='#ff8a3d',cyan='#45c4dc',blue='#3f58bf',alarm='#e0218a',**SK)
add(Pal('nook','Wirenook’s own',I2,dict(violet='ink',iris='violet',lav='iris',ice='lav',white='lav',peach='orange',orange='violet',cyan='blue',blue='ink',alarm='violet',umber='violet',tan='umber',fair='tan'),dict(peach='white',lav='ice',ice='white'),
 mk(dict(orange='orange',ice='ice',cyan='cyan',violet='violet',lav='lav',banana='peach',mag='alarm',blue='blue',navy='ink',slate='iris',white='white',steel='lav',red='alarm',wood='peach',teal='cyan',grey='white',char='blue',ink='ink')),
 dict(hull='cyan',keel='blue',wall='ice',wain='lav',cap='iris',floora='ice',floorc='ice',floorb='iris',sill='iris',frame='iris',door='lav',metal='lav',pipe='iris',accent='iris',accent2='lav',console='iris',screen='ice',lampcol='white',ok='cyan',no='violet',wood='lav',paper='white',cloth='lav',dark='ink',core='white',algae='cyan',leaf='blue',tank='cyan',water='cyan',foam='white'),sea=('ink','blue','iris'),back='#a9a2ee',push=.35,hij='#ff8a3d',crew='#45c4dc',ui=dict(rim='#ffffff',screen='#dffaff',light='#ffffff',ground='#ffffff',text='#271452',accent='#ff8a3d',pick='#ffcf9f',bar='#6d2c95')))
I6=dict(ink='#0f2238',blue='#1f6390',aqua='#86cfc6',sand='#f7e8c8',coral='#f0583a',umber='#7a4033',tan='#dd9b73',fair='#f7cdb0')
add(Pal('five','Five inks',I6,dict(blue='ink',aqua='blue',sand='aqua',coral='ink',umber='ink',tan='umber',fair='tan'),{},
 mk(dict(orange='coral',ice='sand',cyan='sand',violet='ink',lav='aqua',banana='sand',mag='coral',blue='blue',navy='ink',slate='blue',white='sand',steel='aqua',red='coral',wood='tan',teal='blue',grey='sand',char='ink',ink='ink')),{k:'sand' for k in SETK},
 warm=['ink','ink','blue','aqua','sand','sand'],cold=['ink','ink','blue','blue','aqua','sand'],sea=('ink','ink','blue'),back='#5f9aa6',push=.25,hij='#f0583a',crew='#86cfc6',ui=dict(rim='#f7e8c8',screen='#f7e8c8',light='#f7e8c8',ground='#f7e8c8',text='#0f2238',accent='#f0583a',pick='#86cfc6',bar='#0f2238')))
