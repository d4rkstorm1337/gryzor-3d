"""Utilitaires Blender headless pour générer les modèles 3D (GLB) du jeu."""
import bpy
import math
import os
from mathutils import Vector

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TEX = os.path.join(ROOT, "assets", "textures")
OUT = os.path.join(ROOT, "assets", "models")
os.makedirs(OUT, exist_ok=True)

_MATS = {}


def reset_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    _MATS.clear()


def s2l(c):
    """hex sRGB -> linéaire"""
    if isinstance(c, (tuple, list)):
        return tuple(s2l_single(v) for v in c)
    return s2l_single(c)


def s2l_single(v):
    return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4


def hexrgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i : i + 2], 16) / 255.0 for i in (0, 2, 4))


def mat(name, color="#ffffff", rough=0.6, metal=0.0, tex=None, emis=None, emis_strength=0.0, double=False):
    if name in _MATS:
        return _MATS[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.use_backface_culling = not double
    nt = m.node_tree
    b = nt.nodes.get("Principled BSDF")
    lin = s2l(hexrgb(color))
    b.inputs["Base Color"].default_value = (*lin, 1.0)
    b.inputs["Roughness"].default_value = rough
    b.inputs["Metallic"].default_value = metal
    if tex:
        img = bpy.data.images.load(os.path.join(TEX, tex), check_existing=True)
        tn = nt.nodes.new("ShaderNodeTexImage")
        tn.image = img
        tn.location = (-380, 250)
        nt.links.new(tn.outputs["Color"], b.inputs["Base Color"])
    if emis:
        b.inputs["Emission Color"].default_value = (*s2l(hexrgb(emis)), 1.0)
        b.inputs["Emission Strength"].default_value = emis_strength
    _MATS[name] = m
    return m


def make_palette():
    P = {}
    P["ground"] = mat("M_Ground", "#6b7a4a", 0.95, 0.0, tex="ground.png")
    P["rock"] = mat("M_Rock", "#8a7a6a", 0.92, 0.0, tex="rock.png")
    P["stone"] = mat("M_Stone", "#8a948c", 0.88, 0.0, tex="stone.png")
    P["bark"] = mat("M_Bark", "#7a5a3a", 0.9, 0.0, tex="bark.png")
    P["wood"] = mat("M_Wood", "#9a6a3c", 0.82, 0.0, tex="wood.png")
    P["metal"] = mat("M_Metal", "#5a6672", 0.38, 0.78, tex="metal.png")
    P["metal_dark"] = mat("M_MetalDark", "#1c2128", 0.42, 0.82)
    P["metal_light"] = mat("M_MetalLight", "#8b96a3", 0.3, 0.88)
    P["gunmetal"] = mat("M_Gunmetal", "#2b3038", 0.34, 0.85)
    P["olive"] = mat("M_Olive", "#4a5328", 0.82, 0.0)
    P["olive_dark"] = mat("M_OliveDark", "#2b321a", 0.85, 0.0)
    P["camo_hero"] = mat("M_CamoHero", "#2a4a66", 0.86, 0.0, tex="camo_hero.png")
    P["camo_enemy"] = mat("M_CamoEnemy", "#5a5632", 0.86, 0.0, tex="camo_enemy.png")
    P["skin"] = mat("M_Skin", "#c98d63", 0.55, 0.0)
    P["skin_dark"] = mat("M_SkinShade", "#a06a45", 0.58, 0.0)
    P["red"] = mat("M_Red", "#b3261e", 0.62, 0.0)
    P["red_dark"] = mat("M_RedDark", "#6e1a16", 0.7, 0.0)
    P["belt"] = mat("M_Belt", "#4a3220", 0.62, 0.0)
    P["gold"] = mat("M_Gold", "#d9a441", 0.32, 0.9)
    P["glove"] = mat("M_Glove", "#2a221c", 0.72, 0.0)
    P["boot"] = mat("M_Boot", "#2f241b", 0.66, 0.0)
    P["hair"] = mat("M_Hair", "#2a1a12", 0.7, 0.0)
    P["eye_white"] = mat("M_EyeWhite", "#f2ece0", 0.4, 0.0)
    P["leaf"] = mat("M_Leaf", "#2f7a2a", 0.62, 0.0)
    P["leaf_bright"] = mat("M_LeafBright", "#6faa32", 0.58, 0.0)
    P["leaf_dark"] = mat("M_LeafDark", "#1c4a24", 0.68, 0.0)
    P["leaf_dry"] = mat("M_LeafDry", "#9a8a3a", 0.72, 0.0)
    P["flower"] = mat("M_Flower", "#e0483c", 0.5, 0.0)
    P["flower_y"] = mat("M_FlowerYellow", "#f2c14e", 0.5, 0.0)
    P["coconut"] = mat("M_Coconut", "#5a3a22", 0.7, 0.0)
    P["rope"] = mat("M_Rope", "#8a6a3c", 0.85, 0.0)
    P["em_cyan"] = mat("M_EmCyan", "#0a3038", 0.4, 0.0, emis="#29e6ff", emis_strength=2600.0)
    P["em_orange"] = mat("M_EmOrange", "#3a1a08", 0.4, 0.0, emis="#ff7a1a", emis_strength=3000.0)
    P["em_red"] = mat("M_EmRed", "#3a0806", 0.4, 0.0, emis="#ff2418", emis_strength=3200.0)
    P["em_yellow"] = mat("M_EmYellow", "#3a2f08", 0.4, 0.0, emis="#ffd84a", emis_strength=2400.0)
    P["em_green"] = mat("M_EmGreen", "#0a2a08", 0.4, 0.0, emis="#9dff3c", emis_strength=2200.0)
    P["em_white"] = mat("M_EmWhite", "#202020", 0.4, 0.0, emis="#fff2d0", emis_strength=2000.0)
    P["barrel_red"] = mat("M_BarrelRed", "#b52a1e", 0.45, 0.35)
    P["hazard"] = mat("M_Hazard", "#e8b826", 0.5, 0.1)
    P["teal_cloth"] = mat("M_TealCloth", "#1c6e72", 0.75, 0.0)
    return P


def scale_uv(obj, su=1.0, sv=None):
    sv = su if sv is None else sv
    me = obj.data
    if not me.uv_layers:
        return
    uv = me.uv_layers.active.data
    for l in uv:
        l.uv.x *= su
        l.uv.y *= sv


def _finish(o, m, smooth, angle=None, uv=1.0):
    if uv != 1.0:
        scale_uv(o, uv)
    o.data.materials.append(m)
    if smooth:
        if angle is not None and hasattr(bpy.ops.object, "shade_smooth_by_angle"):
            bpy.ops.object.shade_smooth_by_angle(angle=math.radians(angle))
        else:
            for p in o.data.polygons:
                p.use_smooth = True
    return o


def box(loc, size, m, rot=(0, 0, 0), bevel=0.0, segs=2, smooth=False, uv=1.0):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc, rotation=rot)
    o = bpy.context.object
    o.scale = size
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    if uv != 1.0:
        scale_uv(o, uv)
    if bevel > 0:
        bevel = min(bevel, min(size) * 0.49)
        md = o.modifiers.new("bev", "BEVEL")
        md.width = bevel
        md.segments = segs
        md.limit_method = "ANGLE"
        md.angle_limit = math.radians(40)
        bpy.ops.object.modifier_apply(modifier=md.name)
    o.data.materials.append(m)
    if smooth:
        for p in o.data.polygons:
            p.use_smooth = True
    return o


def sphere(loc, scale, m, segs=18, rings=10, smooth=True, rot=(0, 0, 0), uv=1.0):
    if isinstance(scale, (int, float)):
        scale = (scale, scale, scale)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=segs, ring_count=rings, radius=1.0, location=loc, rotation=rot)
    o = bpy.context.object
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    return _finish(o, m, smooth, None, uv) if smooth else _finish(o, m, False, None, uv)


def cyl(p1, p2, r1, m, r2=None, verts=14, smooth=True):
    p1 = Vector(p1)
    p2 = Vector(p2)
    d = p2 - p1
    L = d.length
    if L < 1e-6:
        return None
    r2 = r1 if r2 is None else r2
    rot = d.to_track_quat("Z", "Y").to_euler()
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=L, location=(p1 + p2) / 2, rotation=rot)
    o = bpy.context.object
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    return _finish(o, m, smooth, 50.0 if smooth else None)


def torus(loc, major, minor, m, rot=(0, 0, 0), scale=(1, 1, 1), mseg=20, nseg=8, smooth=True):
    bpy.ops.mesh.primitive_torus_add(major_radius=major, minor_radius=minor, major_segments=mseg, minor_segments=nseg, location=loc, rotation=rot)
    o = bpy.context.object
    o.scale = scale
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    return _finish(o, m, smooth)


def cone(loc, r1, r2, depth, m, rot=(0, 0, 0), verts=10, smooth=True):
    bpy.ops.mesh.primitive_cone_add(vertices=verts, radius1=r1, radius2=r2, depth=depth, location=loc, rotation=rot)
    o = bpy.context.object
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    return _finish(o, m, smooth, 50.0 if smooth else None)


def ico(loc, scale, m, subdiv=2, smooth=True, noise=0.0, seed=0, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=subdiv, radius=1.0, location=loc, rotation=rot)
    o = bpy.context.object
    if noise > 0:
        import random

        rnd = random.Random(seed)
        for v in o.data.vertices:
            f = 1.0 + rnd.uniform(-noise, noise)
            v.co = Vector((v.co.x * f, v.co.y * f, v.co.z * f))
    o.scale = (scale, scale, scale) if isinstance(scale, (int, float)) else scale
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    return _finish(o, m, smooth)


def glyph_bar(loc, size, m, rot=(0, 0, 0)):
    return box(loc, size, m, rot=rot, bevel=0.015)


def export(name, objs, uv_extra=1.0):
    objs = [o for o in objs if o is not None]
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1:
        bpy.ops.object.join()
    o = bpy.context.object
    o.name = name
    o.data.name = name
    bpy.context.scene.cursor.location = (0, 0, 0)
    bpy.ops.object.origin_set(type="ORIGIN_CURSOR")
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    path = os.path.join(OUT, name + ".glb")
    bpy.ops.export_scene.gltf(
        filepath=path,
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=True,
        export_texcoords=True,
        export_normals=True,
        export_tangents=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
        export_animations=False,
        export_skins=False,
        export_morph=False,
        export_cameras=False,
        export_lights=False,
    )
    tris = sum(len(p.vertices) - 2 for p in o.data.polygons)
    print(f"[ASSET] {name}.glb  tris={tris}  size={os.path.getsize(path)//1024}KB")
    bpy.data.objects.remove(o, do_unlink=True)
