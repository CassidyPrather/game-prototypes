import json
"""palettes.json: everything the game needs to wear a palette."""
from pal import *
from export_keys import KEYS
hexs=lambda c:'#%02x%02x%02x'%tuple(int(round(float(v)*255)) for v in np.clip(c,0,1))
ORDER=['tideh','tide','tidep','fire','night','nook','five']
NM=dict(tideh='Brass and tide, half painted',tide='Brass and tide, hatched',tidep='Brass and tide, painted',fire='Cold water',night='Night shift',nook='Wirenook’s own',five='Five inks')
DARKKEY=set('hull keel wain floorb frame console dark door pipe sill cloth no cap leaf'.split())
def one(k):
    p=PALS[k]; ship={}
    for key in KEYS:
        if p.warm: r=[p.ix[x] for x in p.warm]; t=[r[0],r[1],r[2],r[3]] if key in DARKKEY else [r[1],r[2],r[4],r[5]]
        else: i=p.ix[p.set[key]]; t=[p.DP[i],p.SH[i],i,p.HI[i]]
        ship[key]=[hexs(p.B[j]) for j in t]
    cast_={c:[hexs(p.P[j]) for j in (p.DP[p.ix[v]],p.SH[p.ix[v]],p.ix[v])] for c,v in p.cast.items()}
    u=p.ui; soft=p.P[0]*p.setline+p.B[p.ix[p.sea[1]]]*(1-p.setline)
    return dict(id=k,name=NM[k],paint=p.paint,ink=hexs(p.P[0]),ship_line=hexs(soft),rim=u['rim'],screen=u['screen'],light=u['light'],sea=[hexs(p.P[p.ix[x]]) for x in p.sea],hijackers=p.hij,crew=p.crew,alarm=p.inks.get('alarm',p.inks.get('coral')),ui=dict(ground=u['ground'],text=u['text'],pick=u['pick'],bar=u['bar']),inks=p.inks,ship=ship,cast=cast_)
if __name__=='__main__': json.dump(dict(note='ship: [deep, shade, base, high] per paint key. cast: [deep, shade, base] per costume ink. Ship colours are already pulled back; never draw a person with them.',costume=list(cast.C),palettes=[one(k) for k in ORDER]),open('proto/kit/palettes.json','w'),indent=1,ensure_ascii=False); print('ok')
