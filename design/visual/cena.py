"""Cena de referência visual (D-032): o Hatch 03 numa avenida de São Paulo, em horários e climas diferentes.

Renderiza no EEVEE, o motor em tempo real do Blender, porque ele faz o que o Godot faz (rasterização com
sombras, reflexo em espaço de tela, névoa volumétrica). O Cycles daria uma imagem que o jogo não alcança.
Os prédios, os postes e a chuva são caixas e planos gerados com semente fixa: a cena é um teste de luz,
cor e clima, não de modelagem da cidade.

Uso, na raiz do projeto (Blender 5.3):
  blender -b --factory-startup -P design/visual/cena.py -- noite tarde garoa [teste]
Saída: gerado/visual/bruto/<variante>.png. Depois: python design/visual/tratar.py
"""
import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector

RAIZ = Path(__file__).resolve().parents[2]
GLB = RAIZ / 'design/direcoes/teste-modelo-forte/hatch-v3/hatch.glb'
FONTE = RAIZ / 'gerado/fontes/dc-vao.ttf'
SAIDA = RAIZ / 'gerado/visual/bruto'
args = sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else []
TESTE = 'teste' in args
VARIANTES = [a for a in args if a != 'teste'] or ['noite', 'tarde', 'garoa']

# Unidades em metros. Z para cima no Blender. A avenida corre no eixo X; o carro olha para +X.
LARG_PISTA = 14.0
CALCADA = 4.0


def limpar():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def mat(nome, cor=(.5, .5, .5), rug=.5, metal=0.0, emissao=None, forca=0.0):
    m = bpy.data.materials.new(nome)
    m.use_nodes = True
    p = m.node_tree.nodes['Principled BSDF']
    p.inputs['Base Color'].default_value = (*cor, 1)
    p.inputs['Roughness'].default_value = rug
    p.inputs['Metallic'].default_value = metal
    if emissao:
        p.inputs['Emission Color'].default_value = (*emissao, 1)
        p.inputs['Emission Strength'].default_value = forca
    return m


def caixa(nome, centro, tamanho, material):
    bpy.ops.mesh.primitive_cube_add(location=centro)
    o = bpy.context.object
    o.name = nome
    o.scale = (tamanho[0] / 2, tamanho[1] / 2, tamanho[2] / 2)
    # Aplicar a escala deixa as coordenadas do objeto em metros: a textura fica do mesmo tamanho em qualquer caixa.
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    o.data.materials.append(material)
    return o


def asfalto(umidade):
    """Asfalto com poças: a umidade (0 a 1) liga a máscara de poça e baixa a rugosidade."""
    m = bpy.data.materials.new('asfalto')
    m.use_nodes = True
    nt = m.node_tree
    n, l = nt.nodes, nt.links
    p = n['Principled BSDF']
    coord = n.new('ShaderNodeTexCoord')
    grao = n.new('ShaderNodeTexNoise')
    grao.inputs['Scale'].default_value = 90
    grao.inputs['Detail'].default_value = 8
    poca = n.new('ShaderNodeTexNoise')
    poca.inputs['Scale'].default_value = .18
    poca.inputs['Detail'].default_value = 4
    rampa = n.new('ShaderNodeValToRGB')
    # Mais umidade: o limiar desce e a poça se espalha.
    corte = .62 - .3 * umidade
    rampa.color_ramp.elements[0].position = corte
    rampa.color_ramp.elements[1].position = corte + .06
    l.new(coord.outputs['Object'], grao.inputs['Vector'])
    l.new(coord.outputs['Object'], poca.inputs['Vector'])
    l.new(poca.outputs['Fac'], rampa.inputs['Fac'])
    rug = n.new('ShaderNodeMapRange')
    rug.inputs['To Min'].default_value = .62 - .3 * umidade
    rug.inputs['To Max'].default_value = .1 if umidade > 0 else .55
    l.new(rampa.outputs['Color'], rug.inputs['Value'])
    l.new(rug.outputs['Result'], p.inputs['Roughness'])
    cor = n.new('ShaderNodeMixRGB')
    cor.inputs['Color1'].default_value = (.06, .06, .062, 1)
    cor.inputs['Color2'].default_value = (.028, .028, .03, 1)
    l.new(grao.outputs['Fac'], cor.inputs['Fac'])
    escurece = n.new('ShaderNodeMixRGB')
    escurece.blend_type = 'MULTIPLY'
    escurece.inputs['Color2'].default_value = (.55, .55, .55, 1)
    l.new(cor.outputs['Color'], escurece.inputs['Color1'])
    l.new(rampa.outputs['Color'], escurece.inputs['Fac'])
    l.new(escurece.outputs['Color'], p.inputs['Base Color'])
    relevo = n.new('ShaderNodeBump')
    relevo.inputs['Strength'].default_value = .25 * (1 - .7 * umidade)
    l.new(grao.outputs['Fac'], relevo.inputs['Height'])
    l.new(relevo.outputs['Normal'], p.inputs['Normal'])
    return m


def fachada(nome, parede, janela, acesas, seed):
    """Parede com grade de janelas. A textura de tijolo dá a grade; cada 'tijolo' é uma janela, acesa ou não."""
    m = bpy.data.materials.new(nome)
    m.use_nodes = True
    nt = m.node_tree
    n, l = nt.nodes, nt.links
    p = n['Principled BSDF']
    coord = n.new('ShaderNodeTexCoord')
    sep = n.new('ShaderNodeSeparateXYZ')
    soma = n.new('ShaderNodeMath')
    soma.operation = 'ADD'
    junta = n.new('ShaderNodeCombineXYZ')
    l.new(coord.outputs['Object'], sep.inputs['Vector'])
    l.new(sep.outputs['X'], soma.inputs[0])
    l.new(sep.outputs['Y'], soma.inputs[1])
    l.new(soma.outputs['Value'], junta.inputs['X'])
    l.new(sep.outputs['Z'], junta.inputs['Y'])
    tij = n.new('ShaderNodeTexBrick')
    tij.offset = 0
    tij.inputs['Scale'].default_value = 1
    tij.inputs['Brick Width'].default_value = 2.2
    tij.inputs['Row Height'].default_value = 3.1
    tij.inputs['Mortar Size'].default_value = .55
    tij.inputs['Color1'].default_value = (1, 1, 1, 1)
    tij.inputs['Color2'].default_value = (0, 0, 0, 1)
    tij.inputs['Mortar'].default_value = (0, 0, 0, 1)
    l.new(junta.outputs['Vector'], tij.inputs['Vector'])
    # A textura dá um tom sorteado por janela; o corte transforma o tom em acesa ou apagada.
    acesa = n.new('ShaderNodeMath')
    acesa.operation = 'GREATER_THAN'
    acesa.inputs[1].default_value = 1 - acesas
    l.new(tij.outputs['Color'], acesa.inputs[0])
    luz = n.new('ShaderNodeMixRGB')
    luz.inputs['Color1'].default_value = (0, 0, 0, 1)
    luz.inputs['Color2'].default_value = (*janela, 1)
    l.new(acesa.outputs['Value'], luz.inputs['Fac'])
    l.new(luz.outputs['Color'], p.inputs['Emission Color'])
    p.inputs['Emission Strength'].default_value = .9
    vidro = n.new('ShaderNodeMixRGB')
    vidro.inputs['Color1'].default_value = (.02, .025, .03, 1)
    vidro.inputs['Color2'].default_value = (*parede, 1)
    l.new(tij.outputs['Fac'], vidro.inputs['Fac'])
    l.new(vidro.outputs['Color'], p.inputs['Base Color'])
    rug = n.new('ShaderNodeMapRange')
    rug.inputs['To Min'].default_value = .12
    rug.inputs['To Max'].default_value = .85
    l.new(tij.outputs['Fac'], rug.inputs['Value'])
    l.new(rug.outputs['Result'], p.inputs['Roughness'])
    return m


def cidade(clima):
    rnd = random.Random(7)
    noite = clima == 'noite'
    umidade = {'noite': .85, 'tarde': .0, 'garoa': .7}[clima]
    pista = caixa('pista', (-110, 0, -.05), (300, LARG_PISTA, .1), asfalto(umidade))
    concreto = mat('calcada', (.24, .235, .23), .7 if umidade == 0 else .35)
    for lado in (1, -1):
        caixa('calcada', (-110, lado * (LARG_PISTA / 2 + CALCADA / 2), .075), (300, CALCADA, .15), concreto)
    tinta = mat('faixa', (.75, .75, .72), .4)
    for y in (-3.5, 0, 3.5):
        for x in range(-240, 40, 9):
            caixa('faixa', (x, y, .002), (4, .14, .01), tinta)
    # Prédios: alturas e larguras sorteadas, fachadas de concreto, vidro e pastilha.
    paredes = [(.32, .31, .3), (.18, .19, .21), (.42, .4, .37), (.26, .22, .2)]
    janela_noite = [(1, .78, .5), (.75, .85, 1), (1, .9, .7)]
    letreiros = [(1, .15, .1), (.1, .8, 1), (1, .55, .1), (.95, .95, 1), (.2, 1, .45)]
    fachadas = []
    for i, cor in enumerate(paredes):
        jan = janela_noite[i % 3] if noite else (.0, .0, .0)
        fachadas.append(fachada(f'fachada{i}', cor, jan, .22 if noite else 0, i))
    for lado in (1, -1):
        x = 38.0
        while x > -250:
            larg = rnd.uniform(9, 22)
            alt = rnd.choice([12, 18, 24, 35, 48, 62, 80])
            prof = rnd.uniform(12, 25)
            y0 = lado * (LARG_PISTA / 2 + CALCADA + .5 + prof / 2)
            caixa('predio', (x - larg / 2, y0, alt / 2), (larg - .6, prof, alt), rnd.choice(fachadas))
            if rnd.random() < .7:
                cor = rnd.choice(letreiros)
                brilho = 6 if noite else .12
                caixa('letreiro', (x - larg / 2, lado * (LARG_PISTA / 2 + CALCADA + .45), rnd.uniform(3.2, 4.2)),
                      (larg * rnd.uniform(.4, .7), .12, rnd.uniform(.5, 1.0)), mat('letreiro', (.05, .05, .05), .3, 0, cor, brilho))
            x -= larg
    # Postes a cada 22 m, nos dois lados. À noite, LED frio com alguns de sódio, como em SP hoje.
    metal = mat('poste', (.2, .21, .22), .45, .8)
    for lado in (1, -1):
        for k, x in enumerate(range(30, -240, -22)):
            xp = x + (11 if lado < 0 else 0)
            y = lado * (LARG_PISTA / 2 + .6)
            caixa('poste', (xp, y, 4.5), (.18, .18, 9), metal)
            caixa('braco', (xp, y - lado * .9, 8.9), (.5, 1.9, .14), metal)
            if noite or clima == 'garoa':
                sodio = (k + (lado > 0)) % 4 == 0
                cor = (1, .55, .22) if sodio else (.82, .89, 1)
                caixa('luminaria', (xp, y - lado * 1.7, 8.8), (.5, .7, .08), mat('lum', (.1, .1, .1), .3, 0, cor, 40 if noite else 8))
                bpy.ops.object.light_add(type='SPOT', location=(xp, y - lado * 1.7, 8.7))
                luz = bpy.context.object.data
                luz.energy = 2600 if noite else 600
                luz.color = cor
                luz.spot_size = math.radians(115)
                luz.spot_blend = .6
                luz.shadow_soft_size = .4
    return pista


def carro(cor):
    bpy.ops.import_scene.gltf(filepath=str(GLB))
    objs = [o for o in bpy.context.selected_objects]
    raiz = [o for o in objs if o.parent is None]
    pontos = [o.matrix_world @ Vector(c) for o in objs if o.type == 'MESH' for c in o.bound_box]
    zmin = min(p.z for p in pontos)
    for o in raiz:
        o.location.z -= zmin
        o.location.y -= 1.75  # faixa da direita de quem vai para +X

    def ins(nome):
        return next(x for x in bpy.data.materials[nome].node_tree.nodes if x.type == 'BSDF_PRINCIPLED').inputs
    for m in ['pintura', 'pinturaDet']:
        p = ins(m)
        p['Base Color'].default_value = (*cor, 1)
        p['Coat Weight'].default_value = .5
        p['Coat Roughness'].default_value = .05
        p['Roughness'].default_value = .28
        p['Metallic'].default_value = .6
    ins('vidroEscuro')['Base Color'].default_value = (.01, .015, .02, 1)
    ins('vidroEscuro')['Roughness'].default_value = .05
    for m, c, v in [('lampada', (.9, .95, 1), 14), ('brake', (1, .01, .005), 6), ('lanterna', (.8, .01, .01), 3), ('pisca', (1, .3, .02), .5)]:
        p = ins(m)
        p['Emission Color'].default_value = (*c, 1)
        p['Emission Strength'].default_value = v
    if FONTE.exists():
        for sinal in (1, -1):
            bpy.ops.object.text_add(location=(1.972 * sinal, -1.75, .36), rotation=(math.pi / 2, 0, math.pi / 2 * sinal))
            t = bpy.context.object
            t.data.font = bpy.data.fonts.load(str(FONTE))
            t.data.body = 'DU CORRE'
            t.data.size = .076
            t.data.align_x = t.data.align_y = 'CENTER'
            t.data.materials.append(bpy.data.materials['lanternaBranca'])
    # Faróis: dois focos para a frente, que molham o asfalto de luz.
    for y in (-.6, .6):
        bpy.ops.object.light_add(type='SPOT', location=(2.05, -1.75 + y, .66), rotation=(0, math.radians(95), 0))
        f = bpy.context.object.data
        f.energy = 350
        f.color = (.92, .95, 1)
        f.spot_size = math.radians(45)
        f.spot_blend = .5


def chuva(qtd, forca):
    """Riscos de chuva diante da câmera: planos finos e translúcidos, como partículas de um jogo."""
    rnd = random.Random(11)
    me = bpy.data.meshes.new('chuva')
    bm = bmesh.new()
    for _ in range(qtd):
        x, y, z = rnd.uniform(1, 18), rnd.uniform(-8, 6), rnd.uniform(0, 7)
        c = rnd.uniform(.18, .4)
        w = .006
        vs = [bm.verts.new(v) for v in [(x - w, y, z), (x + w, y, z), (x + w + .06, y + .03, z + c), (x - w + .06, y + .03, z + c)]]
        bm.faces.new(vs)
    bm.to_mesh(me)
    o = bpy.data.objects.new('chuva', me)
    bpy.context.collection.objects.link(o)
    m = mat('gota', (.8, .85, .9), .05, 0, (.7, .8, .9), forca)
    m.surface_render_method = 'BLENDED'
    m.node_tree.nodes['Principled BSDF'].inputs['Alpha'].default_value = .14
    o.data.materials.append(m)


def mundo(clima):
    w = bpy.data.worlds.new('ceu')
    bpy.context.scene.world = w
    w.use_nodes = True
    n, l = w.node_tree.nodes, w.node_tree.links
    fundo = n['Background']
    coord = n.new('ShaderNodeTexCoord')
    sep = n.new('ShaderNodeSeparateXYZ')
    rampa = n.new('ShaderNodeValToRGB')
    l.new(coord.outputs['Generated'], sep.inputs['Vector'])
    l.new(sep.outputs['Z'], rampa.inputs['Fac'])
    l.new(rampa.outputs['Color'], fundo.inputs['Color'])
    cores = {
        'noite': [(.5, (.012, .011, .014)), (.56, (.006, .008, .014)), (1, (.002, .003, .006))],
        'tarde': [(.5, (.9, .45, .2)), (.6, (.55, .45, .5)), (1, (.12, .22, .45))],
        'garoa': [(.5, (.55, .57, .6)), (1, (.38, .41, .45))],
    }[clima]
    el = rampa.color_ramp.elements
    el[0].position, el[0].color = cores[0][0], (*cores[0][1], 1)
    el[1].position, el[1].color = cores[1][0], (*cores[1][1], 1)
    for pos, c in cores[2:]:
        e = el.new(pos)
        e.color = (*c, 1)
    fundo.inputs['Strength'].default_value = {'noite': 1, 'tarde': 2.2, 'garoa': 1.2}[clima]
    # Névoa: a umidade do ar de SP que deixa halo em volta das luzes. Fica numa caixa sobre a avenida:
    # como volume do céu inteiro, ela apagava o sol no EEVEE.
    nevoa = bpy.data.materials.new('nevoa')
    nevoa.use_nodes = True
    nn = nevoa.node_tree.nodes
    nn.remove(nn['Principled BSDF'])
    esp = nn.new('ShaderNodeVolumeScatter')
    esp.inputs['Density'].default_value = {'noite': .007, 'tarde': .004, 'garoa': .0065}[clima]
    esp.inputs['Anisotropy'].default_value = .45
    esp.inputs['Color'].default_value = {'noite': (.8, .85, .95, 1), 'tarde': (1, .86, .72, 1), 'garoa': (.88, .9, .93, 1)}[clima]
    nevoa.node_tree.links.new(esp.outputs['Volume'], nn['Material Output'].inputs['Volume'])
    caixa('nevoa', (-100, 0, 20), (300, 70, 40), nevoa)
    if clima == 'tarde':
        # Céu físico com o sol baixo: a cor do fim de tarde sai da atmosfera, não de um degradê escolhido.
        ceu = n.new('ShaderNodeTexSky')
        ceu.sky_type = 'MULTIPLE_SCATTERING'
        ceu.sun_elevation = math.radians(7)
        ceu.sun_rotation = math.radians(155)
        l.new(ceu.outputs['Color'], fundo.inputs['Color'])
        fundo.inputs['Strength'].default_value = .35
    if clima != 'noite':
        bpy.ops.object.light_add(type='SUN')
        sol = bpy.context.object
        if clima == 'tarde':
            # Sol baixo atrás da câmera, quase no eixo da avenida: entra pela rua e doura o carro e as fachadas.
            sol.rotation_euler = (math.radians(72), 0, math.radians(75))
            sol.data.energy, sol.data.color, sol.data.angle = 6, (1, .55, .28), math.radians(1)
        else:
            sol.rotation_euler = (math.radians(35), 0, math.radians(-60))
            sol.data.energy, sol.data.color, sol.data.angle = .8, (.9, .93, 1), math.radians(40)


def render(clima):
    limpar()
    sc = bpy.context.scene
    sc.render.engine = 'BLENDER_EEVEE'
    e = sc.eevee
    e.use_raytracing = True
    e.ray_tracing_method = 'SCREEN'
    e.use_fast_gi = True
    e.use_shadows = True
    e.shadow_pool_size = '1024'  # muitos postes: o padrão de 512 MB não cabia
    e.taa_render_samples = 16 if TESTE else 96
    e.volumetric_tile_size = '4'
    e.volumetric_samples = 64
    e.volumetric_end = 140
    e.use_volumetric_shadows = True
    sc.render.resolution_x, sc.render.resolution_y = 1920, 1080
    sc.render.resolution_percentage = 40 if TESTE else 100
    sc.view_settings.view_transform = 'AgX'
    sc.view_settings.look = 'AgX - Base Contrast'
    sc.view_settings.exposure = {'noite': .4, 'tarde': -.3, 'garoa': .1}[clima]
    mundo(clima)
    cidade(clima)
    carro((.075, .09, .13))
    if clima == 'garoa':
        chuva(2600, .3)
    elif clima == 'noite':
        chuva(1400, .35)
    bpy.ops.object.camera_add(location=(7.6, -4.6, 1.05))
    cam = bpy.context.object
    alvo = Vector((-6, .6, 1.9))
    cam.rotation_euler = (alvo - cam.location).to_track_quat('-Z', 'Y').to_euler()
    cam.data.lens = 30
    sc.camera = cam
    SAIDA.mkdir(parents=True, exist_ok=True)
    sc.render.filepath = str(SAIDA / f'{clima}.png')
    bpy.ops.render.render(write_still=True)


if __name__ == '__main__':
    for v in VARIANTES:
        render(v)
