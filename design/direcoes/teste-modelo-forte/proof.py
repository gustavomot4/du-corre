from playwright.sync_api import sync_playwright
from marks import *
from PIL import Image
import io
with sync_playwright() as pw:
 browser=pw.chromium.launch(channel='chrome')
 p=browser.new_page(viewport=dict(width=1440,height=900))
 p.add_init_script("""window.pad={mapping:'standard',buttons:[],axes:[0,0]};navigator.getGamepads=()=>[pad]""")
 for i,n in enumerate(names):
    p.goto(Path('abc'[i]+'-'+n+'.html').resolve().as_uri())
    p.evaluate('document.fonts.ready')
    p.screenshot(path=n+'/tela.png')
    def check(key,label):
        p.evaluate(key)
        p.wait_for_timeout(85)
        assert p.locator(':focus').inner_text()==label
    check('pad.buttons[13]={pressed:true}','Garagem')
    check('pad.buttons=[];pad.axes[0]=1','Garagem')
    check('pad.axes[0]=0','Garagem')
    check('pad.axes[0]=1','Mapa')
    check('pad.axes[0]=0;pad.buttons[0]={pressed:true}','Mapa')
    assert 'Mapa' in p.locator('output').inner_text()
    p.keyboard.press('ArrowRight')
    assert p.locator(':focus').inner_text()=='Opções'
    p.keyboard.press('Enter')
    assert 'Opções' in p.locator('output').inner_text()
    print(n,'OK')
    p.goto(Path(n+'/marca/icone.svg').resolve().as_uri())
    p.set_viewport_size(dict(width=256,height=256))
    icon=Image.open(io.BytesIO(p.screenshot()))
    icon.save(n+'/app.ico',sizes=[(z,z) for z in (16,24,32,48,64,96,128,256)])
    icon.save(n+'/app.png')
    p.set_viewport_size(dict(width=1440,height=900))
 html="""<!doctype html><meta charset=utf-8><style>@font-face{font-family:Archivo;src:url(../fontes/archivo-latin-standard-normal.woff2)}*{box-sizing:border-box}body{margin:0;background:#101116;color:#edeef1;font:550 22px Archivo}section{display:grid;grid-template-columns:1260px 550px;height:788px;gap:18px;margin:24px}aside{display:grid;grid-template-rows:105px 1fr 1fr}header{display:flex;align-items:center;gap:24px;padding:0 28px;font-size:36px;font-weight:750}article{display:flex;flex-direction:column;justify-content:space-between;padding:28px}article img{height:185px;width:100%;object-fit:contain}small{letter-spacing:3px;font-weight:750}div{display:flex;height:36px}i{flex:1}header img{width:72px}span{color:#9ba2ac;font-size:23px} </style>"""
 for i,n in enumerate(names):
    html+=f'<section><img width="1260" src="{n}/tela.png"><aside><header><img src="{n}/app.png"><span>{"ABC"[i]}</span>{titles[i]}</header>'
    for mode,t in [('noite','escuro'),('dia','claro')]:
        c=palette(n,t)
        colors=[c[k] for k in ['surface','line','muted','on-background','primary','primary-soft','danger']]
        html+=f'<article style="background:{c["background"]};color:{c["on-background"]}"><small>{mode.upper()}</small><img src="{n}/marca/{mode}.svg"><div>'+''.join(f'<i style="background:{col}"></i>' for col in colors)+'</div></article>'
    html+='</aside></section>'
 Path('index.html').write_text(html,encoding='utf8')
 p.set_viewport_size(dict(width=1876,height=2460))
 p.goto(Path('index.html').resolve().as_uri())
 p.evaluate('document.fonts.ready')
 p.screenshot(path='prancha.png')
 Image.open('prancha.png').resize((938,1230)).save('preview.png')
 browser.close()


