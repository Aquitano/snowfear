# /// script
# dependencies = ["pillow", "numpy"]
# ///
"""Cuts the nine survivors out of reference.png and puts the poses of each into a picture of its own.

Run it with `uv run assets/survivors/poses.py` after a change. Everything is made of the pixels of the
reference: legs move, packs come from the hiker and the bar from the drifter. The reference shows
everybody from one side only, so there is one view, which the game turns over for the way to the left.

The lower half of each picture holds the band around the arm in grey, which the game tints when there
are two players.
"""
from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

HERE = Path(__file__).parent
SCALE = 88 / 405
CELL = (136, 116)
FEET = (62, 98)

def shrink(image, scale=SCALE):
    """smaller, without the backdrop bleeding in at the edge"""
    a = np.asarray(image.convert("RGBA")).astype(np.float32) / 255
    size = (max(1, round(image.width * scale)), max(1, round(image.height * scale)))
    small = lambda c: np.asarray(Image.fromarray(c).resize(size, Image.LANCZOS))
    alpha = small(a[..., 3])
    rgb = np.stack([small(a[..., i] * a[..., 3]) for i in range(3)], -1) / np.maximum(alpha, 1e-3)[..., None]
    out = np.dstack([np.clip(rgb, 0, 1), np.ones_like(alpha)]) * 255
    out[alpha <= 0.5] = 0
    return out.round().astype(np.uint8)

def cut_out(sheet):
    """the nine figures without the specks around them, row by row"""
    w, h = sheet.size
    pixels = np.asarray(sheet)
    solid, seen, found = pixels[..., 3] >= 200, np.zeros((h, w), bool), {}
    for y0 in range(0, h, 3):
        for x0 in range(0, w, 3):
            if not solid[y0, x0] or seen[y0, x0]:
                continue
            queue, points = deque([(x0, y0)]), []
            seen[y0, x0] = True
            while queue:
                x, y = queue.popleft()
                points.append((y, x))
                for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                    if 0 <= nx < w and 0 <= ny < h and solid[ny, nx] and not seen[ny, nx]:
                        seen[ny, nx] = True
                        queue.append((nx, ny))
            if len(points) < 8000:
                continue
            ys, xs = np.array(points).T
            out = np.zeros((np.ptp(ys) + 1, np.ptp(xs) + 1, 4), np.uint8)
            out[ys - ys.min(), xs - xs.min(), :3] = pixels[ys, xs, :3]
            out[ys - ys.min(), xs - xs.min(), 3] = 255
            middle = (ys.min() + ys.max()) / 2 / (h / 3), (xs.min() + xs.max()) / 2 / (w / 3)
            found[int(middle[0]) * 3 + int(middle[1])] = Image.fromarray(out)
    return [found[k] for k in range(9)]

LARGE = cut_out(Image.open(HERE / "reference.png").convert("RGBA"))
P = [shrink(image) for image in LARGE]

def poly(im,pts):
    m=Image.new("L",(im.shape[1],im.shape[0]),0); ImageDraw.Draw(m).polygon(pts,fill=1); return np.asarray(m).astype(bool)
def inner(im,d=2):
    a=im[...,3]>0; p=np.pad(a,d)
    r=a.copy()
    for dy in range(-d,d+1):
        for dx in range(-d,d+1):
            if abs(dx)+abs(dy)<=d: r&=p[d+dy:d+dy+a.shape[0],d+dx:d+dx+a.shape[1]]
    return r
def rim(im):
    """an ink line where a cut has left none"""
    e=(im[...,3]>0)&~inner(im,1); light=im[...,:3].max(-1)>40; blue=im[...,2].astype(int)>im[...,0].astype(int)+12
    im[e&light&~blue]=(16,16,19,255)
def put(im,piece,x,y):
    h,w=piece.shape[:2]; a=im[max(y,0):y+h,max(x,0):x+w]; p=piece[max(-y,0):,max(-x,0):][:a.shape[0],:a.shape[1]]
    m=p[...,3]>0; a[m]=p[m]
def only(im,pts):
    o=im.copy(); o[~poly(im,pts)]=0; return o
def pack_of(hiker):
    p=only(hiker,[(0,6),(24,6),(27,14),(20,23),(18,28),(11,34),(9,54),(0,54)])[6:54,0:28]; rim(p); return p

# Where the near and the far leg begin, and the column between them.
LEGS=[(68,61,28),(76,70,30),(67,62,30),(69,65,30),(67,60,25),(68,63,34),(68,64,29),(68,62,35),(75,67,31)]
# Where the band sits on the near sleeve, and where the near glove is.
BAND=[(4,36),(1,39),(3,42),(2,38),(3,38),(2,43),(2,39),(10,39),(6,43)]
GLOVE=[(3,58,19,68),(4,58,19,68),(4,58,19,68),(4,60,17,70),None,(5,60,21,69),(2,58,17,68),(11,60,24,69),(10,55,23,66)]
STEP=[(0,0,0,0,0),(5,2,-4,-2,2),(0,-3,0,0,0),(-4,-2,5,2,2),(5,2,-2,-1,1)]

def band_of(k):
    m=np.zeros_like(P[k]); s=only(P[0],[(4,35),(7,35),(20,42),(19,48),(12,47),(3,42)])[34:49,3:21]
    grey=s[...,:3].astype(int); s[(np.ptp(grey,axis=-1)>16)|(grey.max(-1)<70)]=0
    # wide enough for the sleeve
    x,y=BAND[k]; put(m,s,x,y-1); m[~inner(P[k],1)]=0
    return m

def legs(im,k):
    near,far,mid=LEGS[k]; yy,xx=np.mgrid[:im.shape[0],:im.shape[1]]
    # Below the far boot everything belongs to the near one.
    below=yy>np.nonzero(im[:,mid+8:,3].any(1))[0].max()
    n=(yy>=near)&((xx<mid)|below); f=(yy>=far)&(xx>=mid)&~below
    if k==8: f&=~((xx>42)&(yy<70))
    if k in(0,2): n&=~((xx<9)&(yy<70))
    keep=1 if k in(1,3) else 5 if k!=4 else 4
    # The coat keeps a bit of each leg, or steps would open gaps under it.
    body=im.copy(); body[(n&(yy>=near+keep))|(f&(yy>=far+keep))]=0
    out=[]
    for m,top in((n,near),(f,far)):
        leg=im.copy(); leg[~m]=0
        for up in range(1,7):  # goes on behind the coat
            row=leg[top].copy(); leg[top-up][body[top-up,:,3]>0]=row[body[top-up,:,3]>0]
        out.append(leg)
    return body,out[0],out[1]

def soles(k):
    """the middle of the ground between the feet"""
    a=P[k][...,3]>0; mid=LEGS[k][2]; n=np.nonzero(a[70:,:mid]); f=np.nonzero(a[68:,mid:])
    return round((n[1].mean()+f[1].mean()+mid)/2), round((n[0].max()+70+f[0].max()+68)/2)-3

def canvas(): return np.zeros((CELL[1],CELL[0],4),np.uint8)

def lean(im,by):
    out=np.zeros_like(im)
    for y in range(im.shape[0]):
        d=round(by*(1-y/70)) if y<70 else 0
        out[y]=np.roll(im[y],d,axis=0)
    return out

def tool(is_bar,angle):
    if is_bar:
        s=1/SCALE; big=np.asarray(LARGE[8]).copy(); pts=[(50,51),(54.5,51),(60,40),(69,42),(69,29),(56,29),(49,46)]
        big[~poly(big,[(x*s,y*s) for x,y in pts])]=0; piece=Image.fromarray(big).crop((round(48*s),round(29*s),LARGE[8].width,round(52*s)))
        grip=(3.5*s,21*s); angle+=24
    else:
        piece=Image.new("RGBA",(60,150)); d=ImageDraw.Draw(piece); s=1/SCALE
        d.rectangle((23,40,37,146),fill=(16,16,19,255)); d.rectangle((27,44,33,142),fill=(84,64,50,255)); d.rectangle((27,44,29,142),fill=(104,82,66,255))
        d.polygon([(8,8),(52,8),(52,40),(40,54),(20,54),(8,40)],fill=(16,16,19,255)); d.polygon([(13,13),(47,13),(47,38),(37,49),(23,49),(13,38)],fill=(90,90,94,255)); d.polygon([(13,13),(24,13),(24,46),(13,36)],fill=(122,122,127,255))
        grip=(30,136)
    w,h=piece.size; side=round(2*(w+h)); big=Image.new("RGBA",(side,side)); big.paste(piece,(round(side/2-grip[0]),round(side/2-grip[1])))
    out=shrink(big.rotate(angle,Image.BICUBIC)); return out  # the grip is in its middle

def pose(k,frame,load,is_bar):
    body,near,far=legs(P[k],k); nx,ny,fx,fy,bob=STEP[frame]
    band=band_of(k); ox,oy=soles(k); X,Y=FEET[0]-ox,FEET[1]-oy
    out,tint=canvas(),canvas()
    tilt=0 if frame<4 else 6
    if k==8 and frame==4:
        body[only(body,[(48,51),(55,51),(60,42),(68,42),(68,29),(54,29),(48,46)])[...,3]>0]=0; rim(body)
    if tilt:
        body,band=(lean(np.pad(im,((0,0),(8,8),(0,0))),tilt) for im in (body,band)); lx=8
    else: lx=0
    bag=pack_of(P[7]); bag=bag[(20 if load<2 else 0):]
    bag_y=(26 if load<2 else 6)
    left=np.nonzero(P[k][30:44,:,3].any(0))[0].min()
    if load and k!=7: put(out,bag,X+left-7,Y+bob+bag_y)
    put(out,far,X+fx,Y+fy); put(out,near,X+nx,Y+ny); put(out,body,X-lx,Y+bob); put(tint,band,X-lx,Y+bob)
    if frame==4:
        t=tool(is_bar or k==8,-114); gx,gy=FEET[0]+15,FEET[1]-29
        put(out,t,gx-t.shape[1]//2,gy-t.shape[0]//2)
        q=GLOVE[k] or GLOVE[0]; fist=P[k if GLOVE[k] else 0][q[1]:q[3],q[0]:q[2]].copy(); rim(fist)
        put(out,fist,gx-fist.shape[1]//2,gy-fist.shape[0]//2)
    return out,tint

def fallen(k):
    turned=[LARGE[k]]; b=band_of(k); big=Image.fromarray(b).resize(LARGE[k].size,Image.NEAREST); out=[]
    for im in (LARGE[k],big):
        side=700; c=Image.new("RGBA",(side,side)); c.paste(im,((side-im.width)//2,(side-im.height)//2)); s=shrink(c.rotate(-116,Image.BICUBIC)); cell=canvas(); put(cell,s,FEET[0]-s.shape[1]//2,FEET[1]-17-s.shape[0]//2); out.append(cell)
    return out

# Standing, three steps, a blow with the shovel and one with the bar. The same again with half a bag and
# with a full one, and last the one who lies down.
NAMES="lineman officer trapper welder student hunter miner hiker drifter".split()
for k,name in enumerate(NAMES):
    cells=[pose(k,min(f,4),load,f==5) for load in range(3) for f in range(6)]+[fallen(k)]
    Image.fromarray(np.concatenate([np.concatenate([c[i] for c in cells],1) for i in range(2)])).save(HERE/f"{name}.png",optimize=True)
