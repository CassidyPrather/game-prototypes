"""Follow camera: painted light, hull dithered away, the deck below as silhouettes."""
import bl,sub,deck,sys,json,math,os
from sub import *
T=dict(hull='#2f6f74',keel='#8a3b2e',wall='#dfe6cf',wain='#4f8a84',cap='#d9c08a',floora='#b89a6a',floorc='#a98b5d',floorb='#6b5a3e',sill='#c98f3c',frame='#8a5a2a',door='#5d8f88',metal='#9aa39a',pipe='#b3682f',accent='#d98a2b',accent2='#c9a24a',console='#3d5a5c',screen='#b8f0d8',lampcol='#ffd58a',ok='#9ff0c8',no='#e8502e',wood='#9a6236',paper='#f0e6c8',cloth='#a8473a',dark='#1e2c30',core='#ffb04a',algae='#8fd08a',leaf='#3f7a4a',tank='#6fa3a0',water='#4fb0b0',foam='#f4fff8',floor_comms='#8fa39a',floor_command='#a88a5a',se=2.,ce=2.)
RC=dict(char='#3d3a44',orange='#e88a35',navy='#2c3a55',ice='#eef4ea',banana='#e9c46a',lav='#b9a6c9',violet='#5d3a63',cyan='#4fa8a6',blue='#3c6488',mag='#c23a6b')
def who(n,p,at,yaw,e,i,res=.011,ov=None): return bl.person(n,p,at,yaw=yaw,idx=i,expr=e,res=res,ov=ov,recolor=RC)
def setworld(amb=.22,power=70,clip=None,skip=(),doors={},res=.055,cut=None):
    bl.reset(); bl.world('#8fb8c8',amb); hull(T,res=res,clip=clip,cut_top=cut); 
    tiles(T); furnish(T,power=power,skip=skip); st={('T',11,6):'locked',('T',4,5):'locked',('B',16,5):'sealed'}; st.update(doors)
    for q in deck.DOORS: door(T,*q,st.get(q,'open'))
CAM=((2.6,-12.2,ZT+7.6),(10.1,2.9,ZT+.35)); FOV=33
def people(all=True):
    z=ZT+.03
    who('breaker','hero',(10.5,2.5,z),-20,'grit',1); who('captain','point',(8.5,3.5,z),-30,'shout',4); who('signals','type',(14.5,1.5,z),62,'wide',5); who('splicer','type',(9.5,7.7,z),180,'smile',2)
    who('medic','run',tc('B',10,6),70,'look',3); who('engineer','brace',tc('B',14,7),150,'grit',6)
def A(): # the shell as it is; then opened up; then only the people
    setworld(); outside(T); portholes(T); plating(T); bl.light('SUN',(0,0,0),2.2,'#cfe8f0',.03,look=(.5,.9,-1.2)); bl.camera(*CAM,fov=FOV); bl.render('./render/s4a0.exr',2880,1620,6)
    setworld(clip=lambda P:np.maximum(.02-P[...,1],P[...,2]-(ZT+RH-.12)),power=80,skip=('messlamp',)); people(); bl.light('POINT',(7.8,2.4,ZT+2.0),70,'#ffd58a',.1); bl.light('SUN',(0,0,0),.8,'#cfe0ff',.03,look=(.5,.9,-1.2))
    for x,y in((9,6),(8,6),(9,5),(10,5),(10,7),(8,7),(7,6),(9,7)): c=tc('T',x,y); ring((c[0],c[1],c[2]+.07),.30,.022,bl.mat('#fff0c0'))
    c=tc('T',9,5); cy((c[0],c[1],c[2]+.06),.32,.03,bl.mat('#e8502e')); bl.camera(*CAM,fov=FOV); json.dump(where(),open('render/s4a.json','w')); bl.render('./render/s4a1.exr',2880,1620,12)
    bl.reset(); bl.world('#ffffff',1); people(); bl.camera(*CAM,fov=FOV); bl.render('./render/s4a2.exr',2880,1620,1)
def A1():
    setworld(clip=lambda P:np.maximum(.02-P[...,1],P[...,2]-(ZT+RH-.12)),power=80,skip=('messlamp',)); people(); bl.light('POINT',(7.8,2.4,ZT+2.0),70,'#ffd58a',.1); bl.light('SUN',(0,0,0),.8,'#cfe0ff',.03,look=(.5,.9,-1.2))
    for x,y in((9,6),(8,6),(9,5),(10,5),(10,7),(8,7),(7,6),(9,7)): c=tc('T',x,y); ring((c[0],c[1],c[2]+.07),.30,.022,bl.mat('#fff0c0'))
    c=tc('T',9,5); cy((c[0],c[1],c[2]+.06),.32,.03,bl.mat('#e8502e')); bl.camera(*CAM,fov=FOV); bl.render('./render/s4a1.exr',2880,1620,12)
def B():
    z=ZT+.03
    setworld(skip=('ladder',),power=60); who('captain','point',(7.9,2.8,z),18,'shout',4,.007,ov=dict(hR=(-.34,-.48,1.10))); bl.light('AREA',(9.2,1.2,z+1.9),70,'#ffcf8a',.5,look=(7.9,2.8,z+1.4)); bl.camera((8.35,1.30,z+1.40),(7.92,2.8,z+1.45),fov=36,roll=4); bl.render('./render/s4b0.exr',1500,1400,14)
    setworld(skip=('ladder',),power=60); who('breaker','hero',(9.4,2.6,z),-22,'grit',1,.007); bl.light('AREA',(8.0,1.0,z+1.6),60,'#9ff0d8',.5,look=(9.4,2.6,z+1.4)); bl.camera((8.75,1.22,z+1.30),(9.35,2.6,z+1.47),fov=38,roll=-4); bl.render('./render/s4b1.exr',1500,1400,14)
def C():
    z=ZT+.03; setworld(skip=('ladder',),power=60); who('captain','point',(8.35,3.45,z),52,'shout',4); who('breaker','hero',(9.75,1.75,z),-105,'grit',1,.008); bl.light('POINT',(8.6,1.2,z+2.0),50,'#ffcf8a',.1)
    for x,y in((9,6),(8,6),(9,5),(8,7),(7,6),(9,7),(7,7)): c=tc('T',x,y); ring((c[0],c[1],c[2]+.07),.30,.022,bl.mat('#fff0c0'))
    c=tc('T',8,6); cy((c[0],c[1],c[2]+.06),.32,.03,bl.mat('#e8502e')); bl.camera((10.95,1.55,z+1.62),(8.0,2.65,z+.92),fov=70,roll=-2); bl.render('./render/s4c.exr',2000,924,14)
if __name__=='__main__':
    for k in sys.argv[1:]: globals()[k]()
