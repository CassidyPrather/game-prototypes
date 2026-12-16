import numpy as np, cv2, OpenEXR
def load(p):
    f=OpenEXR.File(p,separate_channels=True); D={}
    for q in f.parts:
        for k,c in q.channels.items(): D[k.replace('ViewLayer.','')]=np.asarray(c.pixels,np.float32)
    g=lambda n,cs='RGB':np.stack([D[f'{n}.{c}'] for c in cs],-1) if f'{n}.{cs[0]}' in D else None
    P=dict(rgb=g('Combined','RGBA'),z=D['Depth.Z'],n=g('Normal','XYZ'),oi=D.get('Object Index.X',D.get('Object Index.V')),mi=D.get('Material Index.X',D.get('Material Index.V')),dd=g('Diffuse Direct'),di=g('Diffuse Indirect'),alb=g('Diffuse Color'),em=g('Emission'))
    if P['n'] is None: P['n']=g('Normal','RGB')
    P['a']=P['rgb'][...,3]; return P
def s2l(c): c=np.asarray(c,np.float32); return np.where(c<=.04045,c/12.92,((c+.055)/1.055)**2.4)
def l2s(c): c=np.clip(c,0,1); return np.where(c<=.0031308,c*12.92,1.055*c**(1/2.4)-.055)
def hx(h): h=h.lstrip('#'); return np.array([int(h[i:i+2],16)/255 for i in(0,2,4)],np.float32)
def lum(c): return c[...,0]*.2126+c[...,1]*.7152+c[...,2]*.0722
def lines(P,w_out=2.6,w_in=1.3,n_th=.55,z_th=.045,mat=True,seed=3,figs=True):
    Al=P['alb']
    """0..1 ink coverage. Heavy round objects that carry an index, light inside."""
    z=np.minimum(P['z'],400); oi=P['oi'].round(); mi=P['mi'].round(); n=P['n']
    def df(a,f):
        e=np.zeros(a.shape[:2],bool); e[:,1:]|=f(a[:,1:],a[:,:-1]); e[1:]|=f(a[1:],a[:-1]); return e
    neq=lambda a,b:np.abs(a-b)>.5
    out=df(oi,neq); zz=df(z,lambda a,b:np.abs(a-b)>z_th*np.minimum(a,b)); nn=df(n,lambda a,b:(a*b).sum(-1)<n_th)&(P['a']>.5); mm=(df(mi,neq)&df(Al,lambda a,b:np.abs(a-b).sum(-1)>.02)) if mat else np.zeros_like(out)
    fig=cv2.dilate((oi>0).astype('uint8'),np.ones((3,3)))>0
    out=out|(zz&~fig)|(df(P['a'],lambda a,b:np.abs(a-b)>.5))
    inn=(nn|mm|zz)
    h,w=z.shape; rng=np.random.default_rng(seed); wob=cv2.resize(rng.random((h//90+2,w//90+2)).astype('f4'),(w,h),interpolation=cv2.INTER_CUBIC)
    do=cv2.distanceTransform((~out).astype('uint8'),cv2.DIST_L2,5); d1=cv2.distanceTransform((~inn).astype('uint8'),cv2.DIST_L2,5)
    a=np.clip(w_out*(.65+.7*wob)-do+.5,0,1); b=np.clip(w_in*(.5+1.*wob)-d1+.5,0,1); return np.maximum(a,b).astype(np.float32)
def light(P,blur=0):
    """Illumination from the denoised beauty, so thresholds come out clean."""
    em=lum(P['em']); A=lum(P['alb']); L=np.maximum(lum(P['rgb'][...,:3])-em,0)/np.maximum(A,.02); L=np.where(A<.004,0,L)
    return cv2.GaussianBlur(L,(0,0),blur) if blur else L
def lightcol(P):
    return np.maximum(P['rgb'][...,:3]-P['em'],0)/np.maximum(P['alb'],.03)
def bluenoise(n=128,seed=1):
    fn=f'./cache/bn{n}.npy'
    import os
    if os.path.exists(fn): return np.load(fn)
    r=np.random.default_rng(seed).random((n,n)).astype('f4')
    for _ in range(40):
        g=cv2.GaussianBlur(np.tile(r,(3,3)),(0,0),1.5)[n:2*n,n:2*n]; r=r-g; o=np.argsort(np.argsort(r.ravel())); r=(o/(n*n)).reshape(n,n).astype('f4')
    np.save(fn,r); return r
def dither(val,dot=2):
    """1 where val beats blue noise, in dot x dot pixels"""
    h,w=val.shape; b=bluenoise(); v=cv2.resize(val,(w//dot,h//dot),interpolation=cv2.INTER_AREA); t=np.tile(b,(v.shape[0]//128+1,v.shape[1]//128+1))[:v.shape[0],:v.shape[1]]
    return cv2.resize((v>t).astype('f4'),(w,h),interpolation=cv2.INTER_NEAREST)
def water(h,w,top,mid,bot,seed=2,rays=.35,ang=18,dot=2,n=5):
    """Dithered sea: banded depth gradient with light shafts"""
    y,x=np.mgrid[0:h,0:w].astype('f4'); t=y/h; rng=np.random.default_rng(seed); u=(x+y*np.tan(np.radians(ang)))/w; r=np.zeros((h,w),'f4')
    for i in range(9): c,s=rng.uniform(-.1,1.4),rng.uniform(.012,.06); r+=np.exp(-((u-c)/s)**2)*rng.uniform(.4,1)
    v=np.clip(1-t*1.05+rays*r*np.clip(1-t*1.2,0,1),0,1); q=v*n; f=np.floor(q); v=(f+dither(q-f,dot))/n
    T,M,B=hx(top),hx(mid),hx(bot); v=v[...,None]; return np.where(v>.5,M+(T-M)*(v-.5)*2,B+(M-B)*v*2)
def step(x,t,s): return np.clip((x-t)/s+.5,0,1)[...,None]
def halftone(shape,val,pitch=9,ang=45,soft=.9,line=False):
    """val 0..1 darkness -> dot coverage"""
    h,w=shape; y,x=np.mgrid[0:h,0:w].astype(np.float32); a=np.radians(ang); u=(x*np.cos(a)+y*np.sin(a))/pitch; v=(-x*np.sin(a)+y*np.cos(a))/pitch
    if line: g=.5+.5*np.cos(2*np.pi*v)
    else: g=.5+.25*(np.cos(2*np.pi*u)+np.cos(2*np.pi*v))
    return np.clip((g-(1-val))*pitch/soft+.5,0,1)
def down(im,k=2): return cv2.resize(im,(im.shape[1]//k,im.shape[0]//k),interpolation=cv2.INTER_AREA)
def save(p,im,q=90):
    im=np.clip(im,0,1); im=(im*255+.5).astype('uint8'); c=im[...,[2,1,0,3]] if im.shape[2]==4 else im[...,::-1]
    cv2.imwrite(p,c,[cv2.IMWRITE_WEBP_QUALITY,q] if p.endswith('webp') else [cv2.IMWRITE_JPEG_QUALITY,q] if p.endswith('jpg') else [])

def figlight(P,d=(-.45,-.75,.5),amb=.0):
    """Cast are drawn like sprites: one key light of their own, whatever the room is doing."""
    d=np.array(d,np.float32); d/=np.linalg.norm(d); return np.clip((P['n']@d)*.5+.5+amb,0,1)
def halo(P,r,col):
    m=(P['oi']>.5).astype('uint8'); d=cv2.distanceTransform(1-m,cv2.DIST_L2,5); a=np.clip(r-d+.5,0,1)*(1-m); return a[...,None],hx(col)
def lines2(P,out=3.,inn=1.4,fout=3.2,finn=1.1,**k):
    """Separate pens for the set and for the cast."""
    A=lines(P,out,inn,**k); Q=dict(P); B=lines(P,fout,finn,n_th=.15,mat=True); f=cv2.dilate((P['oi']>.5).astype('uint8'),np.ones((7,7)))>0; return np.where(f,np.maximum(B,0),A)
