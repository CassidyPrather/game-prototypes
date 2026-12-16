from stills import *
from palexport import ORDER
def fit(c,w,h,px=.5,py=.5):
    s=max(w/c.shape[1],h/c.shape[0]); c=cv2.resize(c.astype('f4'),(int(np.ceil(c.shape[1]*s)),int(np.ceil(c.shape[0]*s))),interpolation=cv2.INTER_AREA); y=int((c.shape[0]-h)*py); x=int((c.shape[1]-w)*px); return c[y:y+h,x:x+w]
E=load('render/p1_engage.exr'); D=load('render/an_medic3.exr')
for k in (sys.argv[1:] or ORDER):
    p=PALS[k]; g=np.ones((640,16,3),'f4')*hx(p.ui['ground']); a=fit(room(p)[330:1230,620:2000],1060,640); b=fit(look(E,p,1.,fd=(.75,-.5,.4)),1000,640,.9,.0); c=fit(look(D,p,1.,fd=FD['medic']),840,640,.45,0); put(f'proto/art/pal_{k}.webp',np.concatenate([a,g,b,g,c],1),84); print(k,os.path.getsize(f'proto/art/pal_{k}.webp')//1024,flush=True)
