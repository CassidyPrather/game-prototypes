"""The still pictures of the planning screens, in a palette. python3 stills.py <pal> <outdir> [names]"""
from sheets import *
def coat(p):
    import copy; q=copy.copy(p); q._l={}; q.cast={**p.cast,'teal':p.cast['cyan'],'cyan':p.cast['cyan']}; return q
def ghosted(c,pal,G,k,box=None):
    m=(G['oi']>.5); h,w=m.shape; col=hx(pal.hij); H=(m*(.22+.5*halftone((h,w),np.full((h,w),.5,'f4'),10*k,45,line=True)))[...,None]; c=c*(1-H)+col*H; e=lines(G,5*k,0)[...,None]*cv2.dilate(m.astype('uint8'),np.ones((3,3)))[...,None]; return (c*(1-e)+col*e).astype('f4')
L=lambda n:(lambda f,k:(load(f),k))(*best(n))
def room(pal,ghost=True):
    A=[load(f'render/s4a{i}.exr') for i in range(3)]; c=peel(*A,pal,1.,fd=(-.35,-.8,.5))
    if ghost: g,k=L('pl_ghost'); c=c if g['z'].shape!=c.shape[:2] else ghosted(c,pal,g,1.); c=c if g['z'].shape==c.shape[:2] else ghosted(c,pal,{a:(None if v is None else cv2.resize(v,(c.shape[1],c.shape[0]),interpolation=cv2.INTER_NEAREST)) for a,v in g.items()},1.)
    return c
def wall(pal):
    a,k=L('pl_shoot0'); b,_=L('pl_shoot1'); p,_=L('pl_shoot2'); return peel(a,b,p,pal,k,cx=.60,cy_=.42,rx=.32,ry=.55,fd=(-.2,-.85,.5))
def boat(pal): p,k=L('pl_boat'); return look(p,pal,k*.8,'s4',fd=(-.3,-.85,.4),sides=True,gain=1.3)
def s1(n,fd,**k): return lambda pal: look(load(f'render/{n}.exr'),pal,1.,fd=fd,**k)
J=dict(walk=(lambda p:room(p)[300:1260],2160),pl_engage=(lambda p:look(load('render/s4c.exr'),p,1.,'s4',fd=(.75,-.5,.4)),2000),shoot=(wall,2160),boat=(boat,2160),over=(s1('p1_engage',(.75,-.5,.4)),1400),eye=(s1('p1_eye',(-.2,-.8,.6),outline=False),1800),lock=(s1('p1_lock',(0,-1,0)),700),face_b=(s1('p1_stagger',(-.5,-.6,.5)),1300),face_c=(lambda p:look(load('render/s4b0.exr'),p,1.,'s4',fd=(-.45,-.75,.5)),900),face_k=(lambda p:look(load('render/s4b1.exr'),p,1.,'s4',fd=(.4,-.75,.5)),900),face_m=(lambda p:look(load('render/s4m.exr'),coat(p),1.,'s4',fd=(-.45,-.75,.5)),500),face_h=(lambda p:look(load('render/s4h.exr'),p,1.,'s4',fd=(-.45,-.75,.5)),500))
if __name__=='__main__':
    pal=PALS[sys.argv[1]]; out=sys.argv[2]; os.makedirs(out,exist_ok=True)
    for n in (sys.argv[3:] or J): f,w=J[n]; c=f(pal); c=size(c,min(w,c.shape[1]) if c.shape[1]>700 else w); put(f'{out}/{n}.webp',c,86); print(n,c.shape[:2],os.path.getsize(f'{out}/{n}.webp')//1024,'KB',flush=True)
