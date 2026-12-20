from pathlib import Path
import math,unicodedata,string,random
from shapely import LineString,Polygon,union_all,box
from shapely.affinity import scale,translate,skew,rotate
from shapely.geometry.polygon import orient
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.agl import UV2AGL

# Coordenadas da linha central. O gesto muda conforme o instrumento.
alphabet={
'A':'0099 3000 6099/1163 4963','B':'0099 0000 4500 6012 6036 4548 0048/4548 6060 6087 4599 0099',
'C':'6015 4700 1400 0014 0085 1499 4799 6084','D':'0000 3700 6019 6080 3799 0099 0000',
'E':'6000 0000 0099 6099/0049 4749','F':'6000 0000 0099/0049 4749','G':'6015 4700 1400 0014 0085 1499 4799 6084 6053 3353',
'H':'0000 0099/6000 6099/0048 6048','I':'1000 5000/3000 3099/1099 5099','J':'6000 6083 4599 1599 0084 0074',
'K':'0000 0099/6000 0058/2536 6099','L':'0000 0099 6099','M':'0099 0000 3058 6000 6099','N':'0099 0000 6099 6000',
'O':'1600 4400 6016 6083 4499 1699 0083 0016 1600','P':'0099 0000 4500 6015 6041 4556 0056',
'Q':'1600 4400 6016 6083 4499 1699 0083 0016 1600/3673 6399','R':'0099 0000 4500 6014 6036 4352 0052/3052 6199',
'S':'6010 4900 1200 0012 0037 1249 4850 6062 6087 4899 1299 0088','T':'0000 6000/3000 3099',
'U':'0000 0082 1799 4399 6082 6000','V':'0000 3099 6000','W':'0000 1099 3043 5099 6000','X':'0000 6099/0099 6000','Y':'0000 3051 6000/3051 3099','Z':'0000 6000 0099 6099',
'0':'1500 4500 6015 6084 4599 1599 0084 0015 1500/0068 6031','1':'0719 3000 3099/0499 5699',
'2':'0015 1500 4500 6015 6039 0079 0099 6099','3':'0000 6000 2945 4845 6058 6086 4799 1299 0089',
'4':'4100 0066 6466/4800 4899','5':'6000 0000 0046 4746 6060 6085 4699 0099','6':'5400 2700 0028 0084 1599 4599 6084 6061 4546 0046',
'7':'0000 6000 1799','8':'1248 0036 0012 1200 4800 6012 6036 4848 1248 0060 0087 1299 4899 6087 6060 4848',
'9':'0699 3399 6071 6015 4500 1500 0015 0038 1553 6053',
'.':'3097 3099',',':'3095 2599',':':'3030 3032/3097 3099',';':'3030 3032/3095 2599','!':'3000 3064/3097 3099',
'?':'0016 1500 4500 6015 6036 3055 3064/3097 3099','-':'0750 5350','+':'0050 6050/3018 3082','=':'0030 6030/0070 6070','/':'0099 6000',
'(':'4500 2020 2079 4599',')':'1500 4020 4079 1599','[':'4500 1500 1599 4599',']':'1500 4500 4599 1599',
'"':'1200 1222/4800 4822',"'":'3000 3022','%':'0099 6000/0005 0018/6081 6094','#':'1700 1099/5000 4399/0030 6030/0070 6070','_':'0099 6099',
'&':'6061 2499 0099 0070 4825 4811 3700 1300 0012 0027 6099','*':'3010 3068/0519 5559/0559 5519',
'<':'5510 0550 5590','>':'0510 5550 0590','|':'3000 3099','\\':'0000 6099','@':'6049 6040 3540 3566 6066 6009 5000 1000 0010 0088 1099 6099',
'^':'0530 3000 5530','~':'0049 1538 4560 6049','`':'1500 3520','{':'4600 2400 2440 0649 2459 2499 4699','}':'1400 3600 3640 5449 3659 3699 1499'}
alphabet['$']=alphabet['S']
accents={'́':[(20,-23),(43,-34)],'̀':[(17,-34),(40,-23)],'̂':[(9,-23),(30,-35),(51,-23)],'̃':[(5,-24),(17,-32),(42,-23),(55,-31)],'̈':[(12,-28),(12,-27)],'̧':[(31,100),(38,116),(18,124)]}
names=['vao','plantao','lastro']
titles=['Vão','Plantão','Lastro']
out=Path('../../../gerado/fontes')
out.mkdir(parents=True,exist_ok=True)
def poly(s):
 return Polygon([tuple(map(float,p.split(','))) for p in s.split()])
blocks={
'D':poly('-12,-12 45,-12 72,10 72,89 45,111 -12,111')-poly('15,11 35,11 45,20 45,79 35,88 15,88'),
'U':poly('-12,-12 15,-12 15,81 22,88 39,88 45,81 45,-12 72,-12 72,92 50,111 9,111 -12,92'),
'C':poly('72,32 45,32 45,17 39,11 21,11 15,17 15,82 21,88 39,88 45,82 45,66 72,66 72,92 50,111 10,111 -12,92 -12,7 10,-12 50,-12 72,7'),
'O':poly('-12,7 10,-12 50,-12 72,7 72,92 50,111 10,111 -12,92')-poly('15,17 21,11 39,11 45,17 45,82 39,88 21,88 15,82'),
'R':poly('-12,-12 51,-12 72,6 72,44 55,58 77,111 47,111 28,64 15,64 15,111 -12,111')-poly('15,11 38,11 45,17 45,35 38,41 15,41'),
'E':poly('-12,-12 72,-12 72,11 15,11 15,37 61,37 61,60 15,60 15,88 72,88 72,111 -12,111')}
def shape(c,i):
 base,*mark=unicodedata.normalize('NFD',c.upper())
 if c==' ':return Polygon()
 g=[]
 for path in alphabet[base].split('/'):
    pts=[(int(t[:2]),int(t[2:])) for t in path.split()]
    if i==1:
        for _ in range(3):
            loop=pts[0]==pts[-1]
            pts=[r for p,q in zip(pts,pts[1:]) for r in [tuple(.75*a+.25*b for a,b in zip(p,q)),tuple(.25*a+.75*b for a,b in zip(p,q))]] if loop else [pts[0]]+[r for p,q in zip(pts,pts[1:]) for r in [tuple(.75*a+.25*b for a,b in zip(p,q)),tuple(.25*a+.75*b for a,b in zip(p,q))]]+[pts[-1]]
            if loop:pts.append(pts[0])
        g.append(LineString(pts).buffer(9,quad_segs=5))
    elif i==0:g.append(LineString(pts).buffer(10,cap_style=3,join_style=2,mitre_limit=1.4))
    else:
        for (x,y),(u,v) in zip(pts,pts[1:]):
            g.append(union_all([poly(f'{a-13},{b+9} {a+10},{b-12} {a+14},{b+4} {a-8},{b+12}') for a,b in [(x,y),(u,v)]]).convex_hull)
 if i==1 and base=='D':g=[box(-9,-9,27,108).union(box(16,-9,69,108).buffer(0)).buffer(-24).buffer(24).union(box(-9,-9,23,108))-box(9,9,51,90).buffer(-15).buffer(15)]
 if i==2 and base=='A':g=[poly('-13,109 18,-6 42,-11 74,108 48,109 42,84 17,84 10,109')-poly('20,63 30,20 40,63')]
 if i==0 and base in blocks:g=[blocks[base]]
 if base=='$':g.append(box(25,-23,35,122))
 if base in ',;':g.append(poly('21,94 39,98 20,122 14,119'))
 if mark:
    g.append(LineString(accents[mark[0]]).buffer(6))
    if mark[0]=='̈':g.append(box(42,-34,54,-22))
 s=union_all(g).simplify(.23)
 return skew(scale(s,[.79,1.35,.93][i],1,origin=(0,0)),xs=[0,0,-17][i],origin=(0,99))
def rings(s):
 for p in getattr(s,'geoms',[s]):
    if p.is_empty:continue
    p=orient(p,1)
    for r in [p.exterior,*p.interiors]:yield list(r.coords)[:-1]
def build(i,n):
 chars=string.printable[:95]+'ÁÀÂÃÉÊÍÓÔÕÚÜÇáàâãéêíóôõúüç'
 glyphs={};metrics={};cmap={}
 for c in ' '+chars:
    key=UV2AGL.get(ord(c),'uni%04X'%ord(c))
    cmap[ord(c)]=key
    s=shape(c,i)
    pen=TTGlyphPen(None)
    width=50
    if not s.is_empty:
        a,b,x,y=s.bounds
        width=x-a+14
        if c.isdigit():width=[90,133,130][i]
        for ring in rings(s):
            pts=[(round((u-(x+a)/2+width/2)*6),round((111-v)*6)) for u,v in ring]
            pen.moveTo(pts[0])
            for point in pts[1:]:pen.lineTo(point)
            pen.closePath()
    glyphs[key]=pen.glyph()
    metrics[key]=(round(width*6),round((width-x+a)*3) if c!=' ' else 0)
 glyphs['.notdef']=glyphs['question'];metrics['.notdef']=metrics['question']
 f=FontBuilder(1000,isTTF=True)
 f.setupGlyphOrder(['.notdef']+list(cmap.values()))
 f.setupCharacterMap(cmap);f.setupGlyf(glyphs);f.setupHorizontalMetrics(metrics)
 f.setupHorizontalHeader(ascent=940,descent=-160)
 f.setupNameTable(dict(familyName='Du Corre '+titles[i],styleName='Regular',psName='DuCorre-'+n.title(),uniqueFontIdentifier='DuCorre-'+n+'-1',fullName='Du Corre '+titles[i]))
 f.setupOS2(sTypoAscender=940,sTypoDescender=-160,usWinAscent=940,usWinDescent=160)
 f.setupPost();f.font.recalcTimestamp=False;f.font['head'].created=f.font['head'].modified=3800000000
 for ext in ['ttf','woff2']:
    file=out/('dc-'+n+'.'+ext)
    f.font.flavor=None if ext=='ttf' else ext
    f.save(file)
    assert set(map(ord,chars))<=TTFont(file).getBestCmap().keys()
if __name__=='__main__':
 for i,n in enumerate(names):build(i,n)


