"""Game sheets. Each cell stores ink numbers, not colours, so a palette can be swapped while playing.
 R = ink class (0 none, else 1+index into INKS)  G = light on the figure 0..255  B = line 0..255  A = coverage
 python3 bake.py breaker  -> proto/kit/cast/breaker.png + .json"""
import bl,cast,sys,os,json,math,time,cv2
import numpy as np
from anim import P,mix,run
from ink import load,figlight,lines,l2s
CW,CH,S=176,240,2            # cell, and how much bigger it is rendered
YAW=[0,45,90,135,180]        # the other three are mirrors
TILT=18; TALL=2.15
INKS=['skin_dark','skin_mid','skin_light','ink','white','pale','accent','accent2','cloth','cloth2','hair','metal','tool','glow']
def lerps(a,b,n): return [mix(a,b,i/(n-1)) for i in range(n)]
def walk(p):
    a=2*math.pi*p; y=lambda q:-.24*math.cos(q); z=lambda q:.07+.10*max(0,math.sin(q)); return P('stand',fL=(.10,y(a+math.pi),z(a+math.pi)),fR=(-.10,y(a),z(a)),hL=(.28,-.20*math.cos(a)-.04,.84),hR=(-.28,.20*math.cos(a)-.04,.84),sy=-9*math.cos(a),pel=(0,0,.85+.015*abs(math.sin(a))))
def clips(n):
    g={} if n!='breaker' else dict(gun=1); U=P('stand',hL=(.34,-.16,1.62),hR=(-.34,-.16,1.62),head=(6,4,4),chest=(0,.03,1.2),eL=(1,.3,-.2),eR=(-1,.3,-.2))
    C=dict(idle=[('stand',P('stand')),('stand',P('stand',chest=(0,-.01,1.19),hL=(.30,-.04,.79),hR=(-.30,-.04,.79)))],walk=[('run',walk(i/6)) for i in range(6)],run=[('run',run(i/6)) for i in range(6)],use=[('type',P('type',hL=(.16,-.42,1.07),hR=(-.16,-.42,.99))),('type',P('type',hL=(.16,-.42,.99),hR=(-.16,-.42,1.07)))],
     grab=[('reach',q) for q in lerps(P('run',hR=(-.16,-.40,1.12)),P('reach'),3)],stagger=[('stagger',q) for q in lerps(P('stand'),P('stagger'),3)],brace=[('brace',P('brace'))],crouch=[('crouch',P('crouch'))],kneel=[('kneel',P('kneel'))],point=[('point',P('point'))],hands_up=[('stand',mix(P('stand'),U,.55)),('stand',U)])
    if n=='breaker':
        A=P('swing',hL=(.16,-.16,1.66),hR=(-.02,.20,1.46),chest=(.0,.02,1.15),sy=6,head=(-10,2,-4)); B=P('swing',hL=(.30,-.60,1.12),hR=(-.04,-.34,1.28),chest=(.04,-.22,1.08),sy=52,head=(-24,-10,-8)); C['swing']=[('swing',A),('swing',mix(A,B,.6)),('swing',B),('swing',mix(B,A,.2))]
        C['shoot']=[('shoot',P('shoot')),('shoot',P('shoot',chest=(0,.04,1.17),hL=(.07,-.42,1.30),hR=(-.04,-.20,1.28)))]
    return C
EX=dict(stagger='wide',hands_up='wide',swing='shout',grab='shout',shoot='grit',brace='grit',run='look')
def klass(name,A,mat_names):
    pass
def main(n,only=None):
    R=f'./proto/kit/cast'; os.makedirs(R,exist_ok=True); C=clips(n); bl.reset(); bl.world('#ffffff',1.); import bpy
    e=math.radians(TILT); d=6; c=bl.camera((0,-d*math.cos(e),.92+d*math.sin(e)),(0,0,.92),ortho=TALL); c.data.sensor_fit='VERTICAL'; keep=set(bpy.data.objects); cells=[]; meta=dict(cell=[CW,CH],yaws=YAW,mirror={'225':135,'270':90,'315':45},foot=None,clips={}); t=time.time()
    cmap={k:cast.C[k] for k in cast.C}; used={}
    for clip,fr in C.items():
        if only and clip not in only: continue
        meta['clips'][clip]=dict(first=len(cells),frames=len(fr))
        for base,ov in fr:
            G,info,_=bl.person(n,base,(0,0,0),0,.014,EX.get(clip,'neutral'),ov,1.,1)
            for y in YAW:
                from mathutils import Matrix
                for o in G: o.matrix_world=Matrix.Rotation(math.radians(y),4,'Z')
                p=f'/tmp/bk_{n}.exr'; bl.render(p,CW*S,CH*S,1); cells.append(pack(load(p),n))
            for o in [o for o in bpy.data.objects if o not in keep]: bpy.data.objects.remove(o,do_unlink=True)
            for m in list(bpy.data.meshes):
                if not m.users: bpy.data.meshes.remove(m)
        print(n,clip,len(cells),round(time.time()-t),'s',flush=True)
    cols=15; rows=-(-len(cells)//cols); O=np.zeros((rows*CH,cols*CW,4),'u1')
    for i,c in enumerate(cells): y,x=(i//cols)*CH,(i%cols)*CW; O[y:y+CH,x:x+CW]=c
    cv2.imwrite(f'{R}/{n}.png',O[...,[2,1,0,3]]); ys=np.nonzero(cells[0][...,3].max(1))[0]; meta.update(cols=cols,count=len(cells),order='clip frames, each in yaw order 0 45 90 135 180',foot=[CW//2,int(CH*(.5+.92*math.cos(math.radians(TILT))/TALL))],units_per_px=TALL/CH,costume=[k for k in CK]); json.dump(meta,open(f'{R}/{n}.json','w'),indent=1); print(n,O.shape,os.path.getsize(f'{R}/{n}.png')//1024,'KB')
CK=list(cast.C)
import cv2 as _c
def _lab(c): return cv2.cvtColor(np.clip(c,0,1).astype('f4').reshape(-1,1,3),cv2.COLOR_RGB2LAB).reshape(-1,3)
_K=_lab(np.stack([[int(cast.C[k][i:i+2],16)/255 for i in(1,3,5)] for k in CK]))
def pack(P,n):
    A=l2s(P['alb']); h,w=A.shape[:2]; a=(P['oi']>.5); L=_lab(A); i=((L[:,None]-_K[None])**2).sum(-1).argmin(1).reshape(h,w)+1; f=figlight(P,(-.45,-.75,.5)); ln=lines(P,0.,1.6,n_th=.15)*a
    d=cv2.distanceTransform((~a).astype('uint8'),cv2.DIST_L2,5); edge=np.clip(3.2-d+.5,0,1); ln=np.maximum(ln,edge*(~a)); cov=np.maximum(a.astype('f4'),edge)
    q=lambda m:cv2.resize(m.astype('f4'),(CW,CH),interpolation=cv2.INTER_AREA); idx=np.where(a,i,0).astype('f4'); idx=cv2.resize(idx,(CW,CH),interpolation=cv2.INTER_NEAREST)
    return np.stack([idx,q(f)*255,q(ln)*255,q(cov)*255],-1).clip(0,255).astype('u1')
if __name__=='__main__': main(sys.argv[1],sys.argv[2:] or None)
