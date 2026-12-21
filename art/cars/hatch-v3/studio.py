import bpy,sys,math
from mathutils import Vector
from pathlib import Path
bpy.ops.wm.read_factory_settings(use_empty=True)
scene=bpy.context.scene
scene.render.engine='CYCLES'
scene.cycles.samples=4 if 'test' in sys.argv else 12
scene.cycles.max_bounces=3
scene.cycles.use_denoising=True
scene.render.film_transparent=True
scene.render.resolution_x=1600
scene.render.resolution_y=900
scene.render.resolution_percentage=53 if 'test' in sys.argv else 100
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
 p['Coat Weight'].default_value=.38
 p['Coat Roughness'].default_value=.095
 p['Roughness'].default_value=.24
 p['Metallic'].default_value=.66
for m,c,v in [('lampada',(.83,.91,1,1),.04),('brake',(1,.002,.001,1),.12),('lanterna',(.65,.001,.002,1),.07),('pisca',(1,.21,.02,1),.44)]:
 p=material(m)
 p['Emission Color'].default_value=c
 p['Emission Strength'].default_value=v
material('vidroEscuro')['Base Color'].default_value=(.013,.022,.036,1)
material('vidroEscuro')['Roughness'].default_value=.18
material('lanterna')['Roughness'].default_value=.38
material('brake')['Roughness'].default_value=.38
material('vidroEscuro')['Specular IOR Level'].default_value=.035
# Placas de exposição em ambas as pontas.
for sign in (1,-1):
 bpy.ops.object.text_add(location=(1.972 if sign==1 else -1.970,0,.351 if sign==1 else .368),rotation=(math.pi/2,0,math.pi/2*sign))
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
lamp((4,1,3.6),4,.46,180,(1,.9,.81))
lamp((-3,-1,3.2),3,.33,200,(.8,.87,1))
lamp((1,-5,1.7),6,.23,95,(.7,.8,1))
lamp((-1,5,1.7),6,.26,95,(.9,.92,1))
back=lamp((-4,2,1.7),3,.48,240,(1,0,0))
front=lamp((3,-2,2.4),4,.42,255,(0,.3,1))
bpy.ops.object.camera_add()
cam=bpy.context.object;scene.camera=cam
cam.data.lens=50
material('lens')['Alpha'].default_value=.11
material('lens')['Specular IOR Level'].default_value=.15
material('lanterna')['Base Color'].default_value=(.19,.002,.004,1)
material('brake')['Base Color'].default_value=(.31,.003,.006,1)
material('cromado')['Base Color'].default_value=(.55,.6,.67,1)
material('rim')['Base Color'].default_value=(.41,.46,.5,1)
material('farol')['Base Color'].default_value=(.095,.124,.155,1)
material('farol')['Metallic'].default_value=.74
material('farol')['Roughness'].default_value=.13
material('cromado')['Roughness'].default_value=.3
if 'street' not in sys.argv:
 scene.world.color=(.23,.26,.31)
 for light in bpy.data.lights:
    light.color=(1,.985,.96);light.energy*=.61
 lamp((2,3,4),4,1.7,156,(1,1,1))
 lamp((-1,-3,4),5,1,120,(.85,.92,1))
 for m in ['pintura','pinturaDet']:material(m)['Base Color'].default_value=(.235,.28,.326,1)
 for name,position,lens in [('frente',(8.5,0,1.52),73),('perspectiva',(5.8,4.4,1.79),53),('lateral',(0,-10,1.14),78),('traseira',(-8.5,0,1.49),73),('costas',(-5.4,-4.65,1.63),55)]:
    if 'front' in sys.argv and name not in ['frente','perspectiva']:continue
    if 'test' in sys.argv and name=='costas':continue
    cam.location=position;aim(cam,(0,0,.74));cam.data.lens=lens
    scene.render.filepath=str(Path(name+'.png').resolve())
    bpy.ops.render.render(write_still=True)
else:
 material('lampada')['Emission Strength'].default_value=6
 material('brake')['Emission Strength'].default_value=1.5

for i,(n,pos,paint,c1,c2) in enumerate([
 ('vao',(-5.25,-5.15,1.37),(.105,.122,.175),(1,.008,.021),(.03,.19,1)),
 ('plantao',(.28,-6.58,1.31),(.007,.245,.181),(.86,.55,.23),(.06,1,.76)),
 ('lastro',(5.55,4.55,1.24),(.74,.090,.008),(1,.03,.008),(1,.46,.12))]):
 if 'street' not in sys.argv:break
 cam.location=pos;aim(cam,(0,0,.73))
 back.color=c1;front.color=c2
 for m in ['pintura','pinturaDet']:material(m)['Base Color'].default_value=(*paint,1)
 Path(n).mkdir(exist_ok=True)
 scene.render.filepath=str(Path(n,'raw.png').resolve())
 bpy.ops.render.render(write_still=True)



