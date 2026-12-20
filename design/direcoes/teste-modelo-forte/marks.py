from typefaces import *
import re
def palette(n,t):
 return dict(re.findall(r'  ([a-z-]+): "(#[0-9a-f]+)"',Path(n,t+'.txt').read_text(encoding='utf-8-sig')))
def word(txt,i):
 letters=[]
 x=0
 for j,c in enumerate(txt):
    if c==' ':x+=21;continue
    s=shape(c,i)
    a,b,r,y=s.bounds
    if i==2:
        s=rotate(s,[4,-4,2,-4,3][j],origin='center')
        s=translate(s,0,[0,-4,1,4,-3][j])
    letters.append(translate(s,x-a,0))
    x+=r-a+[10,10,-13][i]
 return union_all(letters)
def design(i):
 if i==0:
    return skew(word('DU CORRE',0),xs=-6,origin=(0,110)),None
 if i==1:
    du=translate(scale(word('DU',1),.78,.78,origin=(0,0)),202,-104)
    line=LineString([(12,-51),(175,-51)]).buffer(7).union(LineString([(409,-51),(572,-51)]).buffer(7))
    return word('CORRE',1),du.union(line)
 du=translate(scale(word('DU',2),.86,.86,origin=(0,0)),55,-126)
 stroke=poly('-25,141 62,118 424,118 316,128 116,137 26,153 49,144')
 s=union_all([word('CORRE',2),du])
 rng=random.Random(42)
 cuts=[]
 for j in range(340):
    x=rng.randrange(-10,470);y=rng.randrange(-130,115)
    cuts.append(Polygon([(x,y),(x+rng.randrange(4,46),y-rng.randrange(1,7)),(x,y+rng.uniform(.25,1.8))]))
 return rotate(s.difference(union_all(cuts)),-9,origin=(0,0)),rotate(stroke,-9,origin=(0,0))
def path(s):
 return ''.join('M'+' '.join(f'{x:.2f},{y:.2f}' for x,y in r)+'Z' for r in rings(s))
def svg(v,content):return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{v}">{content}</svg>'
def save(i,n):
 folder=Path(n,'marca')
 s,t=design(i)
 a,b,r,y=union_all([s,t]).bounds
 v=f'{a-6} {b-6} {r-a+12} {y-b+12}'
 for night in [True,False]:
    p=palette(n,'escuro' if night else 'claro')
    ink=p['on-background'];accent=p['primary'];name='noite' if night else 'dia'
    for flat in [True,False]:
        face=s
        if flat and i==2:face=rotate(union_all([word('CORRE',2),translate(scale(word('DU',2),.86,.86,origin=(0,0)),55,-126)]),-9,origin=(0,0))
        d=path(face)
        content=''
        if i==0 and not flat and night:
            content=f"""<defs><linearGradient id="l"><stop stop-color="#ff2149"/><stop offset=".22" stop-color="#ff7a82"/><stop offset=".47" stop-color="#545773"/><stop offset=".66" stop-color="#83d4ff"/><stop offset="1" stop-color="#1f63ff"/></linearGradient>
<linearGradient id="f" x2="0" y2="1"><stop stop-color="#424e6a"/><stop offset=".36" stop-color="#161927"/><stop offset=".76" stop-color="#080d1b"/><stop offset="1" stop-color="#293455"/></linearGradient></defs>
<path d="{d}" fill="#ff1136" transform="translate(-3 1)"/><path d="{d}" fill="#176aff" transform="translate(3 -1)"/><path d="{d}" fill="url(#f)" stroke="url(#l)" stroke-width="2.8"/>"""
        else:
            if i==2 and not flat:content=f'<path d="{d}" fill="{accent}" transform="translate(-3 5)"/>'
            if i==0 and not flat:content=f'<path d="{d}" fill="{accent}" transform="translate(4 3)"/>'
            content+=f'<path fill="{ink}" d="{d}"/>'
            if t is not None:content+=f'<path fill="{ink if flat else (p["primary-text"] if i==1 else accent)}" d="{path(t)}"/>'
        (folder/(name+('-chapa' if flat else '')+'.svg')).write_text(svg(v,content))
 icon=['M4 3H10L14 6V10L10 13H4V9H6V11H9L11 9V7L9 5H3Z','M3 5Q3 3 5 3H10Q14 3 14 8Q14 13 10 13H8V10.5H10Q11.5 10.5 11.5 8Q11.5 5.5 10 5.5H5.5V13H3Z','M3 5L7 2L12 3L14 7L10 12L3 13L5 6L8 5L6 10L9 9L11 6L10 5Z'][i]
 for app in [True,False]:
    c=['#6298ee','#52ebc5','#ff5925'][i] if app else '#151925'
    body='<rect width="16" height="16" fill="#10131a"/>' if app else ''
    body+=f'<path fill="{c}" d="{icon}"/>'
    if i==0: body+=f'<path fill="{"#ff3852" if app else c}" d="M2 6H8L7 8H2Z"/>'
    (folder/('icone.svg' if app else 'simbolo.svg')).write_text(svg('0 0 16 16',body))
if __name__=='__main__':
 for i,n in enumerate(names):save(i,n)

