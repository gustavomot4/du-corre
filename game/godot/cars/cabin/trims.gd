# What the upholstery of the workshop does to the inside: kind and colour of each
# material of the mesh, by part. Whatever is not here stays as it left the factory.
extends RefCounted

const Look := preload("res://cars/cabin/cabin_kind.gd")

const BLACK := Color("17181a")
## Styles of seat that are the factory's shape in another cloth.
const SHAPES := {
	"leather": "",
	"plaid": "",
	"two-tone": "",
	"quilted": "",
	"velvet": "",
	"ribbed": "",
}
const SEATS := {
	"leather":
	{
		"fabric": [Look.Kind.HIDE, Color("9a5a2c")],
		"vinyl": [Look.Kind.HIDE, Color("834821")],
	},
	"plaid": {"fabric": [Look.Kind.PLAID, Color("8d9094")], "vinyl": [Look.Kind.HIDE, BLACK]},
	"two-tone":
	{
		"fabric": [Look.Kind.HIDE, Color("a5161c")],
		"vinyl": [Look.Kind.HIDE, BLACK],
	},
	"bucket":
	{
		"fabric": [Look.Kind.FELT, Color("232427")],
		"vinyl": [Look.Kind.FELT, Color("1b1c1e")],
	},
	"quilted":
	{
		"fabric": [Look.Kind.QUILT, Color("1c1b1b")],
		"vinyl": [Look.Kind.HIDE, Color("1c1b1b")],
		"stitch": [Look.Kind.FELT, Color("c9a15a")],
	},
	"velvet":
	{
		"fabric": [Look.Kind.VELVET, Color("5c0d1c")],
		"vinyl": [Look.Kind.VELVET, Color("4a0a16")],
	},
	"ribbed":
	{
		"fabric": [Look.Kind.RIBBED, Color("d9d4c6")],
		"vinyl": [Look.Kind.HIDE, Color("7b1a1f")],
	},
	"sport":
	{
		"fabric": [Look.Kind.FELT, Color("212226")],
		"vinyl": [Look.Kind.HIDE, Color("1a1b1d")],
		"piping": [Look.Kind.PLASTIC, Color("b3141c")],
	},
	"shell":
	{
		"fabric": [Look.Kind.FELT, Color("1f2023")],
		"vinyl": [Look.Kind.FELT, Color("17181a")],
	},
	"gamer":
	{
		"fabric": [Look.Kind.HIDE, Color("16171a")],
		"vinyl": [Look.Kind.HIDE, Color("25272c")],
		"piping": [Look.Kind.PLASTIC, Color("37b84a")],
	},
	"lounge":
	{
		"fabric": [Look.Kind.HIDE, Color("8c6540")],
		"vinyl": [Look.Kind.HIDE, Color("6c4a2c")],
		"piping": [Look.Kind.PLASTIC, Color("d9cdb0")],
	},
}
const TRIMS := {
	"black":
	{
		"dash": [Look.Kind.PLASTIC, Color("151618")],
		"panel": [Look.Kind.PLASTIC, Color("1b1c1f")],
		"lining": [Look.Kind.FELT, Color("161618")],
		"trim": [Look.Kind.PLASTIC, Color("121315")],
		"insert": [Look.Kind.HIDE, Color("1f2023")],
	},
	"red":
	{
		"dash": [Look.Kind.HIDE, Color("7d1118")],
		"panel": [Look.Kind.PLASTIC, Color("8c161d")],
		"lining": [Look.Kind.FELT, Color("1c1a1b")],
		"trim": [Look.Kind.PLASTIC, Color("18181a")],
		"insert": [Look.Kind.HIDE, Color("5e0c12")],
	},
	"caramel":
	{
		"dash": [Look.Kind.HIDE, Color("7a4e2c")],
		"panel": [Look.Kind.PLASTIC, Color("cbb995")],
		"lining": [Look.Kind.FELT, Color("d8ccb2")],
		"trim": [Look.Kind.PLASTIC, Color("a8926c")],
		"carpet": [Look.Kind.FELT, Color("5a4330")],
		"insert": [Look.Kind.HIDE, Color("b9a47d")],
	},
	"white":
	{
		"dash": [Look.Kind.HIDE, Color("c6c9cc")],
		"panel": [Look.Kind.PLASTIC, Color("dcdedf")],
		"lining": [Look.Kind.FELT, Color("e2e3e1")],
		"trim": [Look.Kind.PLASTIC, Color("c9ccce")],
		"insert": [Look.Kind.HIDE, Color("d6d8d9")],
		"carpet": [Look.Kind.FELT, Color("5f6266")],
	},
	"leopard":
	{
		"lining": [Look.Kind.LEOPARD, Color("c58a45")],
		"insert": [Look.Kind.LEOPARD, Color("c58a45")],
		"trim": [Look.Kind.PLASTIC, Color("15140f")],
		"dash": [Look.Kind.PLASTIC, Color("1b1814")],
	},
	"carbon":
	{
		"dash": [Look.Kind.PLASTIC, Color("141517")],
		"panel": [Look.Kind.CARBON, Color("34373c")],
		"lining": [Look.Kind.FELT, Color("151517")],
		"trim": [Look.Kind.PLASTIC, Color("111214")],
		"insert": [Look.Kind.CARBON, Color("34373c")],
	},
	"wood":
	{
		"dash": [Look.Kind.HIDE, Color("3a2417")],
		"panel": [Look.Kind.WOOD, Color("43210e")],
		"lining": [Look.Kind.FELT, Color("cdbf9f")],
		"trim": [Look.Kind.PLASTIC, Color("3b2a1e")],
		"insert": [Look.Kind.HIDE, Color("6d4527")],
		"carpet": [Look.Kind.FELT, Color("3a2a20")],
	},
	"jeans":
	{
		"dash": [Look.Kind.PLASTIC, Color("1b1d22")],
		"insert": [Look.Kind.JEANS, Color("2c4a7c")],
		"lining": [Look.Kind.JEANS, Color("22385f")],
		"trim": [Look.Kind.PLASTIC, Color("191b20")],
		"stitch": [Look.Kind.FELT, Color("d08a2e")],
	},
	"quilted":
	{
		"dash": [Look.Kind.HIDE, Color("1a1a1c")],
		"panel": [Look.Kind.PLASTIC, Color("1c1d20")],
		"lining": [Look.Kind.QUILT, Color("1b1b1d")],
		"trim": [Look.Kind.PLASTIC, Color("131416")],
		"insert": [Look.Kind.QUILT, Color("1e1d1e")],
	},
}
## What each colour of the workshop reaches, and how much of it: the top of a dashboard
## as bright as a door would shine on the windshield.
const COLOURED := {
	"seats": {"fabric": 1.0},
	"bolsters": {"vinyl": 1.0},
	"trim": {"insert": 1.0, "panel": 0.82, "dash": 0.5},
	"stitch": {"stitch": 1.0, "piping": 1.0, "harness": 1.0, "strap": 0.8},
}


## `{material: [kind, colour]}` for the seats, the trim and the colours on the car.
## `stock` has the same for what left the factory.
static func of(styles: Dictionary, tints := {}, stock := {}) -> Dictionary:
	var found := {}
	found.merge(SEATS.get(styles.get("seats", ""), {}), true)
	found.merge(TRIMS.get(styles.get("trim", ""), {}), true)
	# The bare sheet has the paint of the body.
	if tints.has("body"):
		found["sheet"] = [Look.Kind.SHEET, tints["body"]]
	for tint: String in COLOURED:
		if not tints.has(tint):
			continue
		for key: String in COLOURED[tint]:
			var now: Array = found.get(key, stock.get(key, [Look.Kind.PLASTIC]))
			var share: float = COLOURED[tint][key]
			found[key] = [now[0], (tints[tint] as Color) * Color(share, share, share)]
	return found
