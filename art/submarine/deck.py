"""Deck plan. Bow is +x (right), port is y=0 side (up), starboard y=8. One char = one tile.
 # bulkhead (a full tile thick)  D door tile  L ladder tile  S stairs tile
 lower-case letters = the floor of a room. Everything else about the sub derives from this."""
ROOMS={ # id:(deck,x0,y0,w,h,name)
 'engineU':('T',0,2,4,5,'Engine'),'command':('T',5,0,6,4,'Command'),'mess':('T',5,5,6,4,'Mess hall'),
 'dorms':('T',12,0,4,4,'Dorms'),'comms':('T',12,5,4,4,'Comms'),'weapons':('T',17,2,4,5,'Weapons'),
 'engineL':('B',0,2,4,5,'Engine'),'life':('B',5,0,6,4,'Life support'),'brig':('B',5,5,6,4,'Brig'),
 'ballastP':('B',12,0,4,4,'Ballast, port'),'ballastS':('B',12,5,4,4,'Ballast, starboard'),'cargo':('B',17,2,4,5,'Cargo'),
}
DOORS=[('T',4,3),('T',4,5),('T',8,4),('T',11,1),('T',11,6),('T',16,3),('T',16,5),
       ('B',4,3),('B',4,5),('B',7,4),('B',11,2),('B',11,6),('B',16,3),('B',16,5)]
LADDERS=[(9,8),(19,4)]      # brig<->mess, cargo<->weapons
STAIRS=[(0,4),(1,4)]       # engine, both decks
COMPUTERS=[('T',9,0),('T',15,7)]
W,H=21,9
def room_at(d,x,y):
    for k,(dd,x0,y0,w,h,n) in ROOMS.items():
        if dd==d and x0<=x<x0+w and y0<=y<y0+h: return k
def door_links():
    out={}
    for d,x,y in DOORS:
        a=room_at(d,x-1,y),room_at(d,x+1,y); b=room_at(d,x,y-1),room_at(d,x,y+1)
        pair=a if all(a) else b
        out[(d,x,y)]=pair
    return out
def check():
    ok=True
    def t(c,m):
        nonlocal ok; ok&=bool(c); print('PASS' if c else 'FAIL',m)
    for k,(d,x0,y0,w,h,n) in ROOMS.items():
        s,l=sorted((w,h)); t(2<=s<=4 and 4<=l<=6,f'{k} {s}x{l} within 2x4..4x6')
    tiles={}
    for k,(d,x0,y0,w,h,n) in ROOMS.items():
        for x in range(x0,x0+w):
            for y in range(y0,y0+h): assert (d,x,y) not in tiles; tiles[(d,x,y)]=k
    t(all(q not in tiles for q in DOORS),'doors sit on their own tiles')
    L=door_links(); t(all(all(v) for v in L.values()),'every door joins two rooms')
    n=lambda r:sum(r in v for v in L.values())
    t(n('command')==3,'command: 3 doors'); t(n('brig')==3,'brig: 3 doors')
    t(all(('B',x,y) in tiles and ('T',x,y) in tiles for x,y in LADDERS),'ladders land in a room on both decks')
    t(room_at('B',*LADDERS[0])=='brig','brig has a ladder')
    c,b=ROOMS['command'],ROOMS['brig']; t(c[0]=='T' and b[0]=='B' and c[2]<4<b[2] and abs(c[1]+c[3]/2-W/2)<3 and c[1]==b[1],'command midships port top, brig midships starboard bottom')
    t(sum(k.startswith('ballast') for k in ROOMS)==2 and all(ROOMS[k][0]=='B' for k in ROOMS if k.startswith('ballast')),'2 ballast rooms, bottom deck')
    t(ROOMS['engineU'][1:5]==ROOMS['engineL'][1:5] and ROOMS['engineU'][1]==0,'engine at the stern, both decks tall, stairs')
    t(len(COMPUTERS)==2 and all((q[0],q[1],q[2]) in tiles for q in COMPUTERS),'two computers')
    g={k:set() for k in ROOMS}
    for a,b in L.values(): g[a].add(b); g[b].add(a)
    for x,y in LADDERS+STAIRS: a,b=room_at('T',x,y),room_at('B',x,y); g[a].add(b); g[b].add(a)
    t(all(len(v)>=2 for v in g.values()),'no dead ends: every room has 2+ ways out')
    for cut in g:
        rest=set(g)-{cut}; s=[next(iter(rest))]; seen=set(s)
        while s:
            for m in g[s.pop()]-seen-{cut}: seen.add(m); s.append(m)
        if seen!=rest: t(False,f'removing {cut} splits the sub')
    t(True,'no single room is a chokepoint for the whole sub')
    names={r[5].split(',')[0] for r in ROOMS.values()}
    t({'Command','Brig','Engine','Ballast','Mess hall','Dorms','Weapons','Comms','Cargo','Life support'}<=names,'all ten named rooms present')
    return ok
def text():
    for d in 'TB':
        print('top deck' if d=='T' else 'bottom deck')
        for y in range(H):
            print(''.join('D' if (d,x,y) in DOORS else 'L' if (x,y) in LADDERS else 'S' if (x,y) in STAIRS else (ROOMS[room_at(d,x,y)][5][0].lower() if room_at(d,x,y) else '#') for x in range(W)))
if __name__=='__main__': text(); print('ALL OK' if check() else 'BROKEN')
