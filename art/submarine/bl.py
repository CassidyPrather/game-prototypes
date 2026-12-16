import bpy, numpy as np, math, sys, os, time, json
from mathutils import Vector, Matrix
sys.path.insert(0,'.')
import cast, faces
def lin(h):
    h=h.lstrip('#'); return tuple((lambda v:v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4)(int(h[i:i+2],16)/255) for i in(0,2,4))+(1,)
def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True); sc=bpy.context.scene; sc.render.engine='CYCLES'; sc.cycles.device='CPU'; MAT.clear(); return sc
MAT={}; MI={}
def mat(col,kind='diff',emit=0,tex=None):
    key=(col,kind,emit,tex)
    if key in MAT: return MAT[key]
    m=bpy.data.materials.new(str(key)[:60]); m.use_nodes=True; nt=m.node_tree; nt.nodes.clear(); o=nt.nodes.new('ShaderNodeOutputMaterial')
    c=lin(cast.C.get(col,col))
    if emit: s=nt.nodes.new('ShaderNodeEmission'); s.inputs[0].default_value=c; s.inputs[1].default_value=emit
    else: s=nt.nodes.new('ShaderNodeBsdfDiffuse'); s.inputs[0].default_value=c
    if tex:
        t=nt.nodes.new('ShaderNodeTexImage'); t.image=bpy.data.images.load(tex,check_existing=True); t.extension='EXTEND'; nt.links.new(t.outputs[0],s.inputs[0])
    nt.links.new(s.outputs[0],o.inputs[0]); m.pass_index=MI.setdefault(key,len(MI)+1); MAT[key]=m; return m
def zoned(base,wain,cap,capy=None,cutz=None,z0=0.,z1=3.1,line=.82,key=''):
    """One wall material whose colour depends on where it is, so paint lines are ruler straight."""
    k=('zone',base,wain,cap,capy,cutz,key)
    if k in MAT: return MAT[k]
    m=bpy.data.materials.new('zone'); m.use_nodes=True; nt=m.node_tree; nt.nodes.clear(); N=nt.nodes.new; K=nt.links.new
    o=N('ShaderNodeOutputMaterial'); s=N('ShaderNodeBsdfDiffuse'); K(s.outputs[0],o.inputs[0]); g=N('ShaderNodeNewGeometry'); sp=N('ShaderNodeSeparateXYZ'); K(g.outputs['Position'],sp.inputs[0]); x,y,z=sp.outputs
    def M(op,a,b):
        n=N('ShaderNodeMath'); n.operation=op
        for i,v in enumerate((a,b)):
            if isinstance(v,(int,float)): n.inputs[i].default_value=v
            else: K(v,n.inputs[i])
        return n.outputs[0]
    AND=lambda a,b:M('MULTIPLY',a,b); OR=lambda a,b:M('MAXIMUM',a,b); LT=lambda a,b:M('LESS_THAN',a,b); GT=lambda a,b:M('GREATER_THAN',a,b)
    def mix(f,a,b):
        n=N('ShaderNodeMix'); n.data_type='RGBA'; K(f,n.inputs[0]); 
        for i,v in((6,a),(7,b)):
            if isinstance(v,str): n.inputs[i].default_value=lin(cast.C.get(v,v))
            else: K(v,n.inputs[i])
        return n.outputs[2]
    col=mix(OR(LT(z,z0+line),AND(GT(z,z1-.2),LT(z,z1+line))),base,wain) if wain else base
    f=None
    if capy: f=OR(LT(y,capy),AND(OR(LT(x,4.04),GT(x,16.96)),LT(y,capy+2)))
    if cutz: f=GT(z,cutz) if f is None else OR(f,GT(z,cutz))
    if f is not None: col=mix(f,col,cap)
    if isinstance(col,str): s.inputs[0].default_value=lin(cast.C.get(col,col))
    else: K(col,s.inputs[0])
    m.pass_index=MI.setdefault(k,len(MI)+1); MAT[k]=m; return m
def obj(name,v,f,m,smooth=True,idx=0):
    me=bpy.data.meshes.new(name); v=np.asarray(v,np.float32); f=np.asarray(f,np.int32); me.vertices.add(len(v)); me.vertices.foreach_set('co',v.ravel()); n=f.shape[1]
    me.loops.add(f.size); me.loops.foreach_set('vertex_index',f.ravel()); me.polygons.add(len(f)); me.polygons.foreach_set('loop_start',np.arange(0,f.size,n,dtype=np.int32)); 
    me.update(calc_edges=True); me.polygons.foreach_set('use_smooth',np.full(len(f),smooth)); me.materials.append(m); o=bpy.data.objects.new(name,me); bpy.context.scene.collection.objects.link(o); o.pass_index=idx; return o
def person(name,pose='stand',at=(0,0,0),yaw=0,res=.012,expr='neutral',ov=None,scale=1.,idx=1,recolor=None,flat=None):
    """yaw 0 looks toward -y. idx = object index so ink can separate figures."""
    if name.startswith('doll'): G,info=cast.doll(pose,name.split(':')[1],res,ov=ov)
    else: G,info=cast.build(name,pose,res,ov)
    M=Matrix.Translation(Vector(at))@Matrix.Rotation(math.radians(yaw),4,'Z')@Matrix.Scale(scale,4); out=[]
    for i,(v,f,c,t) in enumerate(G):
        c2=(recolor or {}).get(c,c)
        if flat: m=mat(flat)
        elif t=='face': m=mat(c,tex=faces.face(cast.C[c],expr,**faces.WHO[name]))
        else: m=mat(c2,emit=2.5 if t=='screen' else 0)
        o=obj(f'{name}.{t}.{i}',v,f,m,idx=idx); o.matrix_world=M; out.append(o)
        if t=='face' and not flat:
            q=(v-np.array(info['head']))@np.array(info['RH'])/info['hs']; u=np.clip((q[:,0]+.18)/.36,0,1); w=np.clip((q[:,2]+.20)/.36,0,1)
            back=q[:,1]>-.03; u=np.where(back,.02,u); w=np.where(back,.02,w); uv=np.stack([u,w],1)[f.ravel()]; l=o.data.uv_layers.new(); l.data.foreach_set('uv',uv.astype(np.float32).ravel())
    return out,info,M
def camera(loc,look,fov=35,ortho=None,roll=0,shift=(0,0)):
    c=bpy.data.cameras.new('cam'); o=bpy.data.objects.new('cam',c); bpy.context.scene.collection.objects.link(o); bpy.context.scene.camera=o
    d=Vector(look)-Vector(loc); o.matrix_world=Matrix.Translation(loc)@d.to_track_quat('-Z','Y').to_matrix().to_4x4()@Matrix.Rotation(math.radians(roll),4,'Z')
    if ortho: c.type='ORTHO'; c.ortho_scale=ortho
    else: c.angle=math.radians(fov)
    c.shift_x,c.shift_y=shift; c.clip_end=500; c.clip_start=.02; return o
def light(kind,loc,power,col='#ffffff',size=1.,look=None,angle=60):
    l=bpy.data.lights.new('l',kind); l.energy=power; l.color=lin(col)[:3]; o=bpy.data.objects.new('l',l); bpy.context.scene.collection.objects.link(o)
    if kind=='AREA': l.size=size
    elif kind=='SUN': l.angle=size
    else: l.shadow_soft_size=size
    if kind=='SPOT': l.spot_size=math.radians(angle); l.spot_blend=.25
    d=(Vector(look)-Vector(loc)) if look is not None else Vector((0,0,-1)); o.matrix_world=Matrix.Translation(loc)@d.to_track_quat('-Z','Y').to_matrix().to_4x4(); return o
def world(col,strength=1.):
    w=bpy.data.worlds.new('w'); bpy.context.scene.world=w; w.use_nodes=True; b=w.node_tree.nodes.get('Background') or w.node_tree.nodes.new('ShaderNodeBackground')
    b.inputs[0].default_value=lin(col); b.inputs[1].default_value=strength
    if not any(n.type=='OUTPUT_WORLD' for n in w.node_tree.nodes): o=w.node_tree.nodes.new('ShaderNodeOutputWorld'); w.node_tree.links.new(b.outputs[0],o.inputs[0])
def render(path,w,h,spp=16,transparent=True,bounces=2):
    import os as _o
    if _o.environ.get('PREV'): k=420/max(w,h); w,h,spp=int(w*k),int(h*k),3; path=path.replace('/render/','/prev/')
    """Writes path.exr (multilayer) and returns the passes as a dict of arrays."""
    sc=bpy.context.scene; r=sc.render; r.resolution_x,r.resolution_y,r.resolution_percentage=w,h,100; r.film_transparent=transparent; r.threads_mode='AUTO'
    c=sc.cycles; c.samples=spp; c.use_denoising=True; c.denoiser='OPENIMAGEDENOISE'; c.max_bounces=bounces; c.diffuse_bounces=bounces; c.use_adaptive_sampling=False; r.filter_size=1.0 if hasattr(r,'filter_size') else None; r.use_persistent_data=False
    c.pixel_filter_type='BOX'; c.filter_width=1.0
    vl=sc.view_layers[0]
    for a in('use_pass_normal','use_pass_z','use_pass_diffuse_color','use_pass_diffuse_direct','use_pass_diffuse_indirect','use_pass_object_index','use_pass_material_index','use_pass_emit'): setattr(vl,a,True)
    sc.view_settings.view_transform='Standard'; s=r.image_settings
    if hasattr(s,'media_type'): s.media_type='MULTI_LAYER_IMAGE'
    s.file_format='OPEN_EXR_MULTILAYER'; s.color_depth='16'; s.exr_codec='ZIP'; r.filepath=path; t=time.time(); bpy.ops.render.render(write_still=True); print(f'render {os.path.basename(path)} {w}x{h} {time.time()-t:.1f}s',flush=True)
    return path
