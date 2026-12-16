"""Lights out: you see what somebody's lamp sees. Everything else is an outline."""
import bl,sub,deck,sys,json,math,os
from sub import *
T=dict(hull='#4a3a8a',keel='#2a1a5a',wall='#8a7ad0',wain='#6a58b8',cap='#1a1038',floora='#8f84c8',floorc='#8478bd',floorb='#4a3f80',sill='#b89a5a',frame='#5a48a0',door='#7a6ac0',metal='#8a86b8',pipe='#6d5aa8',accent='#c9a04a',accent2='#c9a04a',console='#4a3c88',screen='#7af0e0',lampcol='#ffd98a',ok='#7af0e0',no='#ff3fa0',wood='#8a6a5a',paper='#d8d0f0',cloth='#7a4a90',dark='#140c2c',core='#ffb04a',algae='#5ac0a0',leaf='#3f8a6a',tank='#5a6ab8',water='#3a70c0',foam='#e0f4ff',noceil=1,se=3,ce=1.6,ae=.6)
def base(d='T',cut=1.5,amb=.035,doors={}):
    bl.reset(); bl.world('#5a48c8',amb*1.6); hull(T,res=.055,cut_top=Z(d)+cut,decks='T' if d=='T' else 'TB'); tiles(T,d)
    n=len(bpy.context.scene.objects); furnish(T,power=.001); bpy.context.view_layer.update()
    for o in list(bpy.context.scene.objects)[n:]:
        zc=[(o.matrix_world@Vector(c)).z for c in o.bound_box]; m=(min(zc)+max(zc))/2
        if o.type=='LIGHT' or (d=='T' and m<ZT-.2) or (d=='B' and m>ZT-.2): bpy.data.objects.remove(o)
    st={('T',11,6):'locked',('T',4,5):'locked',('B',16,5):'sealed'}; st.update(doors)
    for q in deck.DOORS:
        if q[0]==d: door(T,*q,st.get(q,'open'))
def cast_(L):
    for i,(n,p,at,yw,e) in enumerate(L): bl.person(n,p,at,yaw=yw,idx=i+1,expr=e)
def torch(at,to,power=900,angle=48,col='#ffd98a'): bl.light('SPOT',at,power,col,.04,look=to,angle=angle)
def two(name,w,h,cam,fov,people,setup,spp=14):
    setup(); cast_(people); c=bl.camera(*cam,fov=fov); json.dump(dict(t={f'{x},{y}':screen(tc('T',x,y)) for x in range(21) for y in range(9)}),open(f'render/{name}.json','w')); bl.render(f'./render/{name}_0.exr',w,h,spp)
    bl.reset(); bl.world('#ffffff',1); cast_(people); bl.camera(*cam,fov=fov); bl.render(f'./render/{name}_1.exr',w,h,1)
zt=ZT+.04
def A():
    P=[('breaker','hero',(10.5,2.5,zt),28,'grit'),('splicer','type',(9.5,7.6,zt),180,'smile'),('medic','reach',(6.6,1.0,zt),60,'look'),('captain','point',(8.5,3.5,zt),20,'shout'),('signals','type',(14.4,1.5,zt),62,'wide'),('engineer','crouch',(13.2,7.0,zt),-60,'look')]
    def S():
        base(); torch((10.2,2.2,zt+1.35),(6.2,2.6,zt+.1),1100,62); bl.light('POINT',(8.15,3.0,zt+1.0),30,'#ffd98a',.05); bl.light('AREA',(9.5,8.3,zt+1.35),70,'#7af0e0',.6,look=(9.4,6.5,zt+.4)); bl.light('POINT',(1.9,4.5,zt+1.4),110,'#ffb04a',.4); bl.light('AREA',(15.2,1.5,zt+1.3),16,'#7af0e0',.4,look=(14,1.6,zt+.6))
        M=[(9,6),(8,6),(8,7),(9,7),(9,5),(7,6),(7,7)]
    two('s5a',2880,1620,((15.2,-9.5,ZT+12.5),(9.9,3.4,ZT+.2)),34,P,S)
def B():
    P=[('breaker','shoot',(10.4,2.4,zt),84,'grit'),('captain','stagger',(8.5,2.9,zt),40,'wide'),('signals','stagger',(14.2,1.5,zt),-20,'wide')]
    def S():
        base(doors={('T',11,6):'open'}); torch((10.9,2.45,zt+1.25),(15,2.0,zt+1.0),1500,40); r=np.random.default_rng(3); c=(13.4,2.2,ZT+1.75)
        cy((c[0],c[1],c[2]+.1),.24,.16,bl.mat(T['metal']),r2=.05)
        for i in range(60): q=r.normal(0,1,3); q/=np.linalg.norm(q); s=r.random(); ball((c[0]+q[0]*s*.9,c[1]+q[1]*s*.9,c[2]-.15+q[2]*s*.6-.3*s),.012+.03*r.random(),bl.mat('#ffe9a8',emit=9))
        bl.light('POINT',(c[0],c[1],c[2]-.2),160,'#ffe9a8',.06); bl.light('POINT',(11.0,2.5,zt+1.3),50,'#ff3fa0',.05)
    two('s5b',2880,1620,((9.6,-5.2,ZT+3.9),(12.5,2.6,ZT+.75)),46,P,S)
def C():
    P=[('medic','hero',(8.5,2.6,.04),10,'look'),('engineer','brace',(13.8,1.5,.04),150,'grit')]
    def S(): base('B'); torch((8.4,2.2,1.4),(12.6,2.4,.2),900,56); bl.light('POINT',(8.6,2.0,1.0),26,'#ffd98a',.05); bl.light('POINT',(13.6,2.2,1.3),20,'#7af0e0',.1); water_tiles(T,[('B',x,y) for x in(13,14,15) for y in(6,7,8)],.12); bl.light('POINT',(7.5,7.8,1.2),30,'#5ac0a0',.3)
    two('s5c',1170,1500,((14.2,-8.6,11.2),(10.1,2.9,.2)),38,P,S)
if __name__=='__main__':
    for k in sys.argv[1:]: globals()[k]()
