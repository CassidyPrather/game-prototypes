from ink import *
import sys,os
def grain(h,w,seed=3):
    r=np.random.default_rng(seed); a=cv2.GaussianBlur(r.normal(0,1,(h,w)).astype('f4'),(0,0),1.1); b=cv2.resize(r.normal(0,1,(h//6+1,w//6+1)).astype('f4'),(w,h),interpolation=cv2.INTER_CUBIC); return a/a.std()*.6+b/b.std()*.4
def kuwa(im,r):
    k=(r+1,r+1); best=None; out=None
    for ax,ay in((0,0),(r,0),(0,r),(r,r)):
        m=cv2.blur(im,k,anchor=(ax,ay)); s=(cv2.blur(im*im,k,anchor=(ax,ay))-m*m).sum(-1)
        if best is None: best,out=s,m
        else: q=s<best; best=np.where(q,s,best); out=np.where(q[...,None],m,out)
    return out
def paint(P,k=1.,expo=1.15,figs=True):
    L=lightcol(P)*expo; h,w=L.shape[:2]; G=grain(h,w); l=lum(L); q=np.clip(l,0,1.6); n=5; e=q*n+G*.16; f=np.floor(e); l2=(f+np.clip((e-f-.5)/.16+.5,0,1))/n; L=L*((.35*q+.65*l2)/np.maximum(q,.02))[...,None]
    fig=P['oi']>.5; A=P['alb']; amb=s2l(hx('#2a5560'))*.30; c=A*(L*.92+amb)
    fl=figlight(P,(-.35,-.8,.5)); cf=A*(.30+.75*step(fl,.50,.05))*(.55+.45*np.clip(L,.35,1.1)); c=np.where(fig[...,None],cf,c); c=c+np.clip(P['em'],0,1)*.9; c=l2s(c)
    c=kuwa(c.astype('f4'),max(2,int(7*k))); 
    if figs: pass
    sh=np.clip((.42-l)/.34,0,1)*~fig; H=halftone((h,w),np.full((h,w),.30,'f4'),7.5*k,-32+0,line=True)*np.clip(G*.5+.75,0,1); c=c*(1-(H*sh)[...,None]*.40)
    ink=lines2(P,3.0*k,1.5*k,4.0*k,1.5*k)*np.clip(1.0+G*.28,0,1); c=c*(1-ink[...,None]*.92)+hx('#1b2326')*ink[...,None]*.92
    return np.clip(c*(1+G[...,None]*.028),0,1)
if __name__=='__main__':
    pv=os.environ.get('PREV'); d='prev' if pv else 'render'; o='prev' if pv else 'look'; k=.36 if pv else 1.; r=lambda n:load(f'{d}/{n}.exr')
    for n in sys.argv[1:]:
        if n=='A':
            P0,P1,P2=r('s4a0'),r('s4a1'),r('s4a2'); a,b=paint(P0,k,1.0),paint(P1,k); h,w=a.shape[:2]
            sea=np.clip(1-np.mgrid[0:h,0:w][0].astype('f4')/h,0,1)[...,None]; G=grain(h,w,9); B=hx('#0b2a33')*(1-sea)+hx('#3f8a8a')*sea; B=kuwa((B*(1+.05*G[...,None])).astype('f4'),max(2,int(9*k)))
            A0=P0['a'][...,None]; A1=P1['a'][...,None]; a=a*A0+B*(1-A0); b=b*A1+B*(1-A1)
            x=np.mgrid[0:h,0:w].astype('f4'); u=(x[1]/w-.50)/.37; v=(x[0]/h-.50)/.40; m=np.clip((1.10-np.sqrt(u*u+v*v*1.0))/.26,0,1); dt=dither(m*m*(3-2*m),max(2,int(6*k)))[...,None]
            c=a*(1-dt)+b*dt
            # people the deck hides: flat colour, hatched, outlined
            hid=(P2['oi']>.5)&(np.abs(P1['oi'].round()-P2['oi'].round())>.5); hd=cv2.morphologyEx(hid.astype('uint8'),cv2.MORPH_OPEN,np.ones((3,3)))>0
            col=np.where((P2['oi'].round()<3.5)[...,None],hx('#ffb04a'),hx('#9ff0c8')); ht=halftone((h,w),np.full((h,w),.5,'f4'),10*k,45,line=True)[...,None]
            H=hd[...,None]*(.30+.45*ht); c=c*(1-H)+col*H; Q=dict(P2); e=lines(P2,5*k,0)[...,None]*cv2.dilate(hd.astype('uint8'),np.ones((3,3)))[...,None]; c=c*(1-e)+col*e
        elif n.startswith('s'): c=paint(r(n),k,1.25)
        save(f'{o}/{"s4a" if n=="A" else n}.jpg',c if pv else down(c))
