import numpy as np, math, bpy, bmesh
import bl, deck, cast
from cast import smin,smax,box,cyl,cone,tor,ell
from skimage.measure import marching_cubes
from mathutils import Vector, Matrix
ZB,ZT,RH=0.,3.1,2.35      # deck floors and room height
X=lambda x:x+.5
Y=lambda y:8.5-y
Z=lambda d:ZT if d=='T' else ZB
def tc(d,x,y): return (X(x),Y(y),Z(d))
def rooms_world():
    for k,(d,x0,y0,w,h,n) in deck.ROOMS.items(): yield k,d,(x0,x0+w),(9-y0-h,9-y0),Z(d)
CX,CY,CZ=10.5,4.5,2.65
def body(P):
    t=np.clip(np.abs(P[...,0]-CX)/14.2,0,1.2); s=np.maximum(1-t**3.4,1e-4)**.5
    a=np.abs(P[...,1]-CY)/(5.35*s); b=np.abs(P[...,2]-CZ)/(3.75*s**.9); r=(a**3.6+b**3.6)**(1/3.6)
    return np.where(t<1,(r-1)*3.6*s,np.maximum(np.abs(P[...,0]-CX)-14.2,.02))
def hull(theme,clip=None,res=.07,cut_top=None,decks='TB',only=None,name='hull'):
    """clip(P)->sdf kept where <0. cut_top: slice everything above this z."""
    lo=np.array([-4.,-1.2,-1.4]);hi=np.array([25.,10.2,cut_top if cut_top is not None else 6.8])
    if decks=='T': lo[2]=ZT-.35
    n=((hi-lo)/res).astype(int)+1; ax=[lo[i]+np.arange(n[i])*res for i in range(3)]; ax=[a.astype(np.float32) for a in ax]
    P=np.stack(np.meshgrid(*ax,indexing='ij'),-1); d=body(P).astype(np.float32)
    if decks=='T': d=np.maximum(d,(ZT-.28)-P[...,2])
    def carve(f,a,b):
        i0=[max(int((a[i]-lo[i]-.3)/res),0) for i in range(3)]; i1=[min(int((b[i]-lo[i]+.3)/res)+2,n[i]) for i in range(3)]
        if any(i1[i]<=i0[i] for i in range(3)): return
        sl=tuple(slice(i0[i],i1[i]) for i in range(3)); d[sl]=np.maximum(d[sl],-f(P[sl]))
    for k,dk,(x0,x1),(y0,y1),z in rooms_world():
        zt=z+RH
        if k=='engineL': zt=ZT+RH      # the engine room is one tall volume
        if k=='engineU': continue
        c=((x0+x1)/2,(y0+y1)/2,(z+zt)/2); h=((x1-x0)/2,(y1-y0)/2,(zt-z)/2); carve(lambda Q:box(Q,c,h,None,.16),(x0,y0,z),(x1,y1,zt)); carve(lambda Q:box(Q,(c[0],c[1],z+.3),(h[0],h[1],.3),None,.03),(x0,y0,z),(x1,y1,z+.6))
    for (dk,x,y),(a,b) in deck.door_links().items():
        c=tc(dk,x,y); ew=deck.room_at(dk,x-1,y) is not None; dx=(1,0,0) if ew else (0,1,0)
        def f(Q,c=c,ew=ew):
            u=Q[...,1]-c[1] if ew else Q[...,0]-c[0]; v=Q[...,2]-c[2]; l=np.abs(Q[...,0]-c[0] if ew else Q[...,1]-c[1])-.75
            return np.maximum(np.sqrt(np.maximum(np.abs(u)-.06,0)**2+np.maximum(np.abs(v-.98)-.50,0)**2)-.40,l)
        carve(f,(c[0]-.9,c[1]-.9,c[2]),(c[0]+.9,c[1]+.9,c[2]+2.2))
    for x,y in deck.LADDERS:
        c=tc('B',x,y); carve(lambda Q,c=c:cyl(Q,(c[0],c[1],RH-.3),(c[0],c[1],ZT+.4),.40),(c[0]-.6,c[1]-.6,RH-.4),(c[0]+.6,c[1]+.6,ZT+.4))
    if clip is not None: d=np.maximum(d,clip(P))
    if cut_top is not None: d=np.maximum(d,P[...,2]-(cut_top-.05))
    d=np.pad(d,1,constant_values=1.); v,f,_,_=marching_cubes(d,0,spacing=(res,)*3); v=v+lo-res; f=f[:,::-1]
    tri=v[f]; c=tri.mean(1); nr=np.cross(tri[:,1]-tri[:,0],tri[:,2]-tri[:,0]); nr/=np.linalg.norm(nr,axis=1,keepdims=True)+1e-9
    bd=body(c.astype(np.float32)); cl=np.abs(clip(c.astype(np.float32))) if clip is not None else np.ones(len(c))
    cap=(cl<res*.9)|((cut_top is not None)&(c[:,2]>(cut_top or 99)-.05-res*.6)&(nr[:,2]>.8)); out=(np.abs(bd)<.10)&~cap
    zrel=np.where(c[:,2]>ZT-.05,c[:,2]-ZT,c[:,2]); wain=zrel<.82; flo=(nr[:,2]>.8)&(zrel<.15)
    g=np.where(flo,2,np.where(out|cap&(np.abs(nr[:,0])<2)&(bd>-.35),np.where(c[:,2]<.9,1,0),3)); cy_=.10 if clip is not None else None; cz=cut_top-.10 if cut_top is not None else None
    MM=[bl.zoned(theme['hull'],None,theme['cap'],cy_,cz,key='h'),bl.zoned(theme['keel'],None,theme['cap'],cy_,cz,key='k'),bl.mat(theme['floorb']),bl.zoned(theme['wall'],theme['wain'],theme['cap'],cy_,cz,key='w')]
    obs=[]
    for i in range(4):
        q=g==i
        if q.any():
            u,inv=np.unique(f[q].ravel(),return_inverse=True); o=bl.obj(f'{name}.{i}',v[u],inv.reshape(-1,3),MM[i],smooth=True); o.data.set_sharp_from_angle(angle=.55); obs.append(o)
    return obs
# ---- small parts
def rb(c,s,m,r=.03,R=None,seg=2,idx=0,smooth=False):
    bm=bmesh.new(); bmesh.ops.create_cube(bm,size=1.); bmesh.ops.scale(bm,vec=s,verts=bm.verts)
    r=min(r,min(s)*.45)
    if r>0: bmesh.ops.bevel(bm,geom=bm.edges[:],offset=r,segments=seg,affect='EDGES',profile=.5)
    me=bpy.data.meshes.new('b'); bm.to_mesh(me); bm.free(); me.materials.append(m); o=bpy.data.objects.new('b',me); bpy.context.scene.collection.objects.link(o); M=Matrix.Translation(c)
    if R is not None: M=M@R
    o.matrix_world=M; o.pass_index=idx; return o
def rz(d): return Matrix.Rotation(math.radians(d),4,'Z')
def rx(d): return Matrix.Rotation(math.radians(d),4,'X')
def ry(d): return Matrix.Rotation(math.radians(d),4,'Y')
def tube(pts,r,m,n=12,idx=0,closed=False):
    cu=bpy.data.curves.new('t','CURVE'); cu.dimensions='3D'; cu.bevel_depth=r; cu.bevel_resolution=max(1,n//4); s=cu.splines.new('POLY'); s.points.add(len(pts)-1); cu.use_fill_caps=True
    for p,q in zip(s.points,pts): p.co=(*q,1)
    s.use_cyclic_u=closed; s.use_smooth=True; cu.materials.append(m); o=bpy.data.objects.new('t',cu); bpy.context.scene.collection.objects.link(o); o.pass_index=idx; return o
def pipe(pts,r,m,bend=.18,**k):
    P=[Vector(p) for p in pts]; out=[P[0]]
    for i in range(1,len(P)-1):
        a=(P[i-1]-P[i]); b=(P[i+1]-P[i]); l=min(bend,a.length/2,b.length/2); a=P[i]+a.normalized()*l; b=P[i]+b.normalized()*l
        for t in(0,.2,.4,.6,.8,1): out.append((1-t)**2*a+2*t*(1-t)*P[i]+t*t*b)
    out.append(P[-1]); return tube([tuple(p) for p in out],r,m,**k)
def cy(c,r,h,m,axis='Z',n=40,r2=None,idx=0,bev=.02):
    bm=bmesh.new(); bmesh.ops.create_cone(bm,cap_ends=True,segments=n,radius1=r,radius2=r if r2 is None else r2,depth=h)
    if bev: bmesh.ops.bevel(bm,geom=[e for e in bm.edges if len(e.link_faces)==2 and any(len(f.verts)>4 for f in e.link_faces)],offset=min(bev,h*.3,r*.3),segments=2,affect='EDGES')
    for f in bm.faces: f.smooth=len(f.verts)<=4
    me=bpy.data.meshes.new('c'); bm.to_mesh(me); bm.free(); me.materials.append(m); o=bpy.data.objects.new('c',me); bpy.context.scene.collection.objects.link(o)
    o.matrix_world=Matrix.Translation(c)@{'Z':Matrix.Identity(4),'X':ry(90),'Y':rx(90)}[axis]; o.pass_index=idx; return o
def ball(c,r,m,idx=0,s=(1,1,1)):
    bm=bmesh.new(); bmesh.ops.create_uvsphere(bm,u_segments=96,v_segments=64,radius=r); 
    for f in bm.faces: f.smooth=True
    me=bpy.data.meshes.new('s'); bm.to_mesh(me); bm.free(); me.materials.append(m); o=bpy.data.objects.new('s',me); bpy.context.scene.collection.objects.link(o); o.matrix_world=Matrix.Translation(c)@Matrix.Diagonal((*s,1)); o.pass_index=idx; return o
def ring(c,R,r,m,axis='Z',idx=0,n=48):
    pts=[]
    for i in range(n):
        a=2*math.pi*i/n; u,v=R*math.cos(a),R*math.sin(a); pts.append({'Z':(c[0]+u,c[1]+v,c[2]),'X':(c[0],c[1]+u,c[2]+v),'Y':(c[0]+u,c[1],c[2]+v)}[axis])
    return tube(pts,r,m,closed=True,idx=idx)
def tiles(T,decks='TB',rooms=None,flood=(),mark=None):
    """The walkable grid, one slab a tile. mark: {(d,x,y):colour}"""
    for k,(d,x0,y0,w,h,n) in deck.ROOMS.items():
        if d not in decks or (rooms and k not in rooms): continue
        for x in range(x0,x0+w):
            for y in range(y0,y0+h):
                if (d=='T' and ((x,y) in deck.STAIRS or (x,y) in deck.LADDERS)): continue
                c=tc(d,x,y); col=T.get('floor_'+k.rstrip('ULPS') if k.startswith(('engine','ballast')) else 'floor_'+k,T['floora']); col=(mark or {}).get((d,x,y),col if (x+y)%2 else T.get('floorc',col) if col==T['floora'] else shade(col))
                rb((c[0],c[1],c[2]+.01),(.955,.955,.06),bl.mat(col),.018,seg=1)
    for d,x,y in deck.DOORS:
        if d in decks: c=tc(d,x,y); rb((c[0],c[1],c[2]+.06),(.80 if deck.room_at(d,x-1,y) else .80,.80,.05),bl.mat((mark or {}).get((d,x,y),T['sill'])),.015,seg=1)
def shade(h,k=.90):
    h=cast.C.get(h,h).lstrip('#'); return '#'+''.join('%02x'%int(int(h[i:i+2],16)*k) for i in(0,2,4))
def door(T,d,x,y,state='open'):
    c=tc(d,x,y); ew=deck.room_at(d,x-1,y) is not None; ax='X' if ew else 'Y'; c=tuple(c); u=(1,0,0) if ew else (0,1,0)
    fr=bl.mat(T['frame']); 
    for s in(-.52,.52):
        pts=[]
        for i in range(40):
            a=2*math.pi*i/40; p=.47*math.cos(a); q=.47*math.sin(a); p+=.06*(1 if p>0 else -1); q+=.50*(1 if q>0 else -1)
            pts.append((c[0]+s,c[1]+p,c[2]+.98+q) if ew else (c[0]+p,c[1]+s,c[2]+.98+q))
        tube(pts,.055,fr,closed=True)
    lc={'open':T['ok'],'locked':T['no'],'sealed':T['no']}[state]
    for s in(-.56,.56): ball((c[0]+u[0]*s,c[1]+u[1]*s,c[2]+2.05),.07,bl.mat(lc,emit=6))
    if state!='open':
        o=rb((c[0],c[1],c[2]+.98),(.16,.88,1.86) if ew else (.88,.16,1.86),bl.mat(T['door']),.06)
        for s in(-.14,.14):
            q=(c[0]+u[0]*s,c[1]+u[1]*s,c[2]+1.05); ring(q,.24,.032,bl.mat(T['no']),ax); 
            for a in(0,60,120):
                A=math.radians(a); e=(.24*math.cos(A),.24*math.sin(A)); p=[(q[0],q[1]+e[0]*k,q[2]+e[1]*k) if ew else (q[0]+e[0]*k,q[1],q[2]+e[1]*k) for k in(-1,1)]; tube(p,.022,bl.mat(T['no']))
        if state=='sealed':
            for a in(1,-1):
                p=[(c[0]-.12,c[1]-.42*k,c[2]+.98+.72*k*a) if ew else (c[0]-.42*k,c[1]-.12,c[2]+.98+.72*k*a) for k in(-1,1)]; tube(p,.06,bl.mat(T['lampcol']))
    else:
        # swung back flat against the far wall side
        q=(c[0]+(-.66 if ew else .0),c[1]+(.66 if ew else 0),c[2]+.98)
        if ew: rb((c[0]-.60,c[1]+.86,c[2]+.98),(.12,.80,1.78),bl.mat(T['door']),.05); ring((c[0]-.69,c[1]+.86,c[2]+1.05),.2,.028,bl.mat(T['metal']),'X')
        else: rb((c[0]+.86,c[1]+.60,c[2]+.98),(.80,.12,1.78),bl.mat(T['door']),.05); ring((c[0]+.86,c[1]+.69,c[2]+1.05),.2,.028,bl.mat(T['metal']),'Y')
def ladder(T,x,y):
    c=tc('B',x,y); m=bl.mat(T['accent']); yy=c[1]+.30
    for s in(-.2,.2): tube([(c[0]+s,yy,.05),(c[0]+s,yy,ZT+1.0)],.032,m)
    for i in range(13): tube([(c[0]-.2,yy,.25+i*.29),(c[0]+.2,yy,.25+i*.29)],.024,m)
    ring((c[0],c[1],ZT+.03),.43,.045,m)
def computer(T,d,x,y,face='S',idx=0):
    """Faces the tile to the south (or the side given): the thing both crews want."""
    c=tc(d,x,y); a={'S':0,'N':180,'W':-90,'E':90}[face]; M=Matrix.Translation(c)@rz(a); m=bl.mat
    def b(p,s,mt,r=.03,R=None): o=rb((0,0,0),s,mt,r,idx=idx); o.matrix_world=M@Matrix.Translation(p)@(R or Matrix.Identity(4))
    b((0,.22,.42),(.88,.50,.84),m(T['console'])); b((0,-.06,.90),(.92,.50,.07),m(T['metal']),.02,rx(16)); b((0,.36,1.36),(.96,.20,.82),m(T['console']),.05)
    b((0,.25,1.40),(.80,.03,.60),m(T['screen'],emit=T.get('se',2.2)),.01)
    for i in range(5): b((-.32+i*.16,-.09,.945),(.10,.10,.05),m([T['accent'],T['metal'],T['lampcol'],T['metal'],T['no']][i]),.01,rx(16))
    b((.40,-.12,1.02),(.05,.05,.20),m(T['accent']),.02)
def lamp(T,c,on=True,r=.16,drop=.35,power=45,col=None):
    tube([c,(c[0],c[1],c[2]-drop)],.015,bl.mat(T['metal'])); q=(c[0],c[1],c[2]-drop-.06)
    cy((q[0],q[1],q[2]+.07),r*1.5,.16,bl.mat(T['metal']),r2=.05); ball(q,r*.75,bl.mat(col or T['lampcol'],emit=14) if on else bl.mat(T['dark']))
    if on: bl.light('POINT',(q[0],q[1],q[2]-.18),power,col or T['lampcol'],.10)
def crate(T,c,s=.8,m=None,R=0,idx=0):
    m=m or bl.mat(T['wood']); rb((c[0],c[1],c[2]+s/2),(s,s,s),m,.03,rz(R),idx=idx); d=bl.mat(T['metal'])
    for z in(.12,s-.12): rb((c[0],c[1],c[2]+z),(s+.04,s+.04,.07),d,.015,rz(R),idx=idx)
def furnish(T,lights=None,skip=(),power=45):
    """Every room's set dressing. lights: {room: True/False}. skip: rooms to leave empty."""
    m=bl.mat; L=lambda k:(lights or {}).get(k,True); R=lambda k:k not in skip
    def C(d,x,y,z=0): return (X(x),Y(y),Z(d)+z)
    def ceil(k,d,x,y,**kw):
        if R(k) and not T.get('noceil') and k+'lamp' not in skip: lamp(T,C(d,x,y,RH+.03),L(k),power=power,**kw)
    if R('command'):
        computer(T,'T',9,0); q=C('T',6.5,1.4); rb((q[0],q[1],q[2]+.62),(1.7,.95,.10),m(T['wood']),.04); rb((q[0],q[1],q[2]+.685),(1.45,.75,.02),m(T['paper']),.005); cy((q[0],q[1],q[2]+.3),.22,.6,m(T['metal']))
        q=C('T',8,0); cy((q[0]-1.4,q[1]+.1,q[2]+1.2),.15,2.4,m(T['metal'])); ring((q[0]-1.4,q[1]+.1,q[2]+1.2),.28,.03,m(T['accent'])); rb((q[0]-1.4,q[1]-.02,q[2]+1.45),(.5,.22,.22),m(T['dark']),.06)
        for i in range(3): ring((5.06,Y(.6+i*.95),ZT+1.55),.20,.03,m(T['accent']),'X'); cy((5.05,Y(.6+i*.95),ZT+1.55),.19,.04,m(T['paper']),'X')
        pipe([(5.1,8.9,ZT+2.1),(10.9,8.9,ZT+2.1)],.06,m(T['pipe']))
    if R('mess'):
        q=C('T',6.5,7); rb((q[0],q[1],q[2]+.66),(1.8,.85,.08),m(T['wood']),.05); cy((q[0],q[1],q[2]+.32),.12,.64,m(T['metal']))
        for s in(-.72,.72): rb((q[0],q[1]+s,q[2]+.36),(1.7,.30,.08),m(T['cloth']),.04); [cy((q[0]+e,q[1]+s,q[2]+.16),.04,.32,m(T['metal'])) for e in(-.6,.6)]
        for e,cc in((-.5,'accent'),(.1,'paper'),(.55,'pipe')): cy((q[0]+e,q[1]+.1,q[2]+.76),.07,.14,m(T[cc]))
        rb((7.5-.0,3.72,ZT+.46),(2.2,.5,.92),m(T['console']),.04) if False else None
        for i in range(4): cy((5.35+i*.36,3.86,ZT+1.55),.11,.26,m(T[['accent','pipe','paper','cloth'][i]]))
        rb((5.9,3.84,ZT+1.38),(1.6,.28,.05),m(T['wood']),.01); rb((5.95,3.70,ZT+.44),(1.7,.55,.88),m(T['console']),.04); rb((5.95,3.70,ZT+.91),(1.78,.60,.06),m(T['metal']),.02)
    if R('dorms'):
        for x in(12.55,14.0):
            for z in(.42,1.32):
                rb((x+.35,8.45,ZT+z),(1.15,.85,.10),m(T['metal']),.03); rb((x+.35,8.45,ZT+z+.12),(1.08,.78,.16),m(T['cloth']),.07); rb((x-.06,8.45,ZT+z+.22),(.24,.60,.14),m(T['paper']),.06)
            for sx in(-.22,.92): cy((x+sx,8.08,ZT+.95),.03,1.9,m(T['accent']))
        crate(T,C('T',15,3),.55,m(T['accent']))
    if R('comms'):
        computer(T,'T',15,7,'W'); q=(13.0,3.55,ZT)
        for i,x in enumerate((12.6,13.55)): rb((x,3.72,ZT+.95),(.86,.44,1.9),m(T['console']),.05); [rb((x,3.49,ZT+.45+j*.36),(.70,.03,.24),m(T[['screen','dark','screen','dark'][(i+j)%4]],emit=1.6 if (i+j)%2==0 else 0),.01) for j in range(4)]
        cy((14.8,3.5,ZT+.95),.30,1.5,m(T['pipe'])); [ring((14.8,3.5,ZT+.4+j*.22),.33,.04,m(T['accent'])) for j in range(6)]; ball((14.8,3.5,ZT+1.85),.20,m(T['metal']))
    if R('weapons'):
        for y in(3.2,5.8):
            cy((19.6,y,ZT+.85),.34,2.6,m(T['metal']),'X'); [ring((18.4+i*.8,y,ZT+.85),.37,.05,m(T['accent']),'X') for i in range(3)]; rb((19.4,y,ZT+.28),(1.8,.5,.5),m(T['console']),.05)
        pass
    if R('engineU') and R('engineL'):
        cy((1.9,4.5,.25),1.05,.5,m(T['console'])); ball((1.9,4.5,2.6),.82,m(T['core'],emit=T.get('ce',3.))); 
        for i,(rr,zz) in enumerate(((.95,1.7),(1.06,2.6),(.95,3.5))): ring((1.9,4.5,zz),rr,.09,m(T['metal']))
        for a in range(0,360,60): A=math.radians(a); pipe([(1.9+1.0*math.cos(A),4.5+1.0*math.sin(A),.4),(1.9+1.12*math.cos(A),4.5+1.12*math.sin(A),2.6),(1.9+.9*math.cos(A),4.5+.9*math.sin(A),4.9)],.07,m(T['pipe']),bend=.5)
        cy((1.9,4.5,5.1),.95,.5,m(T['console'])); bl.light('POINT',(1.9,2.9,2.6),power*1.6,T['core'],.5)
        for s in range(9): rb((.35+s*.36,2.55,.2+s*.35),(.36,.80,.07),m(T['accent']),.01)
    if R('life'):
        for i in range(5):
            x=5.6+i*1.0; cy((x,8.42,1.1),.34,1.75,m(T['algae'],emit=T.get('ae',.9))); [cy((x,8.42,z),.38,.18,m(T['metal'])) for z in(.2,2.02)]
        pipe([(5.4,8.2,2.15),(10.4,8.2,2.15),(10.4,8.2,.4)],.07,m(T['pipe']))
        for x in(5.5,9.6): rb((x+.3,5.75,.28),(.95,.6,.5),m(T['wood']),.05); [ball((x+.05+j*.17,5.75+(-1)**j*.12,.66),.16,m(T['leaf']),s=(1,1,1.2)) for j in range(4)]
    if R('brig'):
        for i in range(9): cy((5.15+i*.22,2.02,1.15),.022,2.25,m(T['metal']),n=10,bev=0)
        for i in range(8): cy((7.05,.25+i*.22,1.15),.022,2.25,m(T['metal']),n=10,bev=0)
        rb((6.1,2.02,2.2),(2.0,.08,.08),m(T['metal'])); rb((6.1,2.02,.1),(2.0,.08,.08),m(T['metal'])); rb((7.05,1.1,2.2),(.08,1.8,.08),m(T['metal']))
        rb((5.75,.50,.42),(1.4,.6,.10),m(T['cloth']),.04)
    for k,yb in(('ballastP',8.2),('ballastS',3.25)):
        if R(k):
            for x in(12.85,14.6): cy((x,yb,1.05),.62,1.9,m(T['tank'])); [ring((x,yb,z),.64,.045,m(T['metal'])) for z in(.4,1.05,1.7)]
            pipe([(12.85,yb,2.0),(12.85,yb,2.2),(14.6,yb,2.2),(14.6,yb,2.0)],.08,m(T['pipe'])); ring((13.72,yb-.35,1.5),.24,.035,m(T['no']),'Y'); cy((13.72,yb-.2,1.5),.04,.3,m(T['metal']),'Y')
    if R('cargo'):
        for c,s,r,cc in(((20.3,6.3,0),.95,4,'wood'),((20.35,6.3,.95),.65,20,'accent'),((19.3,6.45,0),.75,-6,'cloth'),((20.45,2.65,0),.9,0,'wood'),((17.6,2.55,0),.7,10,'pipe')): crate(T,c,s,m(T[cc]),r)
    for k,d,x,y in(('command','T',7.5,2.2),('mess','T',7.5,6.4),('dorms','T',13.5,2.0),('comms','T',13.4,6.8),('weapons','T',18.5,4),('life','B',7.5,1.6),('brig','B',8.5,6.6),('ballastP','B',13.5,2.4),('ballastS','B',13.5,6.9),('cargo','B',18.4,4)): ceil(k,d,x,y)
    if 'ladder' not in skip:
        for x,y in deck.LADDERS: ladder(T,x,y)
def outside(T,y_front=None):
    """Sail, fins, screw and the bow eye."""
    m=bl.mat
    def q(pts,res,mt,f,sm=True):
        me=cast.mesh(f,*cast.bb(pts,.3),res); bl.obj('ext',me[0],me[1],m(T[mt]),sm)
    q([(7,3.6,6),(11.5,5.4,8.8)],.06,'hull',lambda P:np.maximum(smin(cone(P,(8.2,4.5,6),(8.5,4.5,8.2),.95,.75),cone(P,(10.6,4.5,6),(10.0,4.5,8.2),.75,.6),.5),P[...,2]-8.35))
    cy((9.2,4.5,8.6),.5,.5,m(T['lampcol'],emit=7)); cy((9.2,4.5,8.95),.62,.18,m(T['metal'])); cy((9.2,4.5,9.1),.45,.25,m(T['accent']),r2=.08); [cy((9.2+.5*math.cos(a),4.5+.5*math.sin(a),8.6),.03,.55,m(T['metal']),n=8,bev=0) for a in np.linspace(0,6.28,9)]
    for sx,sy,sz in((0,1,0),(0,-1,0),(0,0,1),(0,0,-1)):
        a=np.array([-1.2,4.5,2.65])+np.array([0,sy*.9,sz*.9]); b=np.array([-3.3,4.5,2.65])+np.array([0,sy*3.6,sz*3.2])
        q([a,b],.06,'accent2',lambda P,a=a,b=b:cone(P,a,b,.75,.35,(1.2,.18 if sz else 1,.18 if sy else 1)))
    for k in range(5):
        A=k*2*math.pi/5+.3; a=np.array([-4.1,4.5,2.65]); b=a+np.array([-.2,1.5*math.cos(A),1.5*math.sin(A)]); q([a,b],.05,'accent',lambda P,a=a,b=b:cone(P,a,b,.12,.42,(.35,1,1)))
    cy((-4.1,4.5,2.65),.35,.7,m(T['metal']),'X')

def section(P):
    """The starboard cut: flush with the midships rooms, stepped in to reach the narrow end rooms."""
    x=P[...,0]; y0=np.where((x<4.02)|(x>16.98),2.02,.02); return y0-P[...,1]
def arrow(pts,m,w=.16,z=.10,head=.36,idx=0,dash=None):
    """Flat path arrow on the floor through world points."""
    P=[Vector((p[0],p[1],p[2]+z)) for p in pts]; fine=[]
    for a,b in zip(P,P[1:]):
        n=max(2,int((b-a).length/.05)); fine+=[a.lerp(b,i/n) for i in range(n)]
    fine.append(P[-1]); d=(fine[-1]-fine[-2]).normalized(); tip=fine[-1]+d*head*.6; n=len(fine); keep=[p for p in fine if (p-fine[-1]).length>head*.45]
    for i in range(2): keep=[keep[0]]+[(keep[j-1]+keep[j]*2+keep[j+1])/4 for j in range(1,len(keep)-1)]+[keep[-1]]
    v=[];f=[]
    for j,p in enumerate(keep):
        t=(keep[min(j+1,len(keep)-1)]-keep[max(j-1,0)]).normalized(); s=Vector((-t.y,t.x,0))*w/2; v+=[tuple(p+s),tuple(p-s)]
        if j and (dash is None or (j//dash)%2==0): f.append((2*j-2,2*j-1,2*j+1,2*j))
    o=bl.obj('arrow',v,f,m,False,idx); s=Vector((-d.y,d.x,0))*head*.62; b=keep[-1]; bl.obj('head',[tuple(b+s),tuple(b-s),tuple(tip)],[(0,1,2)],m,False,idx); return o
def screen(pt):
    from bpy_extras.object_utils import world_to_camera_view as w
    bpy.context.view_layer.update(); c=w(bpy.context.scene,bpy.context.scene.camera,Vector(pt)); return round(c.x*100,2),round((1-c.y)*100,2)
TURN=dict(breaker=('T',10,6),splicer=('T',9,1),medic=('B',10,6),captain=('T',8,5),signals=('T',14,7),engineer=('B',14,7))
def where(): # screen percentages of every token's feet and head, for laying the interface over the picture
    out={}
    for k,v in TURN.items(): c=tc(*v); out[k]=dict(feet=screen(c),head=screen((c[0],c[1],c[2]+cast.CAST[k]['h'])))
    return out
def water_tiles(T,ts,level=.18):
    for (d,x,y) in ts: c=tc(d,x,y); rb((c[0],c[1],c[2]+level/2+.03),(1.,1.,level),bl.mat(T['water']),0)
def spray(T,c,n=26,seed=1,d=(0,1,0)):
    r=np.random.default_rng(seed); dd=np.array(d,float)
    for i in range(n):
        t=r.random(); p=np.array(c)+dd*t*1.3+r.normal(0,.16*t+.02,3)+np.array([0,0,-.9*t*t]); ball(tuple(p),.035+.06*r.random()*(1-t*.5),bl.mat(T['foam']))
    tube([tuple(np.array(c)+dd*t*1.3+np.array([0,0,-.9*t*t])) for t in np.linspace(0,1,9)],.07,bl.mat(T['water']))

def portholes(T,xs=(2.0,6.2,8.6,13.2,15.0,18.6),zs=(1.35,),sides=(-1,)):
    for x in xs:
        for zz in zs:
            for s_ in sides:
                ys=np.linspace(4.5,4.5+s_*5.6,400); P=np.stack([np.full(400,x),ys,np.full(400,ZT+zz)],-1).astype('f4'); d=body(P); y=float(ys[np.argmax(d>0)]); z=ZT+zz
                ring((x,y,z),.46,.08,bl.mat(T['cap']),'Y'); cy((x,y+.02*s_,z),.42,.06,bl.mat(T['lampcol'],emit=2.2),'Y')
def plating(T,n=9):
    """Seams round the hull, so a big curve reads as a made thing."""
    for x in np.linspace(-1.5,22.5,n):
        t=min(abs(x-CX)/14.2,1); s=(1-t**3.4)**.5; pts=[]
        for i in range(96):
            a=2*math.pi*i/96; c,q=math.cos(a),math.sin(a); r=(abs(c/(5.35*s))**3.6+abs(q/(3.75*s**.9))**3.6)**(-1/3.6); pts.append((x,CY+r*c,CZ+r*q))
        tube(pts,.035,bl.mat(T['cap']),closed=True)
