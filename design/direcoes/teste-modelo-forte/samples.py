from typefaces import *
from PIL import Image,ImageFont,ImageDraw
im=Image.new('RGB',(1680,900),'#111419')
d=ImageDraw.Draw(im)
for i,n in enumerate(names):
 for j,(size,s) in enumerate([(48,'ABCDEFGHIJKLMNOPQRSTUVWXYZ'),(48,'Não há pão, ação e coração: R$ 1.234,56 às 14:30'),(48,'0123456789   GARAGEM    OPÇÕES    BORA'),(16,'Não há pão, ação e coração: R$ 1.234,56 às 14:30'),(14,'Não há pão, ação e coração: R$ 1.234,56 às 14:30')]):
    d.text((25,i*300+[15,80,145,210,240][j]),s,font=ImageFont.truetype(out/('dc-'+n+'.ttf'),size),fill=['#b1cfff','#52ebc5','#febba9'][i])
im.save('fontes.png')
