"""EXR frames -> one tall strip per shot, in a palette. python3 sheets.py <pal> [draft] [shots]"""
from pal import *
import glob,sys,os,json
from psheet import FD
N=dict(breach=8,hear=4,helm=4,medic=6,patch=4,grab=6,shot=6,free=5,call=5,engage=6,dash=6,obey=5)
def put(p,c,q=84): cv2.imwrite(p,(np.clip(c[...,::-1],0,1)*255+.5).astype('uint8'),[cv2.IMWRITE_WEBP_QUALITY,q])
def size(c,w): return cv2.resize(c.astype('f4'),(w,round(c.shape[0]*w/c.shape[1])),interpolation=cv2.INTER_AREA if c.shape[1]>=w else cv2.INTER_CUBIC)
def best(f): return (f'render/{f}.exr',1.) if os.path.exists(f'render/{f}.exr') else (f'prev/{f}.exr',.36)
def strip(s,pal,out,w=1000):
    fs=[]
    for i in range(N[s]):
        f,k=best(f'an_{s}{i}')
        if not os.path.exists(f): f,k=best(f'an_{s}0')
        fs.append(size(look(load(f),pal,k,fd=FD[s]),w))
    h=min(x.shape[0] for x in fs); put(f'{out}/{s}.webp',np.concatenate([x[:h] for x in fs]),80); t=fs[dict(breach=3,dash=2,engage=3,shot=2,obey=3,helm=3,medic=3,patch=1).get(s,-1)]; put(f'{out}/t_{s}.webp',size(t,420),86); return w,h
if __name__=='__main__':
    pal=PALS[sys.argv[1]]; out=sys.argv[2]; os.makedirs(out,exist_ok=True); m=json.load(open('proto/strips.json')) if os.path.exists('proto/strips.json') else {}
    for s in (sys.argv[3:] or N): m[s]=[N[s],*strip(s,pal,out)]; print(s,m[s],os.path.getsize(f'{out}/{s}.webp')//1024,'KB',flush=True)
    json.dump(m,open('proto/strips.json','w'))
