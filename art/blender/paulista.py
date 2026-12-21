"""D-034. Prévia em câmera de perseguição. Executar no Blender com a pasta do jogo como raiz."""
import math
import random
import sys
from pathlib import Path
from collections import defaultdict

import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cena as base

base.limpar()
scene = bpy.context.scene
scene.render.engine = 'BLENDER_EEVEE'
ee = scene.eevee
ee.use_raytracing = ee.use_fast_gi = ee.use_shadows = True
ee.ray_tracing_method = 'SCREEN'
ee.shadow_pool_size = '1024'
ee.volumetric_tile_size = '4'
ee.volumetric_samples = 72
ee.volumetric_end = 155
ee.use_volumetric_shadows = True
ee.taa_render_samples = 12 if base.TESTE else 64
scene.render.resolution_x, scene.render.resolution_y = 1920, 1080
scene.render.resolution_percentage = 50 if base.TESTE else 100
scene.view_settings.view_transform = 'AgX'
scene.view_settings.look = 'AgX - Medium High Contrast'
scene.view_settings.exposure = -.09
base.mundo('noite')
bpy.data.objects['nevoa'].location.x = 105
bpy.data.materials['nevoa'].node_tree.nodes.get('Volume Scatter').inputs['Density'].default_value=.0046
base.carro((.23,.27,.31))
for name in ('brake','lanterna'):
    lights=bpy.data.materials[name].node_tree.nodes.get('Principled BSDF').inputs
    lights['Emission Color'].default_value=(1,.0002,.0001,1)
    lights['Emission Strength'].default_value=1.55
cars = list(bpy.context.scene.objects)
rng = random.Random(34)
mat = base.mat
batches = defaultdict(lambda: ([], []))


# Uma malha por material evita criar milhares de objetos para as esquadrias.
def box(x,y,z,w,d,h,m):
    verts, faces = batches[m]
    n = len(verts)
    for k in (-1,1):
        for i,j in ((-1,-1),(1,-1),(1,1),(-1,1)):
            verts.append((x+i*w/2,y+j*d/2,z+k*h/2))
    for face in ((3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)):
        faces.append(tuple(n+i for i in face))


def light(pos,color,power,size=1,kind='POINT',target=None):
    data = bpy.data.lights.new('luz',kind)
    obj = bpy.data.objects.new('luz',data)
    bpy.context.collection.objects.link(obj)
    obj.location = pos
    data.use_shadow = kind != "POINT" and pos[0] < 60
    data.shadow_filter_radius = 1.5
    data.shadow_maximum_resolution = .012
    data.color, data.energy = color,power
    if kind == 'AREA':
        data.size = size
    else:
        data.shadow_soft_size = size
    if target:
        obj.rotation_euler = (Vector(target)-obj.location).to_track_quat('-Z','Y').to_euler()
    return data


def glow(name,c,p):
    return mat(name,c,.25,0,c,p)


cold, warm = (.68,.81,1),(1,.48,.17)
red, blue = (1,.002,.004),(.008,.085,1)
black = mat('ferro',(.025,.03,.036),.36,.55)
stone = mat('cimento',(.22,.21,.19),.58)
white = mat('tinta',(.52,.52,.48),.38)
glass = mat('vidraça',(.012,.021,.03),.16,.55)
led = glow('LED',cold,40)
gold = glow('balcão',warm,4)
green = glow('aberto',(.002,1,.48),18)
stop = glow('refletor',red,4)
road = base.asfalto(.54)
nodes=road.node_tree.nodes
bump=next(n for n in nodes if n.type=='BUMP')
bump.inputs['Strength'].default_value= .19
bump.inputs['Distance'].default_value=.035
noise=next(n for n in nodes if n.type=='TEX_NOISE' and n.inputs['Scale'].default_value>1)
noise.inputs['Scale'].default_value=32
# Desgaste irregular sob o pneu.
nodes.get('Color Ramp').color_ramp.elements[1].position=.57
box(120,0,-.06,280,14,.12,road)
for y in (-3.5,0,3.5):
    for x in range(-9,230,8):
        if not 17<x<39:
            box(x,y,.001,3.9,.12,.002,white)
for y in range(-6,7):
    box(22,y,.002,3,.52,.002,white)
box(19,0,.002,.38,14,.002,white)
for side in (1,-1):
    for a,b in ((-10,24),(36,235)):
        box((a+b)/2,side*8.8,.075,b-a,3.6,.15,stone)
        for x in range(a,b):
            box(x+.5,side*7.1,.09,.985,.2,.18,white)
    for x in range(5 if side==1 else -3,211,22):
        y = side*7.45
        box(x,y,4,.16,.16,8,stone)
        box(x,y-side*1.45,8,.09,3,.1,black)
        box(x,side*4.55,7.91,.33,.96,.1,led)
        lamp = light((x,side*4.55,7.77),cold,1850,.34,'SPOT')
        lamp.spot_size, lamp.spot_blend = 2.38,.78
    for i in range(7):
        y = side*(7.5+i*.08)
        for j in range(135):
            x = j-7
            phase=(x-(5 if side==1 else -3))*math.pi/11
            z=5.4+i*.17+.47*math.cos(phase)
            line=bpy.data.curves.get('cabos')
            if not line:
                line=bpy.data.curves.new('cabos','CURVE')
                line.dimensions='3D'
                line.bevel_depth=.024
                line.materials.append(black)
                bpy.context.collection.objects.link(bpy.data.objects.new('rede',line))
            if j==0:
                wire=line.splines.new('POLY')
                wire.points.add(134)
            wire.points[j].co=(x,y,z,1)
walls = [mat('reboco', (v,v*.95,v*.92),.72) for v in (.11,.23,.35,.43)]
windows = [glow('janela',c,p) for c,p in ((warm,.45),(cold,.65),((1,.88,.66),1.2),(warm,1.8))]
for s in (-1,1):
    for a,b in ((-6,24),(36,210)):
        for x in range(a,b-10,15):
            floors = rng.randint(4,21)
            box(x+7.5,s*17,1.5*floors,14.95,12,3*floors,rng.choice(walls))
            for floor in range(1,floors):
                z = floor*3+.6
                box(x+7.5,s*10.84,z,15,.45,.16,stone)
                for j in range(6):
                    u = x+1.25+2.5*j
                    box(u,s*10.94,z+1.2,1.65,.13,1.66,rng.choice(windows) if rng.random()<.21 else glass)
                    box(u,s*10.85,z+1.2,.06,.08,1.66,black)
            for j in range(3):
                u=x+2.5+5*j
                box(u,s*10.88,1.62,4.55,.2,2.95,black)
                for k in range(27):
                    box(u,s*10.74,.22+k*.103,4.45,.09,.082,stone)
                box(u,s*10.4,3.1,4.8,1.3,.13,stone)
# Semáforos e viatura transversal.
for s in (-1,1):
    box(24,s*7.25,2.95,.15,.15,5.9,black)
    box(24,s*4.7,5.85,.13,5.1,.14,black)
    y=s*2.3
    box(24,y,5.27,.25,.45,1.12,black)
    for k in range(3):
        bpy.ops.mesh.primitive_cylinder_add(vertices=24,radius=.146,depth=.09,location=(23.84,y,4.94+k*.33),rotation=(0,math.pi/2,0))
        bpy.context.object.data.materials.append(green if not k else glass)
    light((23.6,y,4.8),(.01,1,.54),85,.2)
for x,y,angle in ((30,-5.4,1.37),(17,1.75,0),(49,-1.75,0),(65,5.25,0)):
    pivot = bpy.data.objects.new('trânsito',None)
    bpy.context.collection.objects.link(pivot)
    for obj in cars:
        if obj.type!='MESH' or obj.name=='nevoa':
            continue
        clone=obj.copy()
        bpy.context.collection.objects.link(clone)
        clone.parent=pivot
        clone.matrix_parent_inverse.identity()
        clone.matrix_basis=obj.matrix_world.copy()
        clone.location.y+=1.75
    pivot.location=(x,y,0)
    pivot.rotation_euler.z=angle
for s,c in ((-1,red),(1,blue)):
    x=30+s*.4
    box(x,-5.4,1.55,.65,.26,.15,glow('giroflex',c,95))
    light((x,-5.4,1.77),c,545,.14)
    light((x-1.3,-5.4+s*.8,.78),c,135,.22)
    light((-2.11,-1.75+s*.69,.93),red,7,.13)
light((-4,1,5),cold,235,3,'AREA',(0,-1.75,.8))
light((1,-6,3),cold,145,3,'AREA',(0,-1.75,.8))

# Padaria com balcão, azulejos, toldo e luz quente sobre a calçada.
brick=mat('vinho',(.31,.028,.018))
box(11.5,-10.58,1.6,4.65,.17,2.9,glass)
for i in range(3):
    box(11.5,-10.43,1.12+i*.49,4.45,.12,.035,gold)
    for k in range(21):
        box(9.45+k*.2,-10.37,1.22+i*.49,.14,.1,rng.uniform(.09,.26),rng.choice([gold,brick,white,stone]))
for i in range(6):
    box(9.25+i*.9,-10.27,1.61,.05,.14,2.86,black)
box(11.5,-10.21,.52,4.62,.32,.8,brick)
for k in range(22):
    box(8.88+k*.25,-9.68,3.03,.25,2,.18,brick if k%2 else white)
    box(8.88+k*.25,-8.7,2.89,.25,.08,.28,brick if k%2 else white)
box(11.5,-9.85,2.88,4.5,.14,.05,gold)
light((11.5,-9.84,2.62),warm,310,2.2,'AREA',(11,-7,.4))
box(11.5,-10.22,3.74,5.35,.23,1.02,brick)
bpy.ops.object.text_add(location=(11.5,-10.08,3.75),rotation=(math.pi/2,0,math.pi))
sign=bpy.context.object
sign.data.body='PADARIA'
sign.data.align_x=sign.data.align_y='CENTER'
sign.data.size=.76
sign.data.materials.append(gold)
# Vegetação em silhueta, com copas recortadas por folhas.
leaves=[mat('folha',(v*.48,v,v*.28)) for v in (.016,.045,.076)]
bark=mat('tronco',(.057,.035,.022))
def branch(a,b,r):
    v=Vector(b)-Vector(a)
    bpy.ops.mesh.primitive_cone_add(vertices=9,radius1=r,radius2=r*.55,depth=v.length,location=Vector(a)+v*.5)
    ob=bpy.context.object
    ob.rotation_euler=v.to_track_quat('Z','Y').to_euler()
    ob.data.materials.append(bark)

for x,y in ((6,8),(15,8.5),(21,-8),(39,8),(50,-8),(62,8),(73,-8)):
    branch((x,y,0),(x+.2,y,4),.27)
    for k in range(11):
        a=k*2.4
        tip=Vector((x+2.4*math.cos(a),y+2.3*math.sin(a),rng.uniform(4.7,7.9)))
        branch((x+.14,y,2.6+k*.11),tip,.118)
        for _ in range(1050):
            v=tip+Vector([rng.gauss(0,.81) for _ in range(3)])
            verts,faces=batches[rng.choice(leaves)]
            u=Vector([rng.uniform(-.09,.16) for _ in range(3)])
            w=Vector([rng.uniform(-.105,.105) for _ in range(3)])
            n=len(verts)
            verts.extend([v-u,v+w,v+u,v-w])
            faces.append((n,n+1,n+2,n+3))

for material,(verts,faces) in batches.items():
    mesh=bpy.data.meshes.new(material.name)
    mesh.from_pydata(verts,[],faces)
    mesh.materials.append(material)
    bpy.context.collection.objects.link(bpy.data.objects.new(material.name,mesh))
base.chuva(950,.19)
bpy.ops.object.camera_add(location=(-6.99,-1.75,2.36))
cam=scene.camera=bpy.context.object
cam.rotation_euler=Vector((1,0,-.115)).to_track_quat('-Z','Y').to_euler()
cam.data.lens=27
cam.data.clip_end=350
scene.render.filepath=str(base.SAIDA.parent / ('paulista-teste.png' if base.TESTE else 'paulista.png'))
tree=scene.compositing_node_group=bpy.data.node_groups.new('difusão','CompositorNodeTree')
tree.interface.new_socket(name='Image',in_out='OUTPUT',socket_type='NodeSocketColor')
source=tree.nodes.new('CompositorNodeRLayers')
halo=tree.nodes.new('CompositorNodeGlare')
halo.inputs['Type'].default_value='Fog Glow'
halo.inputs['Quality'].default_value='High'
halo.inputs['Threshold'].default_value=.85
halo.inputs['Strength'].default_value=.68
out=tree.nodes.new('NodeGroupOutput')
tree.links.new(source.outputs[0],halo.inputs[0])
tree.links.new(halo.outputs[0],out.inputs[0])
bpy.ops.render.render(write_still=True)
