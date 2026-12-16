from pal import *
import glob,sys
FD=dict(breach=(-.3,-.75,.5),hear=(.7,-.3,.5),helm=(.3,.85,.35),medic=(.7,-.5,.5),patch=(-.1,-.9,.4),grab=(-.1,-.85,.5),shot=(-.6,-.6,.5),free=(-.2,-.85,.5),call=(-.5,-.75,.45),engage=(-.2,-.85,.5),dash=(-.2,-.85,.5),obey=(.6,-.5,.5))
if __name__=='__main__':
    p=PALS[sys.argv[2]]; ims=[cv2.resize(look(load(f),p,.36,fd=FD[s]),(420,int(420*load(f)['z'].shape[0]/420))) for s in sys.argv[3:] for f in sorted(glob.glob(f'prev/an_{s}[0-9].exr'))]
    H=max(i.shape[0] for i in ims); r=-(-len(ims)//4); S=np.ones((r*H,1680,3),'f4')
    for j,m in enumerate(ims): S[(j//4)*H:(j//4)*H+m.shape[0],(j%4)*420:(j%4)*420+420]=m
    save(sys.argv[1],S)
