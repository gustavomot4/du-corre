"""Run inside Blender 5.3: encodes a frame range as H.264 for the HUD study."""
from pathlib import Path
import sys

import bpy

folder, start, end, target = sys.argv[sys.argv.index("--") + 1:]
frames = [Path(folder) / f"{i:03}.jpg" for i in range(int(start), int(end))]
scene = bpy.context.scene
strip = scene.sequence_editor_create().strips.new_image("study", str(frames[0]), 1, 1)
for frame in frames[1:]:
    strip.elements.append(frame.name)
strip.duration = len(frames)
scene.frame_start = 1
scene.frame_end = len(frames)
scene.view_settings.view_transform = "Standard"
render = scene.render
render.resolution_x, render.resolution_y = 1920, 1080
render.resolution_percentage = 100
render.fps = 30
render.image_settings.media_type = "VIDEO"
render.image_settings.file_format = "FFMPEG"
render.ffmpeg.format = "MPEG4"
render.ffmpeg.codec = "H264"
render.ffmpeg.constant_rate_factor = "MEDIUM"
render.ffmpeg.gopsize = 10
render.ffmpeg.audio_codec = "NONE"
render.filepath = target
bpy.ops.render.render(animation=True)
