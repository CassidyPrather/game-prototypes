import bl,sub,deck,sys,json,math
from sub import *
T=dict(hull='#8fd8e6',keel='#3a9fb5',wall='#eef7ff',wain='#8fc9d8',cap='#14123a',floora='#cfe6ee',floorc='#bcd9e4',floorb='#7fa9bb',sill='#ff8a3d',frame='#33306a',door='#7cc3d4',metal='#93a8c8',pipe='#ff8a3d',accent='#ff8a3d',accent2='#ffe27a',console='#33306a',screen='#bff6ff',lampcol='#fff4c0',ok='#73f4ff',no='#e0218a',wood='#d9955a',paper='#f2f6ff',cloth='#ffe27a',dark='#14123a',core='#ffb35c',algae='#7fe0b0',leaf='#3f8a6a',tank='#8fc9d8',water='#38bcd8',foam='#ffffff',se=1.6)
def setup(sky='#9fb0e8',amb=.5,doors={},power=34,skip=()):
    bl.reset(); bl.world(sky,amb); hull(T,res=.06); tiles(T); furnish(T,power=power,skip=skip)
    st={('T',11,6):'locked',('T',4,5):'locked',('B',16,5):'sealed'}; st.update(doors)
    for q in deck.DOORS: door(T,*q,st.get(q,'open'))
def go(n,w,h,spp=8): bl.render(f'./render/p1_{n}.exr',w,h,spp)
def F(n,p,at,yaw,e,i,res=.008,ov=None): return bl.person(n,p,at,yaw=yaw,idx=i,expr=e,res=res,ov=ov)
zt=ZT
def breach(): # from inside the mess, low, bar coming down on the locked hatch
    setup(skip=('ladder',)); c=tc('T',10,6); F('breaker','swing',(c[0]-.25,c[1]-.05,zt+.03),48,'shout',1,ov=dict(hL=(.30,-.46,1.36),hR=(-.04,-.16,1.62),head=(-26,-4,-6))); bl.light('POINT',(11.0,2.2,zt+1.2),60,'#fff0c0',.1)
    bl.camera((9.15,.75,zt+.50),(10.62,2.5,zt+1.20),fov=54,roll=-10); go('breach',1600,1160)
def radio(): # signals hears it
    setup(); F('signals','type',tc('T',14,7),62,'wide',5); bl.light('AREA',(15.7,1.5,zt+1.5),40,'#bff6ff',.6,look=(14.5,1.5,zt+1.4)); bl.camera((15.35,.35,zt+1.42),(14.45,1.5,zt+1.40),fov=44,roll=5); go('radio',900,1100)
def helm(): # the splicer lit by the screen
    setup(); F('splicer','type',(9.5,7.85,zt+.03),180,'smile',2); bl.light('AREA',(9.5,8.45,zt+1.3),45,'#9ff0ff',.7,look=(9.5,7.8,zt+1.2)); bl.camera((10.45,8.78,zt+1.22),(9.42,7.80,zt+1.12),fov=60,roll=-6); go('helm',1300,1000)
def lock(): # the door to the mess slams
    setup(doors={('T',8,4):'locked'}); bl.camera((7.5,6.6,zt+.9),(8.55,4.5,zt+1.15),fov=44,roll=7); go('lock',1300,1000)
def medic(): # through the flooding passage
    setup(); F('medic','run',(12.75,2.45,.05),62,'look',3,ov=dict(sway=(-.30,.5))); water_tiles(T,[('B',x,y) for x in(12,13,14,15) for y in(5,6,7,8)],.10)
    r=np.random.default_rng(2)
    for i in range(40): a=r.random()*6.28; q=r.random(); ball((13.05+.5*q*math.cos(a),2.35+.5*q*math.sin(a),.16+.5*r.random()*(1-q)),.02+.05*r.random(),bl.mat(T['foam']))
    bl.light('POINT',(14.3,2.6,1.9),40,'#fff4c0',.1); bl.camera((14.95,1.15,.50),(12.80,2.40,1.06),fov=54,roll=-6); go('medic',1700,1000)
def patch(): # what the leak sees
    setup(); F('engineer','brace',(14.95,1.75,.05),-14,'grit',6); F('medic','reach',(13.55,1.65,.05),14,'shout',3); water_tiles(T,[('B',x,y) for x in(12,13,14,15) for y in(5,6,7,8)],.12)
    r=np.random.default_rng(5)
    for i in range(110): t=.35+.65*r.random(); a=r.random()*6.28; ball((14.25+(.10+.55*t)*math.cos(a),.32+1.1*t,1.02+(.08+.5*t)*math.sin(a)-.5*t*t),.006+.028*r.random()*t,bl.mat(T['foam']))
    bl.light('POINT',(14.2,.5,1.9),30,'#fff4c0',.1); bl.camera((14.25,.12,1.10),(14.25,2.2,1.16),fov=80,roll=7); go('patch',1500,1100)
def captain(): # he gets a hand on her
    setup(skip=('ladder',)); F('captain','reach',(9.0,2.75,zt+.03),50,'shout',4,ov=dict(hR=(.20,-.66,1.28),head=(-14,-4,4))); F('breaker','stagger',(10.25,2.55,zt+.03),-28,'grit',1); bl.light('POINT',(9.6,.9,zt+2.0),60,'#fff0d0',.1); bl.camera((9.95,.30,zt+1.0),(9.72,2.75,zt+1.13),fov=58,roll=-10); go('captain',1500,1150)
def stagger():
    setup(skip=('ladder',)); F('breaker','stagger',(9.7,2.4,zt+.03),20,'wide',1); bl.light('POINT',(8.9,.9,zt+2.0),60,'#fff0d0',.1); bl.camera((9.2,.35,zt+.9),(9.8,2.6,zt+1.02),fov=54,roll=16); go('stagger',1300,1150)
def engage(): # the choice being made: breaker foreground, captain beyond
    setup(skip=('ladder',)); F('captain','point',(7.85,3.25,zt+.03),52,'shout',4); F('breaker','hero',(9.80,1.42,zt+.03),-105,'grit',1); bl.light('POINT',(8.6,1.2,zt+2.0),60,'#fff0d0',.1); bl.camera((10.95,1.45,zt+1.55),(8.3,2.42,zt+1.10),fov=60,roll=-3); go('engage',2000,1240)
def eye(): # what hit them
    bl.reset(); bl.world('#2a3a7a',.5); hull(T,res=.06); outside(T); bl.light('SUN',(0,0,0),1.6,'#cfe8ff',.02,look=(-.4,.8,-1.5))
    e=np.array([16.,40.,9.5]); cam=np.array([6.,-60.,2.]); d=cam-e; d/=np.linalg.norm(d)
    ball(tuple(e),19,bl.mat('#4a2a72'),idx=9); ball(tuple(e+d*3.2),16.7,bl.mat('#ffe27a'),idx=9); ball(tuple(e+d*5.6),14.6,bl.mat('#ff8a3d'),idx=9); ball(tuple(e+d*18.0+np.array([1.2,0,1.5])),5.6,bl.mat('#14123a'),idx=9,s=(.42,.6,1.3)); ball(tuple(e+d*20+np.array([-3.4,0,4.2])),.9,bl.mat('#ffffff'),idx=9)
    r=np.random.default_rng(8)
    for k in range(60): a=r.random()*6.28; R=7.8+r.random()*1.6; q=e+d*19.2; tube([(q[0]+R*k2*math.cos(a),q[1]-1.2*(1-k2),q[2]+R*k2*math.sin(a)) for k2 in(.55+.2*r.random(),.98)],.05+.05*r.random(),bl.mat('#b81670'),idx=9)
    bl.camera(tuple(cam),(11.6,4,5.2),fov=39,roll=-7); go('eye',2400,1000)
ALL=dict(breach=breach,radio=radio,helm=helm,lock=lock,medic=medic,patch=patch,captain=captain,stagger=stagger,engage=engage,eye=eye)
if __name__=='__main__':
    for k in (sys.argv[1:] or ALL): ALL[k]()
