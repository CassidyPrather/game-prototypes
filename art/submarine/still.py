"""Planning views on the same set: the ghost of a planned walk, the shot through the wall, the whole boat."""
import bl,sub,deck,cast,sys,json,math
from sub import *
import s4
from s4 import T,setworld,CAM,FOV
R='./render/'; zt=ZT+.03
def who(n,p,at,yaw,e,i,res=.011,ov=None): return bl.person(n,p,at,yaw=yaw,idx=i,expr=e,res=res,ov=ov)
def ghost():
    bl.reset(); bl.world('#ffffff',1); who('breaker','run',(9.35,3.1,zt),-128,'grit',1); bl.camera(*CAM,fov=FOV); bl.render(R+'pl_ghost.exr',2880,1620,1)
SC=((8.5,-3.9,ZT+3.7),(12.45,2.2,ZT+1.12)); SF=52
def ppl():
    who('breaker','shoot',(10.45,2.4,zt),84,'grit',1,.009,dict(gun=1,hL=(.07,-.50,1.36),hR=(-.04,-.30,1.27))); who('signals','type',(14.5,1.5,zt),62,'neutral',5); who('captain','point',(8.5,3.5,zt),-30,'neutral',4)
def shoot():
    L=(13.4,2.4,zt+1.95)
    for j in(0,1):
        setworld(clip=(lambda P:np.maximum(np.maximum(.02-P[...,1],P[...,2]-(ZT+RH-.12)),-np.maximum(np.maximum(10.95-P[...,0],P[...,0]-12.05),np.maximum(ZT+.12-P[...,2],P[...,1]-3.98)))) if j else (lambda P:np.maximum(.02-P[...,1],P[...,2]-(ZT+RH-.12))),power=50,skip=('messlamp','commslamp','ladder'),doors={('T',11,6):'open'})
        if j: pass
        ppl(); bl.light('POINT',(8.6,2.2,zt+2.0),60,'#ffd58a',.1); bl.light('POINT',(L[0],L[1],L[2]-.2),80,'#ffd58a',.1); bl.light('SUN',(0,0,0),.6,'#cfe0ff',.03,look=(.5,.9,-1.2))
        cy((L[0],L[1],L[2]+.12),.26,.18,bl.mat(T['metal']),r2=.05); ball(L,.14,bl.mat('#ffe9b0',emit=14)); bl.camera(*SC,fov=SF); json.dump(dict(lamp=screen(L),signals=screen((14.5,1.5,zt+1.6)),sfeet=screen((14.5,1.5,zt))),open(R+'pl_shoot.json','w')); bl.render(R+f'pl_shoot{j}.exr',2520,864,8)
    bl.reset(); bl.world('#ffffff',1); ppl(); bl.camera(*SC,fov=SF); bl.render(R+'pl_shoot2.exr',2520,864,1)
def boat():
    LT=dict(ballastS=False,ballastP=False,cargo=False,weapons=False,comms=True,dorms=False)
    setworld(amb=.16,clip=section,power=70,res=.05); bl.world('#8fb8c8',.20)
    for k,v in LT.items(): pass
    outside(T); P=[('breaker','shoot',84,'grit',1),('captain','point',-20,'shout',4),('signals','type',52,'wide',5),('medic','run',66,'look',3),('engineer','brace',170,'grit',6),('splicer','type',180,'smile',2)]
    for n,p,yw,e,i in P: who(n,p,tc(*TURN[n]),yw,e,i)
    water_tiles(T,[('B',x,y) for x in(12,13,14,15) for y in(5,6,7,8)],.62); water_tiles(T,[('B',x,y) for x in range(5,11) for y in(5,6,7,8)],.16); water_tiles(T,[('B',11,6)],.4)
    spray(T,(14.6,.15,1.5),n=40); bl.light('SUN',(0,0,0),1.1,'#cfe8f0',.03,look=(-.6,2.2,-1.6)); bl.camera((10.4,-46,9.6),(10.4,3.0,3.1),fov=26.5); json.dump(where(),open(R+'pl_boat.json','w')); bl.render(R+'pl_boat.exr',2880,1180,10)
if __name__=='__main__':
    for k in sys.argv[1:]: globals()[k]()
