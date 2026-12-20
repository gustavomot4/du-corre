from playwright.sync_api import sync_playwright
from pathlib import Path
from PIL import Image
with sync_playwright() as pw:
 b=pw.chromium.launch(channel='chrome',args=['--enable-unsafe-swiftshader'])
 p=b.new_page(viewport={'width':2000,'height':1150})
 p.on('pageerror',lambda e:print(e))
 def tweak(route):
    s=Path('../carro/render.html').read_text().replace('if (m.emissive)',"""if(p.material=='lanterna') o.emissive=new THREE.Color('#ff1921');
    if(p.material=='farol') o.emissive=new THREE.Color('#d6edff');
    if (m.emissive)""").replace('scene.add(floor);','').replace('0xff2236','0xff1227').replace('0x2f6bff','0x005aff')
    route.fulfill(body=s,content_type='text/html')
 p.route('**/render.html*',tweak)
 for name,cam,c,l in [('vao','-4.5,1.05,3.8','686675','giroflex'),('plantao','0.2,1.4,6','18ac91','garoa'),('lastro','4.8,1.05,-3.5','f1470a','lanterna')]:
    p.goto(Path('../carro/render.html').resolve().as_uri()+f'?cam={cam}&cor=%23{c}&luz={l}')
    p.wait_for_function("document.title=='pronto'",timeout=12000)
    im=Image.open(__import__('io').BytesIO(p.screenshot(omit_background=True)))
    im=im.crop(im.getbbox())
    print(name,im.size)
    im.save(name+'/car.png')
 b.close()
