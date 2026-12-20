from pathlib import Path
from playwright.sync_api import sync_playwright
from PIL import Image
from io import BytesIO
import sys
names=['vao','plantao','lastro']
titles=['Vão','Plantão','Lastro']
with sync_playwright() as pw:
 browser=pw.chromium.launch(channel='chrome')
 p=browser.new_page(viewport={'width':1440,'height':900})
 def board(name,body,w,h):
    doc=Path(name+'.html')
    doc.write_text("""<!doctype html><meta charset="utf-8"><style>@font-face{font-family:Archivo;src:url(../../fontes/archivo-latin-standard-normal.woff2)}body{margin:0;background:#111319;color:#dee5ec;font:650 24px Archivo}section{display:grid;grid-template-columns:1fr 1fr}article{position:relative;display:grid;place-items:center}b{position:absolute;top:26px;left:34px;font-weight:600}span{font-size:18px;letter-spacing:3px;position:absolute;top:32px;right:35px}img{display:block;object-fit:contain}</style>"""+body,encoding='utf8')
    p.set_viewport_size(dict(width=w,height=h))
    p.goto(doc.resolve().as_uri())
    p.evaluate('document.fonts.ready')
    p.screenshot(path=name+'.png')
 html=''
 for i,n in enumerate(names):
    html+='<section>'
    for k,t in enumerate(['noite','dia']):
        bg=['#111419','#0e1613','#191210'][i] if not k else ['#f4f7fb','#f3f8f6','#fbf5f4'][i]
        ink='#e4e8ef' if not k else '#141820'
        html+=f'<article style="height:444px;background:{bg};color:{ink}"><b>{"ABC"[i]}　{titles[i]}</b><span>{t.upper()}</span><img style="margin-top:48px" width="650" height="318" src="../{n}/marca/{t}.svg"></article>'
    html+='</section>'
 board('logos',html,1600,1332)
 if 'logos' in sys.argv:sys.exit()
 p.set_viewport_size(dict(width=1440,height=900))
 html=''
 for i,n in enumerate(names):
    file='abc'[i]+'-'+n+'.html'
    page=Path('..',file).read_text(encoding='utf-8-sig').replace('<meta charset="utf-8">','<meta charset="utf-8"><base href="../">').replace(n+'/street.webp','hatch-v3/'+n+'/street.webp')
    Path(file).write_text(page,encoding='utf8')
    p.goto(Path(file).resolve().as_uri())
    p.evaluate('document.fonts.ready')
    p.screenshot(path=n+'/tela.png')
    p.keyboard.press('ArrowDown')
    assert p.locator(':focus').inner_text()=='Garagem'
    html+='<section>'
    for k,title in enumerate(['ANTES','AGORA']):
        src=('../hatch-v2/' if k==0 else '')+n+'/tela.png'
        html+=f'<article style="height:535px"><b>{titles[i]}</b><span>{title}</span><img width="720" height="450" style="margin-top:65px" src="{src}"></article>'
    html+='</section>'
 board('comparacao',html,1440,1605)
 browser.close()

