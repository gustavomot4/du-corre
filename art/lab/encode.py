"""Blender 5.3 em segundo plano. Codifica apenas os quadros dos passeios do Godot."""
from pathlib import Path
import sys

import bpy


version = "V03" if "--block" in sys.argv else "V04" if "--bakery" in sys.argv else "V05"
if "--motor" in sys.argv:
    version = "V08"
elif "--night" in sys.argv:
    version = "V07"
elif "--streetscape" in sys.argv:
    version = "V06"
folder = Path(__file__).resolve().parents[2] / "generated/lab/rounds" / version
frames = [folder / "frames" / f"{i:03}.jpg" for i in range(360)]
if not all(frame.is_file() for frame in frames):
    raise FileNotFoundError("Faltam quadros do passeio. Execute run.py --review --frames.")

scene = bpy.context.scene
strip = scene.sequence_editor_create().strips.new_image(version, str(frames[0]), 1, 1)
for frame in frames[1:]:
    strip.elements.append(frame.name)
strip.duration = len(frames)
scene.frame_start = 1
scene.frame_end = len(frames)
scene.view_settings.view_transform = "Standard"
render = scene.render
render.resolution_x = 1920
render.resolution_y = 1080
render.resolution_percentage = 100
render.fps = 30
render.image_settings.media_type = "VIDEO"
render.image_settings.file_format = "FFMPEG"
render.ffmpeg.format = "MPEG4"
render.ffmpeg.codec = "H264"
render.ffmpeg.constant_rate_factor = "HIGH"
render.ffmpeg.audio_codec = "NONE"
render.filepath = str(folder / "passeio.mp4")
bpy.ops.render.render(animation=True)
