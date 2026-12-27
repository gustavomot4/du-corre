# The light of the city at any hour: where the sun is and what it does to the
# sky, the air and the shadows. Night keeps the air of art/lab/night.gd, thinned
# out because here one sees much further.
extends RefCounted

const Film := preload("res://shared/graphics/film.gd")

## The light changes sides at these hours, the same as in dc-career.
const DAWN_H := 6.0
const DUSK_H := 18.5
## Sun of early October over the Paulista, which rises and sets at those hours.
const LATITUDE := deg_to_rad(-23.56)
const DECLINATION := deg_to_rad(-8.5)
const NOON_H := 12.25
## Way of the moonlight, seen from the ground.
const MOON := Vector3(0.40558, 0.707107, 0.579228)
const MOON_ENERGY := 0.07
const MOON_COLOR := Color("a2bcf0")
## What a closed sky leaves of a high sun and of one near the horizon. A clear
## one lets a little more through than the values below.
const THROUGH_CLOUDS := Vector2(0.36, 0.03)
const THROUGH_CLEAR := 1.12

## Looks by height of the sun, in degrees.
const HEIGHTS := [-13.0, -6.0, -0.8, 5.0, 16.0, 38.0]
const SUN_ENERGY := [0.0, 0.0, 0.0, 3.1, 3.3, 3.0]
const SUN_COLOR := [
	Color("ff6a30"),
	Color("ff6a30"),
	Color("ff7434"),
	Color("ffa55c"),
	Color("ffdcae"),
	Color("fff1de")
]
const AMBIENT := [
	Color("8c9bbd"),
	Color("7d8fc4"),
	Color("9893c0"),
	Color("b7b8cf"),
	Color("ced6e2"),
	Color("dce7f2")
]
const AMBIENT_ENERGY := [0.58, 0.62, 0.62, 0.52, 0.5, 0.46]
const EXPOSURE := [1.08, 1.1, 1.08, 1.02, 0.95, 0.79]
const GLOW := [0.51, 0.51, 0.52, 0.5, 0.46, 0.44]
const CONTRAST := [1.045, 1.045, 1.04, 1.05, 1.04, 1.03]
const SATURATION := [1.09, 1.09, 1.1, 1.1, 1.07, 1.05]
const FOG := [
	Color("2b3850"),
	Color("404d74"),
	Color("8a7690"),
	Color("c4a594"),
	Color("b8bfc4"),
	Color("aabccc")
]
## Air that shows the beams, dry and in the rain. A low sun draws them between the
## buildings.
const BEAMS_DRY := [0.002, 0.002, 0.003, 0.0065, 0.007, 0.0035]
const BEAMS_WET := [0.0105, 0.0095, 0.006, 0.0035, 0.002, 0.0014]
const BEAMS_COLOR := [
	Color("91a7c4"),
	Color("8f9fc0"),
	Color("a79aae"),
	Color("c2ab9a"),
	Color("9da2ae"),
	Color("8595ac")
]
## How much of the light goes on in the way it came, and how far the beams are drawn, m:
## the lamps of the night shine from close by, and the sun down the whole avenue.
const BEAMS_LEAN := [0.2, 0.2, 0.5, 0.75, 0.75, 0.7]
const BEAMS_FAR_M := [90.0, 90.0, 120.0, 160.0, 160.0, 160.0]
## What the sun adds to them, for a clear sky.
const SUN_BEAMS := [1.0, 1.0, 1.2, 1.9, 1.9, 1.5]
## How much of its glint gets through a closed sky. The moon of a rainy night keeps it.
const GLINT := [1.0, 1.0, 0.3, 0.0, 0.0, 0.0]
## Air far away takes the colour of the sky behind it, and glows towards the sun.
const AIR_SKY := [0.0, 0.0, 0.25, 0.45, 0.45, 0.45]
const AIR_SUN := [0.0, 0.0, 0.1, 0.2, 0.2, 0.2]
const AIR_DRY := [0.0008, 0.0008, 0.0009, 0.0011, 0.0011, 0.0011]
## Linear colours of the sky shader.
const ZENITH := [
	Vector3(0.0035, 0.0065, 0.016),
	Vector3(0.022, 0.042, 0.12),
	Vector3(0.07, 0.13, 0.30),
	Vector3(0.12, 0.23, 0.46),
	Vector3(0.15, 0.30, 0.58),
	Vector3(0.16, 0.32, 0.62),
]
const HORIZON := [
	Vector3(0.052, 0.05, 0.062),
	Vector3(0.12, 0.12, 0.2),
	Vector3(0.34, 0.22, 0.23),
	Vector3(0.56, 0.47, 0.41),
	Vector3(0.66, 0.70, 0.73),
	Vector3(0.62, 0.70, 0.78),
]
## Light that gathers around the sun.
const SUNWARD := [
	Vector3.ZERO,
	Vector3(0.22, 0.08, 0.07),
	Vector3(1.15, 0.36, 0.08),
	Vector3(1.15, 0.56, 0.18),
	Vector3(0.5, 0.40, 0.27),
	Vector3(0.22, 0.21, 0.18),
]
const CLOUD_HIGH := [
	Vector3(0.016, 0.018, 0.027),
	Vector3(0.05, 0.055, 0.10),
	Vector3(0.30, 0.24, 0.30),
	Vector3(0.62, 0.55, 0.53),
	Vector3(0.76, 0.76, 0.77),
	Vector3(0.78, 0.80, 0.83),
]
const CLOUD_LOW := [
	Vector3(0.085, 0.066, 0.058),
	Vector3(0.12, 0.09, 0.11),
	Vector3(0.52, 0.32, 0.30),
	Vector3(0.78, 0.62, 0.50),
	Vector3(0.78, 0.77, 0.75),
	Vector3(0.78, 0.80, 0.83),
]


static func is_night(hour: float) -> bool:
	var at := fposmod(hour, 24.0)
	return at < DAWN_H or at >= DUSK_H


## From the ground to the sun: X is east and Z is south.
static func sun_way(hour: float) -> Vector3:
	var turn := (hour - NOON_H) / 24.0 * TAU
	var up := sin(LATITUDE) * sin(DECLINATION) + cos(LATITUDE) * cos(DECLINATION) * cos(turn)
	var north := cos(LATITUDE) * sin(DECLINATION) - sin(LATITUDE) * cos(DECLINATION) * cos(turn)
	return Vector3(-cos(DECLINATION) * sin(turn), up, -north).normalized()


static func sun_height_deg(hour: float) -> float:
	return rad_to_deg(asin(clampf(sun_way(hour).y, -1.0, 1.0)))


## How dark the streets are, 0..1. Clouds bring the evening forward.
static func darkness(hour: float, clouds := 0.0) -> float:
	return 1.0 - smoothstep(-6.5, 2.5, sun_height_deg(hour) - clouds * 1.5)


## `clouds` covers the sky and `wet` thickens the air, both 0..1.
static func paint(
	air: Environment, sun: DirectionalLight3D, hour: float, clouds: float, wet: float
) -> void:
	var height := sun_height_deg(hour)
	_shine(sun, hour, height, clouds)
	# Under a closed sky the light has no colour of its own.
	var grey := smoothstep(0.45, 1.0, clouds) * 0.8 * smoothstep(-9.0, -1.0, height)
	air.ambient_light_color = _dull(_look(AMBIENT, height), grey)
	air.ambient_light_energy = _look(AMBIENT_ENERGY, height)
	air.tonemap_exposure = _look(EXPOSURE, height)
	air.glow_intensity = _look(GLOW, height)
	air.adjustment_contrast = _look(CONTRAST, height)
	air.adjustment_saturation = _look(SATURATION, height)
	air.adjustment_color_correction = Film.table(darkness(hour, clouds))
	air.fog_light_color = _dull(_look(FOG, height), grey)
	air.fog_density = lerpf(_look(AIR_DRY, height), 0.0024, wet)
	# A closed sky has no side for the light to come from.
	var clear := 1.0 - smoothstep(0.5, 1.0, clouds)
	air.fog_aerial_perspective = _look(AIR_SKY, height) * clear
	air.fog_sun_scatter = _look(AIR_SUN, height) * clear
	air.volumetric_fog_density = lerpf(_look(BEAMS_DRY, height), _look(BEAMS_WET, height), wet)
	air.volumetric_fog_albedo = _dull(_look(BEAMS_COLOR, height), grey)
	air.volumetric_fog_anisotropy = _look(BEAMS_LEAN, height)
	air.volumetric_fog_length = _look(BEAMS_FAR_M, height)
	air.volumetric_fog_ambient_inject = 0.095
	sun.light_volumetric_fog_energy = lerpf(1.0, _look(SUN_BEAMS, height), clear)
	sun.light_specular = lerpf(_look(GLINT, height), 1.0, clear)
	var sky := air.sky.sky_material as ShaderMaterial
	sky.set_shader_parameter("sun_way", sun_way(hour))
	sky.set_shader_parameter("overcast", clouds)
	# The clouds go by when the hours do.
	sky.set_shader_parameter("drift", hour * 0.9)
	sky.set_shader_parameter("zenith", _faint(_look(ZENITH, height), grey))
	sky.set_shader_parameter("horizon", _faint(_look(HORIZON, height), grey))
	sky.set_shader_parameter("sunward", _look(SUNWARD, height) * (1.0 - grey))
	sky.set_shader_parameter("cloud_high", _faint(_look(CLOUD_HIGH, height), grey))
	sky.set_shader_parameter("cloud_low", _faint(_look(CLOUD_LOW, height), grey))


# One light for both: the sun is out before the moon takes its place.
static func _shine(sun: DirectionalLight3D, hour: float, height: float, clouds: float) -> void:
	var way := MOON
	if height > -0.8:
		way = sun_way(hour)
		# Flatter than this, the shadows run over the whole city.
		way.y = maxf(way.y, 0.045)
		var closed := lerpf(THROUGH_CLOUDS.y, THROUGH_CLOUDS.x, smoothstep(4.0, 35.0, height))
		var through := lerpf(THROUGH_CLEAR, closed, pow(clouds, 1.6))
		sun.light_color = _dull(_look(SUN_COLOR, height), smoothstep(0.6, 1.0, clouds) * 0.7)
		sun.light_energy = _look(SUN_ENERGY, height) * through
	else:
		sun.light_color = MOON_COLOR
		sun.light_energy = MOON_ENERGY * smoothstep(-2.0, -9.0, height)
	sun.basis = Basis.looking_at(-way.normalized())


static func _look(steps: Array, height: float) -> Variant:
	for i in range(1, HEIGHTS.size()):
		if height < HEIGHTS[i]:
			var share := clampf(inverse_lerp(HEIGHTS[i - 1], HEIGHTS[i], height), 0.0, 1.0)
			return lerp(steps[i - 1], steps[i], share)
	return steps[-1]


static func _dull(color: Color, grey: float) -> Color:
	var light := color.get_luminance()
	return color.lerp(Color(light * 0.97, light, light * 1.05), grey)


static func _faint(color: Vector3, grey: float) -> Vector3:
	var light := color.dot(Vector3(0.2126, 0.7152, 0.0722))
	return color.lerp(Vector3(0.96, 1.0, 1.06) * light, grey)
