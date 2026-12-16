"""The submarine as a light mesh. Every vertex knows its paint key, room and part, so the game can recolour it, light it room by room and peel it open.
 proto/kit/ship.bin: vertices then u16 triangles per chunk; ship.json: the index."""
import bl,sub,deck,bpy,sys,json,os,time
import numpy as np
from mathutils import Matrix
from sub import *
import s4; from s4 import T
KEYS='hull keel wall wain cap floora floorc floorb sill frame door metal pipe accent accent2 console screen lampcol wood paper cloth dark core algae leaf tank water foam ok no'.split()
PARTS=['floor','wall','ceiling','outside','prop','door']; ROOM=['']+list(deck.ROOMS)
K_=np.stack([bl.lin(T[k])[:3] for k in KEYS])
def keyof(m):
    n=m.node_tree.nodes; s=next((x for x in n if x.type in('BSDF_DIFFUSE','EMISSION')),None); c=np.array(s.inputs[0].default_value[:3]); return int(((K_-c)**2).sum(1).argmin())
def room_of(c):
    out=np.zeros(len(c),'u1')
    for i,(k,(d,x0,y0,w,h,n)) in enumerate(deck.ROOMS.items()):
        z=Z(d); out[(c[:,0]>x0-.5)&(c[:,0]<x0+w+.5)&(c[:,1]>9-y0-h-.5)&(c[:,1]<9-y0+.5)&(c[:,2]>z-.25)&(c[:,2]<z+RH+.5)]=i+1
    return out
VT=np.dtype([('p','<f4',3),('n','i1',3),('key','u1'),('room','u1'),('part','u1'),('pad','<u2')]); chunks=[]; blob=bytearray()
def emit(name,obs,ratio=None,kind='prop',room=None,origin=None):
    dg=None; V=[]
    for o in obs:
        if o.type not in('MESH','CURVE'): continue
        if o.type=='CURVE': o.data.bevel_resolution=0 if max(p.co.length for p in o.data.splines[0].points)>=0 and o.data.bevel_depth<.05 else 1
        elif ratio:
            n=len(o.data.polygons); m=o.modifiers.new('d','DECIMATE'); m.ratio=min(1.,max(ratio if n>2500 or kind in('wall','outside') else 1.,60/max(n,1)) if n>300 else 1.)
            if kind not in('wall','outside') and n>2500: m.ratio=.04
    dg=bpy.context.evaluated_depsgraph_get()
    for o in obs:
        if o.type not in('MESH','CURVE') : continue
        e=o.evaluated_get(dg); me=e.to_mesh(); me.calc_loop_triangles(); nt=len(me.loop_triangles)
        if not nt: continue
        co=np.empty(len(me.vertices)*3,'f4'); me.vertices.foreach_get('co',co); M=np.array(o.matrix_world); co=co.reshape(-1,3)@M[:3,:3].T+M[:3,3]
        tv=np.empty(nt*3,'i4'); me.loop_triangles.foreach_get('vertices',tv); tl=np.empty(nt*3,'i4'); me.loop_triangles.foreach_get('loops',tl)
        cn=np.empty(len(me.loops)*3,'f4'); me.corner_normals.foreach_get('vector',cn); cn=cn.reshape(-1,3)@np.linalg.inv(M[:3,:3]); cn/=np.linalg.norm(cn,axis=1,keepdims=True)+1e-9
        v=np.zeros(nt*3,VT); v['p']=co[tv]; v['n']=np.round(cn[tl]*127); c=co[tv].reshape(-1,3,3).mean(1); gn=np.cross(co[tv].reshape(-1,3,3)[:,1]-co[tv].reshape(-1,3,3)[:,0],co[tv].reshape(-1,3,3)[:,2]-co[tv].reshape(-1,3,3)[:,0]); gn/=np.linalg.norm(gn,axis=1,keepdims=True)+1e-9
        mt=o.data.materials[0]; r=room_of(c)
        if mt.name.startswith('zone'):
            inside=o.name.startswith('hull.3'); zr=np.where(c[:,2]>ZT-.05,c[:,2]-ZT,c[:,2]); k=np.where(zr<.82,KEYS.index('wain'),KEYS.index('wall')) if inside else np.full(nt,KEYS.index('hull' if o.name.startswith('hull.0') else 'keel')); part=np.where(inside&(gn[:,2]<-.8),2,np.where(inside,1,3)); r=np.where(part==3,0,r)
        elif kind=='floor': cc=o.matrix_world.translation; k=np.full(nt,KEYS.index('sill' if o.dimensions.x<.9 else ('floora','floorc')[int(cc.x+cc.y)%2]))
            
        else: k=np.full(nt,keyof(mt))
        if not mt.name.startswith('zone'): part=np.full(nt,PARTS.index(kind) if not o.name.startswith('hull.2') else 0)
        v['key']=np.repeat(k,3); v['part']=np.repeat(part,3); v['room']=np.repeat(r if room is None else np.full(nt,room),3)
        if origin is not None: v['p']-=np.array(origin,'f4')
        V.append(v); e.to_mesh_clear()
    if not V: return
    A=np.concatenate(V)
    for rm in np.unique(A['room']):
        for pt in np.unique(A['part']):
            S=A[(A['room']==rm)&(A['part']==pt)]
            for s in range(0,len(S),54000):
                u,ix=np.unique(S[s:s+54000],return_inverse=True); chunks.append(dict(name=name,room=ROOM[rm],part=PARTS[pt],vertex_offset=len(blob),vertices=len(u))); blob.extend(u.tobytes()); chunks[-1].update(index_offset=len(blob),indices=int(ix.size)); blob.extend(ix.astype('<u2').tobytes()); blob.extend(b'\0'*((-len(blob))%4))
def new(f):
    b=set(bpy.data.objects); f(); return [o for o in bpy.data.objects if o not in b]
bl.reset(); T['noceil']=1
t=time.time(); H=new(lambda:hull(T,res=.08)); emit('shell',H,.16,'wall'); print('shell',len(blob)//1024,'KB',round(time.time()-t),flush=True)
emit('tiles',new(lambda:tiles(T)),None,'floor'); print('tiles',len(blob)//1024)
emit('furniture',new(lambda:furnish(T,power=1)),.5,'prop'); print('furniture',len(blob)//1024)
emit('outside',new(lambda:outside(T)),.15,'outside'); print('outside',len(blob)//1024)
for q in deck.DOORS:
    for st in('open','locked','sealed'): emit(f'door {q[0]} {q[1]} {q[2]} {st}',new(lambda:door(T,*q,st)),.35,'door')
L=dict(command=('T',7.5,2.2),mess=('T',7.5,6.4),dorms=('T',13.5,2.0),comms=('T',13.4,6.8),weapons=('T',18.5,4),life=('B',7.5,1.6),brig=('B',8.5,6.6),ballastP=('B',13.5,2.4),ballastS=('B',13.5,6.9),cargo=('B',18.4,4))
lamps={k:[round(X(x),3),round(Y(y),3),round(Z(d)+RH-.42,3)] for k,(d,x,y) in L.items()}; lamps['engineU']=[1.9,4.5,2.6]
os.makedirs('proto/kit',exist_ok=True); open('proto/kit/ship.bin','wb').write(blob)
json.dump(dict(format='vertex: f32x3 position, i8x3 normal, u8 paint key, u8 room, u8 part, u16 zero (20 bytes); then u16 triangle indices; little endian; metres, z up, bow +x, port +y',keys=KEYS,parts=PARTS,rooms=ROOM,floors=dict(T=ZT,B=ZB),room_height=RH,lamps=lamps,chunks=chunks),open('proto/kit/ship.json','w'),indent=0)
print('total',len(blob)//1024,'KB',len(chunks),'chunks',sum(c['indices'] for c in chunks)//3,'triangles',round(time.time()-t),'s')
