# What the upholstery of the workshop does to the inside: kind and colour of each
# material of the mesh, by part. Whatever is not here stays as it left the factory.
extends RefCounted

const Look := preload("res://cars/cabin/cabin_kind.gd")

const BLACK := Color("17181a")
const SEATS := {
	"leather":
	{
		"fabric": [Look.Kind.HIDE, Color("9a5a2c")],
		"insert": [Look.Kind.HIDE, Color("9a5a2c")],
		"vinyl": [Look.Kind.HIDE, Color("834821")],
	},
	"plaid":
	{
		"fabric": [Look.Kind.PLAID, Color("8d9094")],
		"insert": [Look.Kind.PLAID, Color("8d9094")],
		"vinyl": [Look.Kind.HIDE, BLACK]
	},
	"two-tone":
	{
		"fabric": [Look.Kind.HIDE, Color("a5161c")],
		"insert": [Look.Kind.HIDE, Color("a5161c")],
		"vinyl": [Look.Kind.HIDE, BLACK],
	},
	"bucket":
	{
		"fabric": [Look.Kind.FELT, Color("232427")],
		"insert": [Look.Kind.FELT, Color("232427")],
		"vinyl": [Look.Kind.FELT, Color("1b1c1e")],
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
}


## `{material: [kind, colour]}` for the seats and the trim on the car.
static func of(styles: Dictionary) -> Dictionary:
	var found := {}
	found.merge(SEATS.get(styles.get("seats", ""), {}), true)
	found.merge(TRIMS.get(styles.get("trim", ""), {}), true)
	return found
