"""Shared bits for every screen: icons, the Space Trucking runes, the Sand Nomad marks."""
M64=(1<<64)-1
def splitmix(state,salt):
    z=(state+0x9E3779B97F4A7C15+salt*0xBF58476D1CE4E5B9)&M64; z=((z^(z>>30))*0xBF58476D1CE4E5B9)&M64; z=((z^(z>>27))*0x94D049BB133111EB)&M64; return z^(z>>31)
def rune_path(ch,x,y,size):
    h=splitmix(0xAD5111,ord(ch)); p=lambda n:(round(x+((h>>n)%4)/3*size,2),round(y+((h>>(n+8))%5)/4*size*1.4,2)); pts=[p(0),p(16),p(32),p(48)]
    return 'M'+' L'.join(f'{a} {b}' for a,b in pts)
def runes(text,size=14,color='currentColor',w=2.2,gap=1.55,lines=None,label=True):
    L=lines or [text]; W=max(len(l) for l in L)*size*gap; H=len(L)*size*2.1; d=[]
    for j,l in enumerate(L):
        off=(W-len(l)*size*gap)/2
        for i,c in enumerate(l):
            if c!=' ': d.append(rune_path(c,off+i*size*gap+size*.25,j*size*2.1+size*.35,size))
    return f'<svg role="img" aria-label="Runes" width="{W:.0f}" height="{H:.0f}" viewBox="0 0 {W:.0f} {H:.0f}" style="display: block; flex: none"><path d="{" ".join(d)}" fill="none" stroke="{color}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"></path></svg>'
IC=dict( # 24 grid, stroked
 walk='M13.5 4.2a1.6 1.6 0 1 0 .1 0M12.5 8.5 9 11l-2 .5M12.5 8.5l.5 5-3 2.5-1.5 4.5M13 13.5l3 2 1 5M12.8 9l2.7 2.6 2.8-.4',
 engage='M4 12h9M9.5 7.5 14 12l-4.5 4.5M17 5v14M20.5 5v14',
 breach='M5 4v16M5 4h6M5 20h6M11 12h9M16.5 8.5 20 12l-3.5 3.5M9 8l2 2M9 16l2-2',
 shoot='M3 13h11l4-3M14 13v3H9l-1.5 4H5l1-4M20 5l1.5-1.5M20.5 9H22.5M17.5 5 17 3',
 use='M4 5h16v10H4zM8 19h8M12 15v4M8 9l2 1.5L8 12M12.5 12H16',
 lock='M6 11h12v9H6zM8.5 11V8a3.5 3.5 0 0 1 7 0v3M12 14.5v2.5',
 patch='M4.5 14.5l10-10a3.5 3.5 0 0 1 5 5l-10 10a3.5 3.5 0 0 1-5-5zM9.5 9.5l5 5M11 13h.01M13 11h.01',
 mend='M12 20S4 15.2 4 9.4A4.2 4.2 0 0 1 12 7.6a4.2 4.2 0 0 1 8 1.8C20 15.2 12 20 12 20zM12 10v5M9.5 12.5h5',
 unseal='M12 4a8 8 0 1 0 8 8M12 8v8M8 12h8M17 3l4 4-3.5 1',
 focus='M12 8.5a3.5 3.5 0 1 0 .01 0M12 3v2.5M12 18.5V21M3 12h2.5M18.5 12H21',
 course='M12 3a9 9 0 1 0 .01 0M15.5 8.5l-2 5-5 2 2-5z', beacon='M12 13v8M9 21h6M12 9.5a1.8 1.8 0 1 0 .01 0M7.5 15a6 6 0 0 1 0-8.500M16.500 15a6 6 0 0 0 0-8.500M4.500 18a10.200 10.200 0 0 1 0-14.500M19.500 18a10.200 10.200 0 0 0 0-14.500',
 hull='M3 12c0-4 4-6 9-6s9 2 9 6-4 6-9 6-9-2-9-6zM8 12h.01M12 12h.01M16 12h.01', play='M7 4.500v15l12-7.500z', undo='M9 7 4.500 11.500 9 16M4.500 11.500H15a4.500 4.500 0 0 1 0 9h-3', flip='M4 8h13M13 4l4 4-4 4M20 16H7M11 12l-4 4 4 4', pause='M8 5v14M16 5v14', skip='M5 5v14l9-7zM18 5v14', close='M6 6l12 12M18 6 6 18', again='M19 12a7 7 0 1 1-2-5M17.500 3v4h-4', eye='M2.500 12S6 5.500 12 5.500 21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12zM12 9.500a2.500 2.500 0 1 0 .01 0', deckup='M4 15l8-4 8 4-8 4zM12 8V3M9 5.500 12 3l3 2.500', log='M5 5h14M5 10h14M5 15h9M5 20h6')
def icon(n,s=24,color='currentColor',w=2,fill='none'): return f'<svg aria-hidden="true" width="{s}" height="{s}" viewBox="0 0 24 24" style="display: block; flex: none"><path d="{IC[n]}" fill="{fill}" stroke="{color}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"></path></svg>'
MOT=dict(bliss=('#ffc439','M4 4h16c0 6-3.500 9-6.200 10v3.500L17 21H7l3.200-3.500V14C7.500 13 4 10 4 4z'),repose=('#00a2cc','M12 3a4.300 4.300 0 0 1 3.700 6.500A4.300 4.300 0 1 1 13.300 16l1.700 5H9l1.700-5a4.300 4.300 0 1 1-2.400-6.500A4.300 4.300 0 0 1 12 3z'),love=('#e8303a','M12 21S3 15 3 8.700A4.700 4.700 0 0 1 12 6.500a4.700 4.700 0 0 1 9 2.200C21 15 12 21 12 21z'),pain=('#b04dff','M12 2l3.200 8L12 22 8.800 10z'),zeal=('#ff7800','M12 2l8 10-8 10L4 12z'),hate=('#6a5a86','M12 2c2 4 9 7 9 12a4.300 4.300 0 0 1-7.500 2.800L15 21H9l1.500-4.200A4.300 4.300 0 0 1 3 14c0-5 7-8 9-12z'))
def mark(n,s=24,color=None,stroke=None): return f'<svg aria-hidden="true" width="{s}" height="{s}" viewBox="0 0 24 24" style="display: block; flex: none"><path d="{MOT[n][1]}" fill="{color or MOT[n][0]}" stroke="{stroke or "none"}" stroke-width="1.500" stroke-linejoin="round"></path></svg>'
LOJ=dict(stop='ko sisti',what='ma fasnu',nowait='mi na denpa',help='ko sidju mi',water='lo djacu',yay='ui sai',see='mi viska do')
