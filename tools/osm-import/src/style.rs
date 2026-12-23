//! How a building looks, decided from one byte so that the shader can decide
//! the same. The counterpart is `game/godot/world/building_style.gdshaderinc`:
//! change both together.

use crate::buildings::Kind;

/// Window bays and balconies of one building.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    pub kind: Kind,
    pub seed: u8,
}

/// What closes a balcony.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guard {
    Solid,
    Bars,
    Glass,
}

/// The tube round the opening of a bar, one of six: the draw of `facade.gdshader`.
pub fn neon(shop: u32, seed: u8) -> u8 {
    let q = [shop as f32, f32::from(seed) + 53.0, shop as f32].map(|v| (v * 0.1031).fract());
    let k = q[0] * (q[1] + 33.33) + q[1] * (q[2] + 33.33) + q[2] * (q[0] + 33.33);
    let q = q.map(|v| v + k);
    (((q[0] + q[1]) * q[2]).fract() * 5.99) as u8
}

/// The cell of `shop_signs.gd` with the name of a bar, as in `facade.gdshader`.
pub fn bar_name(shop: u32, seed: u8) -> u8 {
    let drawn = (u32::from(seed) * 7 + shop * 3) % 20;
    (drawn + if drawn < 3 { 33 } else { 67 }) as u8
}

impl Style {
    /// One of five ways to build each kind.
    pub fn family(self) -> u8 {
        self.seed % 5
    }

    /// A few more draws, independent of the family.
    pub fn pick(self, n: u8) -> u8 {
        self.seed / 5 % n
    }

    /// Width aimed at for a bay of windows, metres.
    pub fn bay(self) -> f64 {
        let family = usize::from(self.family());
        let base = match self.kind {
            Kind::Apartments => [2.8, 3.2, 3.3, 3.6, 4.2][family],
            Kind::Office => [1.5, 2.6, 1.2, 2.3, 2.9][family],
            Kind::Shop => [2.6, 3.0, 3.4, 2.8, 3.2][family],
            Kind::House => 3.1,
            Kind::Public => 2.7,
            Kind::Landmark => return 3.0,
            _ => 4.4,
        };
        base + 0.12 * f64::from(self.pick(4))
    }

    /// Whether the bay in column `k` has a balcony, on sides that face a street.
    pub fn balcony(self, k: u32) -> bool {
        self.kind == Kind::Apartments
            && match self.family() {
                0 => self.pick(2) == 0 && k % 3 == 1,
                1 => k.is_multiple_of(2),
                2 => k % 3 != 2,
                3 => k % 3 == 1,
                _ => true,
            }
    }

    pub fn guard(self) -> Guard {
        match self.family() {
            2 => Guard::Bars,
            4 => Guard::Glass,
            _ => Guard::Solid,
        }
    }

    /// From the wall to the edge of a balcony, metres.
    pub fn balcony_depth(self) -> f64 {
        [0.8, 1.1, 1.0, 0.9, 1.5][usize::from(self.family())]
    }

    /// Height of a storey, metres.
    pub fn storey(self) -> f64 {
        if self.kind == Kind::House { 2.9 } else { 3.1 }
    }

    /// Whether air conditioners hang under the windows.
    pub fn conditioned(self) -> bool {
        match self.kind {
            Kind::Apartments => self.family() < 3 && self.pick(3) < 2,
            Kind::Office => self.family() == 4,
            Kind::Shop | Kind::Public => self.pick(3) == 0,
            _ => false,
        }
    }
}
