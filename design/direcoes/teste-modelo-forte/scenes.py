from PIL import Image,ImageDraw,ImageFilter
import numpy as np,random,math
from typefaces import names
W,H=1440,900
Y,X=np.ogrid[:H,:W]
def rgb(v):return np.uint8(np.clip(v,0,255))
def scene(i,n):
 rng=random.Random(214+i);r=rng.randint
 noise=np.random.default_rng(392+i)
 cold,warm=[((38,108,255),(255,18,52)),((15,250,192),(255,154,72)),((255,91,23),(255,32,15))][i]
 floor=[546,532,566][i]
 bg=np.zeros((H,W,3))+[7,10,17]
 def glow(x,y,rx,ry,c,power=1):
    x1=max(0,int(x-rx*2.6));x2=min(W,int(x+rx*2.6+1));y1=max(0,int(y-ry*2.6));y2=min(H,int(y+ry*2.6+1))
    bg[y1:y2,x1:x2]+=np.exp(-((X[:,x1:x2]-x)/rx)**2-((Y[y1:y2]-y)/ry)**2)[...,None]*np.array(c)*power
 glow([1000,700,460][i],420,740,380,cold,.54)
 im=Image.fromarray(rgb(bg));d=ImageDraw.Draw(im)
 lights=[]
 for layer in range(3):
    x=-41
    while x<W:
        w=r(44,142);y=r(40+layer*95,370+layer*58)
        color=tuple(int(t*(.33-.12*layer)+6) for t in im.getpixel((max(x,0),min(y+80,520))))
        d.rectangle((x,y,x+w,floor),color)
        d.rectangle((x+12,y-12,x+w-16,y),color)
        if r(0,3)==1:
            d.line((x+22,y-70,x+22,y),color,2);lights.append((x+22,y-70,(255,18,30),2))
        for h in range(y+6,floor,12+layer*4):
            for a in range(x+4,x+w-6,10+layer*4):
                if r(0,9)>2:continue
                tint=rng.choice([cold,(255,192,121),(175,210,250)])
                d.rectangle((a,h,a+r(3,8),h+r(2,6)),tuple(int(t*r(18,76)/100) for t in tint))
        x+=w+r(-9,32)
 # Torres de transmissão da Paulista, fiação e passarela.
 for x,top in [(884,68),(933,135),(396,92)]:
    for z in range(0,229,12):
        w=2+z//16
        d.line([(x-w,top+z),(x+w,top+z+12),(x+w,top+z),(x-w,top+z+12)],'#090e18',2)
        if z%60==0:lights.append((x,top+z,(255,30,25),2))
    d.line((x,top-53,x,top+15),'#090e18',3);lights.append((x,top-53,(255,20,10),2))
 for x in range(10,W,19):lights.append((x,r(471,520),rng.choice([warm,cold,(250,205,159)]),r(1,4)))
 im=im.filter(ImageFilter.GaussianBlur(2.1));d=ImageDraw.Draw(im)
 for x,y,c,s in lights:d.ellipse((x-s,y-s,x+s,y+s),c)
 if i==1:
    d.rectangle((190,0,1250,533),'#0a1c1d')
    for x in range(240,1250,240):
        d.rectangle((x,0,x+226,501),'#122627')
        for y in range(4,501,8):d.line((x,y,x+226,y),'#081616',3)
    for x in [175,1244]:
        d.rectangle((x,0,x+23,534),'#091317')
        d.rectangle((x+4,140,x+8,481),'#baffe9')
        for y in range(391,526,29):d.polygon([(x+13,y),(x+23,y-8),(x+23,y+4),(x+13,y+12)],'#e29a41')
    for x in [267,935]:
        d.line((x,67,x+214,67),'#caffec',5)
 else:
    for x in ([1310,652] if i==0 else [152,781]):
        d.line((x,121,x+5,540),'#060910',10)
        for h in [155,187,222]:
            d.line((x-26,h,x+28,h),'#060910',5)
            for z in range(3):
                d.line([(t,h+z*6+75*math.sin((t-x)/660*math.pi)+.06*(t-x)) for t in range(-4,1450,4)],'#0a0c12',r(1,3))
    for x,y in ([(1190,164),(1003,286),(834,359)] if i==0 else [(315,167),(550,265),(712,348)]):
        d.line([(x+68,540),(x+68,y+25),(x+44,y),(x,y)],'#090c12',5)
        d.line((x,y,x+29,y),'#fff1d5',4)
        lights.append((x+13,y,(192,223,255) if not i else (255,143,61),9))
    d.rectangle((0,517,W,floor),'#10121d')
    d.line((0,517,W,517),'#60596a',2)
 bg=np.array(im.filter(ImageFilter.GaussianBlur(1.1)),float)
 for x,y,c,s in lights:
    if i==1 and 200<x<1240:continue
    glow(x,y,s*4,s*3,c,.39)
    if s==9:glow(x,y,110,88,c,.34);glow(x,y,143,2,c,.52)
 if i==1:
    for x in [180,1249]:glow(x,320,34,252,cold,.65)
    for x in [370,1042]:glow(x,68,167,26,cold,.46)
 glow([1230,740,60][i],466,523,167,cold,.43)
 glow([535,70,902][i],490,228,119,warm,.64)
 if i==0:
    for x,c in [(493,warm),(1360,cold)]:
        glow(x,482,108,7,c,1);glow(x,482,15,6,(250,240,246),1)
 # Reflexos quebrados na lâmina de água.
 def ripple(data):
    h=len(data)
    dx=noise.normal(0,1,(h,W))*4+noise.normal(0,1,(h,1))*8
    dy=noise.normal(0,1,(h,W))*9
    return data[np.clip(np.arange(h)[:,None]+dy,0,h-1).astype(int),np.clip(X+dx,0,W-1).astype(int)]
 bg[floor:]=ripple(bg[floor-1:2*floor-H-1:-1])*.52+[7,9,14]
 for x,c in [([522,176,895][i],warm),([1290,1254,240][i],cold)]:
    glow(x,624,68,237,c,.45);glow(x,637,180,204,c,.19)
 w=[850,918,883][i];x=[506,261,46][i];bottom=[744,659,744][i]
 car=Image.open(n+'/car.png');h=round(w*car.height/car.width)
 car=np.array(car.resize((w,h),Image.Resampling.LANCZOS),float)
 pix=car[:,:,:3]
 v,u=np.ogrid[:h,:w]
 lum=pix.mean(axis=2)/255
 if not i:
    pix[:]=pix**1.8/255**.8*np.array([.68,.63,.86])+[1,3,9]
    pix[:]+=((u/w)**2*lum)[...,None]*[0,46,185]
    pix[:]+=np.exp(-((u-140)/175)**2)[...,None]*lum[...,None]*[80,0,0]
 elif i==1:pix[:]=pix**1.55/255**.55*[.75,.97,1.04]
 else:pix[:]=pix**1.55/255**.55*[.96,.75,.63]
 for a,b,rx,ry,c in [[(0,.52,.022,.088,warm),(.308,.51,.044,.068,warm)],[],[(.034,.58,.042,.033,(188,219,255)),(.31,.59,.088,.043,(192,216,255))]][i]:
    z=((u/w-a)/rx)**2+((v/h-b)/ry)**2
    pix[:]+=np.exp(-z)[...,None]*c*(2 if not i else .73)
    glow(x+a*w,bottom-h+b*h,110,4,c,.7)
 alpha=car[:,:,3:]/255
 reflection=np.zeros_like(bg)
 reflection[bottom-h:bottom,x:x+w]=pix*alpha
 bg[bottom-36:]+=ripple(reflection[bottom-1:2*bottom-H-37:-1])*.24
 bg[floor:]*=np.maximum(.15,noise.normal(1,.32,(H-floor,W,1)))
 bg*=1-.91*np.exp(-((X-x-w/2)/(.55*w))**6-((Y-bottom+37)/58)**2)[...,None]
 for a,b in [[(.49,1),(.91,.80)],[(.153,1),(.837,1)],[(.427,1),(.918,.77)]][i]:bg*=1-.98*np.exp(-((X-x-w*a)/87)**2-((Y-bottom+h*(1-b))/14)**2)[...,None]
 region=bg[bottom-h:bottom,x:x+w]
 region[:]=region*(1-alpha)+alpha*pix
 for a,b,c in [[(.308,.51,warm),(0,.52,warm)],[],[(.31,.59,(186,210,255)),(.03,.58,(195,215,255))]][i]:
    glow(x+w*a,bottom-h+h*b,59,42,c,.5 if not i else .24)
    glow(x+w*a,bottom-h+h*b,161,2,c,.33)
 if i!=1:
    shade=np.clip((X if not i else W-X)/550,0,1)**2
    bg=bg*(.06+.94*shade[...,None])+np.array([6,8,14] if not i else [15,8,7])*(1-shade[...,None])
    if not i:
        glow(116,209,175,74,warm,.32);glow(531,186,158,81,cold,.36)
 else:glow(716,194,325,143,cold,.095)
 bg*=np.clip((915-Y)/166,.13,1)[...,None]
 bg+=noise.normal(0,2.7,(H,W,1))
 im=Image.fromarray(rgb(bg));d=ImageDraw.Draw(im,'RGBA')
 for _ in range(1650 if not i else 440):
    a=r(0,W);b=r(0,H);l=r(3,19)
    d.line((a,b,a-l*.28,b+l),(202,220,255,r(3,28)))
 im.save(n+'/street.webp',quality=94)
if __name__=='__main__':
 for i,n in enumerate(names):scene(i,n)

