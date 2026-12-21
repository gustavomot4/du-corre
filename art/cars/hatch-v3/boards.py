from pathlib import Path
from playwright.sync_api import sync_playwright
from PIL import Image

HERE = Path(__file__).resolve().parent

with sync_playwright() as pw:
 browser=pw.chromium.launch(channel='chrome', args=['--disable-gpu'])
 p=browser.new_page()
 def render(name,rows):
    w=1600
    html="""<!doctype html><html lang="pt-BR"><meta charset="utf-8"><style>
    @font-face{font-family:Archivo;src:url(../../brand/fonts/archivo-latin-standard-normal.woff2)}
    body{margin:0;background:#1a202a;font:600 25px Archivo;color:#e9ecf2}
    section{display:flex;gap:3px;padding-bottom:3px}
    article{flex:1;position:relative;overflow:hidden;background:linear-gradient(#bec6ce,#eef1f3 65%,#cbd1d8)}
    header{height:84px;box-sizing:border-box;padding:26px 40px;display:flex;justify-content:space-between;align-items:center}
    span{font-size:18px;letter-spacing:3px;color:#b4c8e6}
    b{position:absolute;left:34px;top:28px;letter-spacing:2px;font-size:19px;color:#34404d}
    img{position:absolute;display:block;left:50%;transform:translateX(-50%);filter:drop-shadow(0 10px 6px #15233135)}
    i{position:absolute;left:50%;transform:translateX(-50%);background:radial-gradient(ellipse at center,#0a0e14b0,transparent 69%);height:19%}
    </style>"""
    height=0
    for title,sub,h,cols in rows:
        html+=f'<header>{title}<span>{sub}</span></header><section>'
        height+=h+87
        for src,caption,sw in cols:
            im=Image.open(HERE / (src+'.png'))
            box=im.getbbox()
            print(src,im.size,box)
            assert box[1]>0 and box[3]<im.height and box[2]<im.width and box[0]>0
            f=min((w/len(cols))*.92/(box[2]-box[0]),h*.81/(box[3]-box[1]))
            top=h*.895-f*box[3]
            offset=(im.width-box[2]-box[0])*f/2
            wheels={'perspectiva':[(.522,.988),(.904,.706)],'lateral':[(.14,.988),(.805,.994)],'frente':[(.08,.97),(.92,.97)],'traseira':[(.09,.98),(.91,.98)]}
            shadows=''.join(f'<i style="left:calc(50% + {(u-.5)*(box[2]-box[0])*f}px);top:{top+(box[1]+v*(box[3]-box[1]))*f-h*.025}px;height:7%;width:23%"></i>' for u,v in wheels[src.replace('old-','')])
            html+=f'<article style="height:{h}px"><i style="bottom:2%;width:{sw}%;transform:translateX(-50%) rotate({-10 if "perspectiva" in src else 0}deg);bottom:{13 if "perspectiva" in src else 2}%"></i>{shadows}<img src="{src}.png" style="left:calc(50% + {offset}px);width:{im.width*f}px;top:{top}px"><b>{caption}</b></article>'
        html+='</section>'
    file=HERE / (name+'.html');file.write_bytes(html.encode('utf8'))
    p.set_viewport_size(dict(width=w,height=height));p.goto(file.resolve().as_uri())
    p.evaluate('document.fonts.ready');p.screenshot(path=HERE / (name+'.png'))
 render('dianteira',[('Du Corre   /   Dianteira','MESMA CÂMERA E LUZ',590,[('old-frente','ANTES',96),('frente','AGORA',96)]),('Vista em três quartos','HATCH   /   03',495,[('old-perspectiva','ANTES',109),('perspectiva','AGORA',109)])])
 render('estudio',[('Du Corre   /   Hatch de cinco portas','ESTUDO 03',795,[('perspectiva','',101)]),('Perfil e traseira','LUZ DE ESTÚDIO',504,[('lateral','',112),('traseira','',86)])])
 browser.close()
