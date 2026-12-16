import cairocffi as cairo, math, os, hashlib
D='./cache/'
def hexc(h): h=h.lstrip('#'); return [int(h[i:i+2],16)/255 for i in(0,2,4)]
def face(skin,expr='neutral',iris='#6d2c95',brow='#1b1238',extra=(),fem=True,sleepy=False):
    """Painted on the front of the head. Coordinates are head-local: x right of picture = character's left... (u flips nothing: -x is picture left)"""
    fn=D+'face_'+hashlib.md5(repr((skin,expr,iris,brow,tuple(extra),fem,sleepy,open(__file__).read())).encode()).hexdigest()[:12]+'.png'
    if os.path.exists(fn): return fn
    N=1024; s=cairo.ImageSurface(cairo.FORMAT_ARGB32,N,N); c=cairo.Context(s); c.set_source_rgb(*hexc(skin)); c.paint()
    k=N/.36; c.scale(k,-k); c.translate(.18,-.16)   # x in [-.18,.18], z in [-.20,.16]
    ink=hexc('#1b1238'); sk=hexc(skin); dk=[v*.68 for v in sk]; c.set_line_cap(cairo.LINE_CAP_ROUND); c.set_line_join(cairo.LINE_JOIN_ROUND)
    ow={'neutral':.019,'shout':.024,'grit':.013,'wide':.030,'smile':.012,'look':.018}[expr]
    if sleepy: ow*=.72
    c.set_source_rgba(*[min(1,v*1.02) for v in sk[:1]],sk[1]*.72,sk[2]*.70,.35)
    for sx in(1,-1): c.save(); c.translate(sx*.078,-.045); c.scale(1,.55); c.arc(0,0,.026,0,7); c.restore(); c.fill()
    for sx in(1,-1):
        c.save(); c.translate(sx*.056,-.002); c.scale(sx,1)
        w=.031
        def lid():
            c.move_to(-w,-.004); c.curve_to(-w*.6,ow*1.05,w*.35,ow*1.25,w*1.02,ow*.35); c.curve_to(w*.7,-ow*.85,-w*.4,-ow*1.0,-w,-.004); c.close_path()
        lid(); c.set_source_rgb(.97,.98,1); c.fill_preserve(); c.save(); c.clip()
        ir=.0185 if expr!='wide' else .013; ix=-.002 if expr!='look' else -.010*sx
        c.set_source_rgb(*hexc(iris)); c.arc(ix,.002,ir,0,7); c.fill(); c.set_source_rgb(*ink); c.arc(ix,.002,ir*.52,0,7); c.fill()
        c.set_source_rgba(*ink,.45); c.rectangle(-.05,ow*.55,.1,.03); c.fill(); c.restore()
        c.set_source_rgb(1,1,1); c.arc(ix+.006*sx,.008,.0045,0,7); c.fill()
        c.set_source_rgb(*ink); c.set_line_width(.0075 if fem else .006); c.move_to(-w,-.004); c.curve_to(-w*.6,ow*1.05,w*.35,ow*1.25,w*1.04,ow*.35); 
        if fem: c.line_to(w*1.32,ow*.75)
        c.stroke(); c.set_line_width(.0028); c.move_to(w*.9,-ow*.2); c.curve_to(w*.5,-ow*.95,-w*.1,-ow*.95,-w*.5,-ow*.75); c.stroke()
        # brow
        c.set_source_rgb(*hexc(brow)); by=.036+ow*.35; tilt={'neutral':.004,'shout':-.016,'grit':-.018,'wide':.014,'smile':.007,'look':-.004}[expr]; t=.0075 if fem else .011
        c.move_to(-w*1.05,by+tilt); c.curve_to(-w*.2,by+.012+tilt*.2,w*.6,by+.012-tilt*.3,w*1.3,by-.002-tilt*.5); c.curve_to(w*.5,by+.004-t*.4,-w*.2,by+.002-t*.6,-w*1.05,by+tilt-t*1.2); c.close_path(); c.fill()
        c.restore()
    c.set_source_rgb(*dk); c.set_line_width(.0045); c.move_to(.004,-.048); c.curve_to(.012,-.054,-.008,-.058,-.012,-.050); c.stroke()
    my=-.093; c.set_source_rgb(*ink)
    if expr in('neutral','look'): c.set_line_width(.0055); c.move_to(-.026,my); c.curve_to(-.01,my-.004,.012,my-.003,.028,my+.003); c.stroke(); c.set_source_rgb(*dk); c.set_line_width(.004); c.move_to(-.010,my-.016); c.line_to(.010,my-.016); c.stroke()
    if expr=='smile': c.set_line_width(.0060); c.move_to(-.034,my+.004); c.curve_to(-.014,my-.012,.016,my-.012,.040,my+.012); c.stroke()
    if expr in('shout','wide'):
        h=.034 if expr=='shout' else .020; w=.034 if expr=='shout' else .017
        c.move_to(-w,my+.010); c.curve_to(-w*.4,my+.016,w*.4,my+.016,w,my+.010); c.curve_to(w*1.05,my-h*.6,w*.5,my-h,0,my-h); c.curve_to(-w*.5,my-h,-w*1.05,my-h*.6,-w,my+.010); c.close_path(); c.fill_preserve(); c.save(); c.clip()
        c.set_source_rgb(.97,.98,1); c.rectangle(-.05,my+.004,.1,.02); c.fill(); c.set_source_rgb(*hexc('#e0526a')); c.save(); c.translate(0,my-h*.95); c.scale(1,.6); c.arc(0,0,.022,0,7); c.restore(); c.fill(); c.restore()
    if expr=='grit':
        c.rectangle(-.034,my-.012,.068,.024); c.fill(); c.set_source_rgb(.97,.98,1); c.rectangle(-.030,my-.008,.060,.016); c.fill(); c.set_source_rgb(*ink); c.set_line_width(.003)
        for x in(-.018,-.006,.006,.018): c.move_to(x,my-.008); c.line_to(x,my+.008); c.stroke()
        c.move_to(-.030,my); c.line_to(.030,my); c.stroke()
    if 'scar' in extra: c.set_source_rgb(*[min(1,v*1.45) for v in sk]); c.set_line_width(.006); c.move_to(.030,.055); c.line_to(.062,-.055); c.stroke()
    if 'freckles' in extra:
        c.set_source_rgba(*dk,.9)
        for x,y in((.05,-.036),(.066,-.030),(.080,-.040),(.062,-.048),(-.05,-.036),(-.066,-.030),(-.080,-.040),(-.062,-.048)): c.arc(x,y,.0032,0,7); c.fill()
    if 'plaster' in extra:
        c.save(); c.translate(0,-.028); c.rotate(.1); c.set_source_rgb(*hexc('#ffe27a')); c.rectangle(-.032,-.009,.064,.018); c.fill(); c.restore()
    s.write_to_png(fn); return fn
WHO={'breaker':dict(iris='#ff8a3d',brow='#d7fbff',extra=('scar',)),'splicer':dict(iris='#1f8a94',brow='#6d2c95',extra=('freckles',)),'medic':dict(iris='#1f8a94',brow='#a01565',sleepy=True),
 'captain':dict(iris='#365fc6',brow='#c9cfe0',fem=False),'signals':dict(iris='#ffb347',brow='#1b1238'),'engineer':dict(iris='#6b4030',brow='#6b4030',fem=False,extra=('plaster',))}
