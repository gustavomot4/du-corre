from PIL import Image
out=Image.new('RGB',(1575,3*118))
for j,n in enumerate(['vao','plantao','lastro']):
 im=Image.open(n+'/marca/prancha-marca.png')
 for k,y in enumerate([203,3245,4175]):
    for i,h in enumerate([158 if k else 0]):
        out.paste(im.crop((60,y+h,585,y+h+118)),(525*j,k*118))
out.save('sample.png')


