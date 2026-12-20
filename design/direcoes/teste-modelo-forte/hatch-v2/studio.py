import bpy,sys,math
from mathutils import Vector
from pathlib import Path
bpy.ops.wm.read_factory_settings(use_empty=True)
scene=bpy.context.scene
scene.render.engine='CYCLES'
scene.cycles.samples=10
scene.cycles.max_bounces=3
scene.cycles.use_denoising=True
scene.render.film_transparent=True
scene.render.resolution_x=1600
scene.render.resolution_y=900
scene.render.resolution_percentage=60 if 'test' in sys.argv else 100
scene.render.image_settings.color_mode='RGBA'
scene.view_settings.view_transform='AgX'
scene.view_settings.look='AgX - Medium High Contrast'
scene.world=bpy.data.worlds.new('City')
scene.world.color=(.22,.24,.29)
bpy.ops.import_scene.gltf(filepath=str(Path('hatch.glb').resolve()))
def material(name):
 return next(n for n in bpy.data.materials[name].node_tree.nodes if n.type=='BSDF_PRINCIPLED').inputs
for m in ['pintura','pinturaDet']:
 p=material(m)
 p['Coat Weight'].default_value=.74
 p['Coat Roughness'].default_value=.095
 p['Roughness'].default_value=.24
 p['Metallic'].default_value=.66
for m,c,v in [('lampada',(.83,.91,1,1),2.8),('brake',(1,.002,.001,1),2.3),('lanterna',(.65,.001,.002,1),.26),('pisca',(1,.21,.02,1),.44)]:
 p=material(m)
 p['Emission Color'].default_value=c
 p['Emission Strength'].default_value=v
material('vidroEscuro')['Base Color'].default_value=(.013,.022,.036,1)
material('vidroEscuro')['Roughness'].default_value=.18
material('lanterna')['Roughness'].default_value=.38
material('brake')['Roughness'].default_value=.38
material('vidroEscuro')['Specular IOR Level'].default_value=.15
# Placas de exposição em ambas as pontas.
for sign in (1,-1):
 bpy.ops.object.text_add(location=(1.969*sign,0,.393 if sign==1 else .629),rotation=(math.pi/2,0,math.pi/2*sign))
 txt=bpy.context.object
 txt.data.font=bpy.data.fonts.load(str(Path('../../../../gerado/fontes/dc-vao.ttf').resolve()))
 txt.data.body='DU CORRE'
 txt.data.size=.076
 txt.data.align_x='CENTER';txt.data.align_y='CENTER'
 txt.data.materials.append(bpy.data.materials['lanternaBranca'])
def aim(obj,point=(0,0,.62)):
 obj.rotation_euler=(Vector(point)-obj.location).to_track_quat('-Z','Y').to_euler()
def lamp(pos,w,h,power,color):
 bpy.ops.object.light_add(type='AREA',location=pos)
 obj=bpy.context.object
 aim(obj)
 obj.data.shape='RECTANGLE'
 obj.data.size=w;obj.data.size_y=h
 obj.data.energy=power;obj.data.color=color
 return obj.data
lamp((0,0,5),6,1.3,460,(.81,.88,1))
lamp((4,1,3.6),4,.33,250,(1,.9,.81))
lamp((-3,-1,3.2),3,.33,200,(.8,.87,1))
lamp((1,-5,1.7),6,.23,135,(.7,.8,1))
lamp((-1,5,1.7),6,.26,150,(.9,.92,1))
back=lamp((-4,2,1.7),3,.48,240,(1,0,0))
front=lamp((3,-2,2.4),4,.42,255,(0,.3,1))
bpy.ops.object.camera_add()
cam=bpy.context.object;scene.camera=cam
cam.data.lens=52
for i,(n,pos,paint,c1,c2) in enumerate([
 ('vao',(-5.25,-5.15,1.37),(.105,.122,.175),(1,.008,.021),(.03,.19,1)),
 ('plantao',(.28,-6.58,1.31),(.007,.245,.181),(.86,.55,.23),(.06,1,.76)),
 ('lastro',(5.55,4.55,1.24),(.74,.090,.008),(1,.03,.008),(1,.46,.12))]):
 if 'test' in sys.argv and i==1:continue
 cam.location=pos;aim(cam,(0,0,.73))
 back.color=c1;front.color=c2
 for m in ['pintura','pinturaDet']:material(m)['Base Color'].default_value=(*paint,1)
 Path(n).mkdir(exist_ok=True)
 scene.render.filepath=str(Path(n,'raw.png').resolve())
 bpy.ops.render.render(write_still=True)


