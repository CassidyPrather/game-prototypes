"""Moving panels. Each shot: build the set once, then pose the cast frame by frame. Drawn on threes (about 8 a second)."""
import bl,sub,deck,cast,sys,os,math,time
from sub import *
from s1 import T
T=dict(T)
DEF=dict(eL=(.7,.9,-.5),eR=(-.7,.9,-.5),kL=(.25,-1,0),kR=(-.25,-1,0),tp=(0,0),sway=(0,.10))
P=lambda n,**o:{**DEF,**cast.POSES[n],**o}
def mix(a,b,t):
    o={}
    for k in set(a)|set(b):
        u,v=a.get(k,b.get(k)),b.get(k,a.get(k)); o[k]=tuple(round(float(x+(y-x)*t),4) for x,y in zip(u,v)) if isinstance(u,tuple) else (round(float(u+(v-u)*t),4) if k!='gun' else v)
    return o
zt=ZT+.03; OUT='./render/an_'
def setup(amb=.16,power=60,lights=None,skip=(),doors={},only=None,sky='#8fa8e0',cut=None):
    bl.reset(); bl.world(sky,amb); hull(T,res=.07,**({} if cut is None else dict(cut_top=cut,decks='T'))); tiles(T); furnish(T,power=power,lights=lights,skip=skip)
    st={('T',11,6):'locked',('T',4,5):'locked',('B',16,5):'sealed'}; st.update(doors)
    for q in deck.DOORS:
        if st.get(q)!='mine': door(T,*q,st.get(q,'open'))
def who(name,base,pose,at,yaw,e,i,res=.011): return bl.person(name,base,at,yaw=yaw,idx=i,expr=e,res=res,ov=pose)
def roll(shot,n,w,h,frame,spp=5,only=None):
    """frame(i) adds whatever moves; it is cleared again before the next one"""
    import bpy; keep=set(bpy.data.objects)
    for i in range(n):
        if only is not None and i not in only: continue
        frame(i); bl.render(f'{OUT}{shot}{i}.exr',w,h,spp)
        for o in [o for o in bpy.data.objects if o not in keep]: bpy.data.objects.remove(o,do_unlink=True)
        for c in list(bpy.data.meshes): 
            if not c.users: bpy.data.meshes.remove(c)
def lerp(a,b,t): return tuple(x+(y-x)*t for x,y in zip(a,b))
def foam(c,r,n,seed,sz=.05,up=1.):
    g=np.random.default_rng(seed)
    for i in range(n): a=g.random()*6.28; q=g.random()**.6; ball((c[0]+r*q*math.cos(a),c[1]+r*q*math.sin(a),c[2]+up*g.random()*(1-q)),sz*(.4+g.random()),bl.mat(T['foam']))
def bits(c,n,seed,s,col='#fff4c0',emit=6,r0=.1):
    g=np.random.default_rng(seed)
    for i in range(n): q=g.normal(0,1,3); q/=np.linalg.norm(q); k=r0+s*g.random(); ball((c[0]+q[0]*k,c[1]+q[1]*k,c[2]+q[2]*k-.2*k),.012+.035*g.random(),bl.mat(col,emit=emit))
def run(p): # a stride; p in turns
    a=2*math.pi*p; leg=lambda q:(-.46*math.cos(q),.10+.30*max(0,math.sin(q)))
    (yl,zl),(yr,zr)=leg(a+math.pi),leg(a); arm=lambda q:(-.44*math.cos(q),1.00+.10*math.cos(q)*1.2)
    (al,bl_),(ar,br)=arm(a),arm(a+math.pi); tl=lambda q:62*max(0,math.sin(q))-8
    return P('run',fL=(.07,yl,zl),fR=(-.06,yr,zr),hL=(.24,al,bl_),hR=(-.28,ar,br),tp=(tl(a+math.pi),tl(a)),sy=-24*math.cos(a),pel=(0,.02,.82+.04*abs(math.sin(a))),sway=(.10*math.sin(a),.46),eL=(.5,.6,-.8),eR=(-.5,.6,-.8))
# ---------------------------------------------------------------- shots
def breach(only=None):
    setup(skip=('ladder',),doors={('T',11,6):'mine'}); c=tc('T',10,6); bl.light('POINT',(9.5,1.2,zt+1.7),90,'#fff0c0',.1)
    A=P('swing',hL=(.16,-.16,1.66),hR=(-.02,.20,1.46),chest=(.0,.02,1.15),sy=6,head=(-10,2,-4)); B=P('swing',hL=(.30,-.46,1.36),hR=(-.04,-.16,1.62),head=(-26,-4,-6)); C=P('swing',hL=(.30,-.60,1.12),hR=(-.04,-.34,1.28),chest=(.04,-.22,1.08),sy=52,head=(-24,-10,-8)); H=P('hero',hL=(.20,-.30,1.15),hR=(-.18,-.20,1.05))
    K=[mix(H,A,.45),A,mix(A,P('swing',hL=(.18,-.02,1.70),hR=(.0,.30,1.40),chest=(0,.08,1.16)),1.),mix(A,B,.8),C,mix(C,B,.25),mix(C,B,.10),mix(C,H,.4)]; E=['grit','grit','shout','shout','shout','shout','grit','smile']; S=[0,0,0,0,.07,-.04,.02,0]
    def f(i):
        who('breaker','swing',K[i],(c[0]-.25,c[1]-.05,zt),48,E[i],1); door(T,'T',11,6,'locked' if i<5 else 'open')
        if i in(4,5): bits((11.0,2.45,zt+1.15),46,i,.35+.5*(i-4),r0=.05); bl.light('POINT',(10.9,2.3,zt+1.2),120,'#fff8d8',.05)
        if i>=5: bl.light('POINT',(12.6,2.4,zt+1.5),120,'#9ff0ff',.1)
        k=min(i,4)/4; bl.camera(lerp((9.05,.62,zt+.55),(9.25,.85,zt+.52),k),(10.62+S[i],2.5,zt+1.20+S[i]*.7),fov=56-4*k,roll=-10+S[i]*30)
    roll('breach',8,1100,800,f,only=only)
def hear(only=None):
    setup(lights={'comms':False},power=50); bl.light('AREA',(15.7,1.5,zt+1.5),46,'#bff6ff',.6,look=(14.5,1.5,zt+1.4))
    Y=[-8,6,34,44]; E=['neutral','neutral','wide','wide']; hh=[(0,-14,0),(0,-10,2),(18,0,4),(26,4,4)]
    def f(i):
        q=P('type',head=hh[i],hL=(.16,-.42,1.02+.03*(i%2)) if i<2 else (.20,-.36,1.14),hR=(-.16,-.42,1.02+.03*((i+1)%2)) if i<2 else (-.22,-.32,1.16)); who('signals','type',q,tc('T',14,7)[:2]+(zt,),62,E[i],5)
        if i>=2: bl.light('POINT',(12.4,2.4,zt+1.4),120,'#ffd98a',.1)
        bl.camera((15.35-.06*i,.35+.05*i,zt+1.42),(14.45,1.5,zt+1.40),fov=46-1.5*i,roll=5+i); 
    roll('hear',4,760,800,f,only=only)
def helm(only=None):
    setup(lights={'command':False}); bl.light('AREA',(9.5,8.45,zt+1.3),50,'#9ff0ff',.7,look=(9.5,7.8,zt+1.2))
    def f(i):
        z=[(1.10,1.00),(.99,1.10),(1.09,1.0),(1.24,.98)][i]; q=P('type',hL=(.16,-.42,z[0]),hR=(-.16,-.42 if i<3 else -.40,z[1]),head=(0,-16+3*(i%2),0) if i<3 else (-12,-6,6)); who('splicer','type',q,(9.5,7.85,zt),180,['look','look','look','smile'][i],2)
        bl.camera((10.45-.03*i,8.78,zt+1.22),(9.42,7.80,zt+1.12),fov=62-2*i,roll=-6)
    roll('helm',4,1000,620,f,only=only)
def medic(only=None):
    setup(lights={'ballastS':False},amb=.12); water_tiles(T,[('B',x,y) for x in(12,13,14,15) for y in(5,6,7,8)],.26); bl.light('POINT',(11.2,2.5,1.7),130,'#ffdf9a',.1); bl.light('POINT',(14.9,2.9,1.9),46,'#a8ecff',.2)
    def f(i):
        t=i/5; x=12.0+1.25*t; who('medic','run',run(.08+i/6),(x,2.45,.05),62,['look','look','shout','shout','look','look'][i],3); foam((x+.25,2.35,.28),.45,36,i,.045,.6)
        bl.camera((14.95-.1*t,1.15,.62),(x+.35,2.40,1.05),fov=54,roll=-6)
    roll('medic',6,1000,620,f,only=only)
def patch(only=None):
    setup(lights={'ballastS':False},amb=.14); water_tiles(T,[('B',x,y) for x in(12,13,14,15) for y in(5,6,7,8)],.42); bl.light('POINT',(14.2,.5,1.9),46,'#c8f4ff',.1); bl.light('POINT',(11.4,2.4,1.8),80,'#ffdf9a',.1)
    def f(i):
        r=np.random.default_rng(50+i); j=lambda s:float(r.normal(0,s)); d=.03*(-1)**i
        who('engineer','brace',P('brace',chest=(j(.006),-.04+d*.5,1.08),head=(j(2),6+j(2),0),hL=(.22,-.52+d,1.16),hR=(-.22,-.52-d*.4,1.16)),(14.95,1.75,.05),-14,'grit',6); who('medic','reach',P('reach',hR=(-.06,-.62-d,1.30+d),head=(10,-4+j(2),6)),(13.55,1.65,.05),14,'shout' if i%2 else 'grit',3)
        for k in range(120): t=.35+.65*r.random(); a=r.random()*6.28; ball((14.25+(.10+.55*t)*math.cos(a),.32+1.1*t,1.02+(.08+.5*t)*math.sin(a)-.5*t*t),.006+.030*r.random()*t,bl.mat(T['foam']))
        bl.camera((14.25+j(.008),.12,1.12),(14.25,2.2,1.16),fov=80,roll=7)
    roll('patch',4,1000,680,f,only=only)
def grab(only=None):
    setup(skip=('ladder',),doors={('T',11,6):'open'}); bl.light('POINT',(9.6,.9,zt+2.0),90,'#fff0d0',.1)
    S=P('shoot',gun=1); G=P('stagger',gun=2,hR=(-.46,-.20,1.40),hL=(.46,-.10,1.36)); C0=P('run',hR=(-.16,-.40,1.12)); C1=P('reach',hR=(.20,-.66,1.28),head=(-14,-4,4))
    def f(i):
        t=[0,.35,.75,1,1,1][i]; u=[0,0,.15,.6,1.,.92][i]
        who('captain','reach',mix(C0,C1,t),lerp((7.9,3.0,zt),(9.0,2.75,zt),t),lerp((62,),(50,),t)[0],'shout',4); who('breaker','shoot' if u<.5 else 'stagger',mix(S,G,u),(10.25,2.55,zt),lerp((95,),(-28,),u)[0],['grit','grit','wide','wide','grit','grit'][i],1)
        k=[0,0,0,.06,-.03,0][i]; bl.camera((9.95,.30,zt+1.0),(9.72+k,2.75,zt+1.13+k),fov=60-i,roll=-10+k*40)
    roll('grab',6,1000,760,f,only=only)
def shot(only=None): # the light goes out
    setup(lights={'comms':False},doors={('T',11,6):'open'},amb=.07); L=(13.4,2.2,zt+2.0); c=(11.05,2.45)
    S=P('shoot',gun=1,hL=(.07,-.50,1.40),hR=(-.04,-.30,1.28),head=(6,6,8)); R=P('shoot',gun=1,chest=(0,.04,1.17),hL=(.07,-.42,1.30),hR=(-.04,-.20,1.28))
    def f(i):
        lit=i<2; burst=i in(2,3)
        who('breaker','shoot',S if i in(0,5) else mix(S,R,[0,1,.8,.5,.2,0][i]),(c[0],c[1],zt),86,['grit','shout','shout','wide','smile','smile'][i],1); who('signals','type' if i<2 else 'stagger',P('type',head=(30,0,0)) if i<2 else mix(P('type'),P('stagger'),min(1,.5+.25*(i-2))),(13.45,.62,zt),62,'wide',5)
        cy((L[0],L[1],L[2]+.10),.24,.16,bl.mat(T['metal']),r2=.05)
        if lit: ball(L,.12,bl.mat(T['lampcol'],emit=14)); bl.light('POINT',(L[0],L[1],L[2]-.2),150,'#ffe2a0',.08)
        if i==1: tube([(11.6,2.42,zt+1.3),(12.9,2.25,zt+1.8)],.02,bl.mat('#ffffff',emit=5)); bl.light('POINT',(11.7,2.4,zt+1.3),70,'#fff4d0',.05)
        if burst: bits((L[0],L[1],L[2]-.1),90,i,.35+.55*(i-2),r0=.05); bl.light('POINT',(L[0],L[1],L[2]-.2),[500,90][i-2],'#ffe9b0',.06)
        if i>=3: bl.light('AREA',(15.3,1.5,zt+1.35),10,'#9ff0ff',.5,look=(14,1.5,zt+.8))
        bl.light('POINT',(10.2,1.4,zt+1.8),26 if not lit else 40,'#ffd98a',.1)
        bl.camera((15.55,.55+.05*i,zt+1.02),(12.55,2.32,zt+1.36),fov=66,roll=6+(4 if i==2 else 0))
    roll('shot',6,1100,700,f,only=only)
def free(only=None): # she slips him
    setup(skip=('ladder',),doors={('T',11,6):'open'}); bl.light('POINT',(9.6,.9,zt+2.0),90,'#fff0d0',.1)
    G=P('stagger',gun=2,hR=(-.46,-.20,1.40),hL=(.46,-.10,1.36)); D=P('crouch',gun=2,hR=(-.40,-.30,.90),hL=(.30,-.34,.74),chest=(0,-.18,.90)); H=P('hero',gun=2,hR=(-.42,-.34,1.10)); C1=P('reach',hR=(.20,-.66,1.28),head=(-14,-4,4)); C2=P('stagger',hR=(-.10,-.60,1.0),chest=(.05,-.26,1.05),head=(0,-22,0))
    def f(i):
        t=[0,.4,.8,1,1][i]; who('breaker','stagger' if i==0 else 'crouch' if i<3 else 'hero',[G,mix(G,D,.6),D,mix(D,H,.6),H][i],lerp((10.25,2.55,zt),(10.55,1.85,zt),t),lerp((-28,),(-70,),t)[0],['grit','grit','smile','smile','smile'][i],1); who('captain','reach' if i<2 else 'stagger',[C1,C1,mix(C1,C2,.5),C2,C2][i],lerp((8.9,2.75,zt),(9.35,2.75,zt),t),50+20*t,['shout','shout','wide','wide','wide'][i],4)
        bl.camera((9.5,.05,zt+1.05),(9.95,2.6,zt+1.0),fov=66-i,roll=8-2*i)
    roll('free',5,1000,700,f,only=only)
def call(only=None): # up the ladder
    setup(doors={('T',11,6):'open'}); bl.light('POINT',(8.2,1.4,zt+1.9),80,'#fff0d0',.1); L=tc('T',9,8)
    def f(i):
        z=[-1.15,-.80,-.45,-.12,0][i]; q=[P('reach',hR=(-.20,-.36,1.66),hL=(.20,-.36,1.44)),P('reach',hR=(-.20,-.36,1.46),hL=(.20,-.36,1.66)),P('reach',hR=(-.20,-.40,1.30),hL=(.22,-.42,1.50)),P('reach',hL=(.3,-.2,1.0)),P('reach')][i]
        who('medic','reach',q,(L[0],L[1]+(.05 if i<3 else .35),zt+z),165 if i<3 else 120,['look','look','shout','shout','shout'][i],3); who('breaker','stagger',P('stagger',gun=2,hR=(-.46,-.20,1.40)),(10.2,2.75,zt),-28,'grit',1); who('captain','reach',P('reach',hR=(.20,-.66,1.28),head=(-14 if i<2 else -50,-4,4)),(8.95,2.95,zt),50,'shout' if i<2 else 'wide',4)
        bl.camera((8.15,.18,zt+.75),(9.6,1.9,zt+1.0-.04*(4-i)),fov=66,roll=-6)
    roll('call',5,1000,700,f,only=only)
def engage(only=None): # she gets there first
    setup(skip=('ladder',)); bl.light('POINT',(8.3,.9,zt+2.0),90,'#fff0d0',.1)
    C0=P('point',hR=(-.20,-.40,1.1)); C1=P('stagger',head=(-10,22,-10)); B1=P('brace',hL=(.20,-.56,1.22),hR=(-.20,-.50,1.02),chest=(0,-.16,1.08),eL=(.9,0,-.8),eR=(-.9,0,-.8))
    def f(i):
        t=[0,.45,.85,1,1,1][i]; u=[0,0,.1,.7,1,.9][i]; x=lerp((10.6,2.3,zt),(9.15,2.62,zt),t)
        who('breaker','run' if i<2 else 'brace',run([.05,.30][i]) if i<2 else (mix(run(.45),B1,.7) if i==2 else B1),x,-78,['shout','shout','shout','shout','grit','grit'][i],1); who('captain','point' if u<.5 else 'stagger',mix(C0,C1,u),lerp((8.35,2.95,zt),(7.95,3.05,zt),u),68-30*u,['shout','wide','wide','wide','wide','grit'][i],4)
        k=[0,0,0,.07,-.04,0][i]; bl.camera((9.0,.15,zt+1.0),(8.95+k,2.7,zt+1.05+k),fov=62-i,roll=9+k*40)
    roll('engage',6,1000,760,f,only=only)
def dash(only=None): # just crossing the room
    setup(skip=('ladder',)); bl.light('POINT',(8.3,.9,zt+2.0),90,'#fff0d0',.1)
    def f(i):
        t=i/5; who('breaker','run' if i<5 else 'hero',run(.05+i/5.5) if i<5 else P('hero'),lerp((10.7,2.2,zt),(9.35,2.75,zt),t),-72 if i<5 else -50,['grit','grit','grit','grit','look','look'][i],1); who('captain','point' if i>3 else 'stand',P('stand',head=(10-9*i,-4,0)) if i<4 else P('point',hR=(-.20,-.50,1.2)),(7.95,3.1,zt),60,['look','look','look','wide','shout','shout'][i],4)
        bl.camera((9.2-.06*i,.05,zt+.8),(9.15-.05*i,2.7,zt+1.05),fov=62,roll=-6+i)
    roll('dash',6,1000,760,f,only=only)
def obey(only=None): # an order that lands
    setup(lights={'comms':True},doors={('T',11,6):'open'},amb=.16,power=70); U=P('stand',hL=(.34,-.16,1.62),hR=(-.34,-.16,1.62),head=(6,4,4),chest=(0,.03,1.2),eL=(1,.3,-.2),eR=(-1,.3,-.2)); Y=P('type',head=(10,-6,0))
    def f(i):
        t=[0,.1,.55,1,1][i]; who('signals','stand',mix(Y,U,t),lerp((14.4,1.35,zt),(13.95,1.05,zt),t),lerp((62,),(58,),t)[0],['neutral','wide','wide','wide','grit'][i],5); who('breaker','shoot',P('shoot',gun=1,hL=(.07,-.50,1.22),hR=(-.04,-.30,1.22)),(12.55,2.25,zt),62,'shout' if i in(1,2) else 'grit',1,)
        bl.camera((15.45,.30+.04*i,zt+1.10),(13.1,1.75,zt+1.28),fov=62-i,roll=-5)
    roll('obey',5,1000,760,f,only=only)
S=dict(dash=dash,obey=obey,breach=breach,hear=hear,helm=helm,medic=medic,patch=patch,grab=grab,shot=shot,free=free,call=call,engage=engage)
if __name__=='__main__':
    for a in sys.argv[1:]:
        n,_,o=a.partition(':'); t=time.time(); S[n]([int(x) for x in o.split(',')] if o else None); print('SHOT',n,round(time.time()-t),'s',flush=True)
