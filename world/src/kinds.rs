//! The kinds of things, their stock shapes and materials, and the look the eye gets.

use crate::math::{clamp01, cos, sin, sqrt, PI};
use crate::spec::{KINDS, LOOK};
use rapier3d::prelude::{ColliderBuilder, Pose, Rotation, SharedShape, Vector};

/// The 16 kinds, in the order of the contract.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Kind {
    Food = 0,
    Bowl,
    Bed,
    Ball,
    Block,
    Box,
    Ramp,
    Bell,
    Mouse,
    Lamp,
    Lever,
    Radio,
    Hand,
    Light,
    Treat,
    Other,
}

/// Names of the kinds, in the order of the contract.
pub const KIND_NAMES: [&str; KINDS] = [
    "food", "bowl", "bed", "ball", "block", "box", "ramp", "bell", "mouse", "lamp", "lever",
    "radio", "hand", "light", "treat", "other",
];

const ALL_KINDS: [Kind; KINDS] = [
    Kind::Food,
    Kind::Bowl,
    Kind::Bed,
    Kind::Ball,
    Kind::Block,
    Kind::Box,
    Kind::Ramp,
    Kind::Bell,
    Kind::Mouse,
    Kind::Lamp,
    Kind::Lever,
    Kind::Radio,
    Kind::Hand,
    Kind::Light,
    Kind::Treat,
    Kind::Other,
];

impl Kind {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        KIND_NAMES[self as usize]
    }

    pub fn from_index(i: usize) -> Option<Kind> {
        ALL_KINDS.get(i).copied()
    }

    pub fn from_name(name: &str) -> Option<Kind> {
        KIND_NAMES
            .iter()
            .position(|n| *n == name)
            .and_then(Kind::from_index)
    }
}

/// The geometric family of a thing. `scale` holds the full extents of its bounding box
/// along its own x, y and z, in metres.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Form {
    /// A ball of diameter `scale[0]`.
    Ball = 0,
    /// A box.
    Cuboid,
    /// An upright cylinder of diameter `scale[0]` and height `scale[1]`.
    Cylinder,
    /// A ramp: a wedge that rises along its own +x.
    Wedge,
    /// A hollow box of thin plates, open toward its own +z and toward the floor.
    OpenBox,
    /// A flat dish with a rim, of diameter `scale[0]` and height `scale[1]`.
    Bowl,
    /// A flat round dot on the floor, with no body.
    Disc,
}

pub const FORM_NAMES: [&str; 7] = [
    "ball", "cuboid", "cylinder", "wedge", "open_box", "bowl", "disc",
];

const ALL_FORMS: [Form; 7] = [
    Form::Ball,
    Form::Cuboid,
    Form::Cylinder,
    Form::Wedge,
    Form::OpenBox,
    Form::Bowl,
    Form::Disc,
];

/// Plate thickness of the hollow box.
pub const BOX_WALL: f32 = 0.015;
/// Rim thickness of the bowl.
pub const BOWL_WALL: f32 = 0.01;
/// Base thickness of the bowl.
pub const BOWL_BASE: f32 = 0.008;

impl Form {
    pub fn name(self) -> &'static str {
        FORM_NAMES[self as usize]
    }

    pub fn from_name(name: &str) -> Option<Form> {
        FORM_NAMES
            .iter()
            .position(|n| *n == name)
            .map(|i| ALL_FORMS[i])
    }

    /// The scale a form can hold: balls, cylinders, bowls and discs are round about y.
    pub fn fit(self, s: [f32; 3]) -> [f32; 3] {
        let s = [s[0].max(0.01), s[1].max(0.0), s[2].max(0.01)];
        match self {
            Form::Ball => [s[0], s[0], s[0]],
            Form::Cylinder | Form::Bowl => [s[0], s[1].max(0.01), s[0]],
            Form::Disc => [s[0], 0.0, s[0]],
            _ => [s[0], s[1].max(0.01), s[2]],
        }
    }

    /// Radius of the smallest ball around the form.
    pub fn bounding_radius(self, s: [f32; 3]) -> f32 {
        match self {
            Form::Ball | Form::Disc => 0.5 * s[0],
            Form::Cylinder | Form::Bowl => 0.5 * sqrt(s[0] * s[0] + s[1] * s[1]),
            _ => 0.5 * sqrt(s[0] * s[0] + s[1] * s[1] + s[2] * s[2]),
        }
    }

    /// Radius of the footprint on the floor.
    pub fn floor_radius(self, s: [f32; 3]) -> f32 {
        match self {
            Form::Ball | Form::Disc | Form::Cylinder | Form::Bowl => 0.5 * s[0],
            _ => 0.5 * sqrt(s[0] * s[0] + s[2] * s[2]),
        }
    }

    /// Roundness: 1 for a ball, 0 for a box.
    pub fn roundness(self) -> f32 {
        match self {
            Form::Ball | Form::Disc => 1.0,
            Form::Cylinder | Form::Bowl => 0.5,
            _ => 0.0,
        }
    }

    /// The share of the bounding volume that is empty and open.
    pub fn hollowness(self, s: [f32; 3]) -> f32 {
        match self {
            Form::OpenBox => {
                let inner = (s[0] - 2.0 * BOX_WALL).max(0.0)
                    * (s[1] - BOX_WALL).max(0.0)
                    * (s[2] - BOX_WALL).max(0.0);
                clamp01(inner / (s[0] * s[1] * s[2]))
            }
            Form::Bowl => {
                let r = 0.5 * s[0];
                let ri = (r - BOWL_WALL).max(0.0);
                let h = (s[1] - BOWL_BASE).max(0.0);
                clamp01(PI * ri * ri * h / (s[0] * s[1] * s[2]))
            }
            _ => 0.0,
        }
    }

    /// Number of corners.
    pub fn corners(self) -> f32 {
        match self {
            Form::Cuboid | Form::OpenBox => 8.0,
            Form::Wedge => 6.0,
            _ => 0.0,
        }
    }

    /// The collider of the form, centred on the middle of its bounding box.
    pub fn collider(self, s: [f32; 3]) -> ColliderBuilder {
        let h = [0.5 * s[0], 0.5 * s[1], 0.5 * s[2]];
        match self {
            Form::Ball | Form::Disc => ColliderBuilder::ball(h[0]),
            Form::Cuboid => ColliderBuilder::cuboid(h[0], h[1], h[2]),
            Form::Cylinder => ColliderBuilder::cylinder(h[1], h[0]),
            Form::Wedge => {
                let points = [
                    Vector::new(-h[0], -h[1], -h[2]),
                    Vector::new(-h[0], -h[1], h[2]),
                    Vector::new(h[0], -h[1], -h[2]),
                    Vector::new(h[0], -h[1], h[2]),
                    Vector::new(h[0], h[1], -h[2]),
                    Vector::new(h[0], h[1], h[2]),
                ];
                ColliderBuilder::convex_hull(&points)
                    .unwrap_or_else(|| ColliderBuilder::cuboid(h[0], h[1], h[2]))
            }
            Form::OpenBox => {
                let w = 0.5 * BOX_WALL;
                let plate = |x: f32, y: f32, z: f32, hx: f32, hy: f32, hz: f32| {
                    (
                        Pose::from_translation(Vector::new(x, y, z)),
                        SharedShape::cuboid(hx.max(0.002), hy.max(0.002), hz.max(0.002)),
                    )
                };
                ColliderBuilder::compound(vec![
                    plate(0.0, h[1] - w, 0.0, h[0], w, h[2]),
                    plate(0.0, -w, -h[2] + w, h[0], h[1] - w, w),
                    plate(-h[0] + w, -w, w, w, h[1] - w, h[2] - w),
                    plate(h[0] - w, -w, w, w, h[1] - w, h[2] - w),
                ])
            }
            Form::Bowl => {
                let r = h[0];
                let base = 0.5 * BOWL_BASE.min(s[1]);
                let mut parts = vec![(
                    Pose::from_translation(Vector::new(0.0, -h[1] + base, 0.0)),
                    SharedShape::cuboid(0.7 * r, base, 0.7 * r),
                )];
                let ring = r - 0.5 * BOWL_WALL;
                let half_len = ring * 0.41421357 + 0.5 * BOWL_WALL;
                for k in 0..8 {
                    let a = k as f32 * (PI / 4.0);
                    let (sa, ca) = (sin(a), cos(a));
                    let rot = Rotation::from_xyzw(0.0, sin(0.5 * a), 0.0, cos(0.5 * a));
                    parts.push((
                        Pose::from_parts(Vector::new(ring * sa, 0.0, ring * ca), rot),
                        SharedShape::cuboid(half_len, h[1], 0.5 * BOWL_WALL),
                    ));
                }
                ColliderBuilder::compound(parts)
            }
        }
    }
}

/// The stock shape and material of a kind.
#[derive(Clone, Copy, Debug)]
pub struct Stock {
    pub form: Form,
    /// Full extents in metres.
    pub scale: [f32; 3],
    /// Kilograms.
    pub mass: f32,
    pub friction: f32,
    pub bounce: f32,
    /// Hue in degrees, saturation, lightness.
    pub color: [f32; 3],
    /// Roll and pitch are locked: the thing slides and turns about y only.
    pub upright: bool,
}

/// Lightness of a lamp that is switched on.
pub const LAMP_ON_LIGHT: f32 = 0.95;
/// Density of a thing of kind `other`, in kilograms per cubic metre.
pub const OTHER_DENSITY: f32 = 300.0;

pub fn stock(kind: Kind) -> Stock {
    let s = |form, scale, mass, friction, bounce, color, upright| Stock {
        form,
        scale,
        mass,
        friction,
        bounce,
        color,
        upright,
    };
    match kind {
        Kind::Food => s(Form::Cylinder, [0.04, 0.024, 0.04], 0.02, 0.8, 0.0, [30.0, 0.6, 0.4], true),
        Kind::Bowl => s(Form::Bowl, [0.20, 0.03, 0.20], 0.6, 0.6, 0.0, [210.0, 0.5, 0.55], true),
        Kind::Bed => s(Form::Cuboid, [0.60, 0.03, 0.45], 2.0, 0.9, 0.0, [280.0, 0.35, 0.7], true),
        Kind::Ball => s(Form::Ball, [0.14, 0.14, 0.14], 0.08, 0.6, 0.6, [0.0, 0.85, 0.5], false),
        Kind::Block => s(Form::Cuboid, [0.10, 0.10, 0.10], 0.15, 0.7, 0.1, [55.0, 0.85, 0.55], false),
        Kind::Box => s(Form::OpenBox, [0.44, 0.26, 0.40], 3.0, 0.8, 0.0, [35.0, 0.45, 0.6], true),
        Kind::Ramp => s(Form::Wedge, [0.60, 0.20, 0.40], 4.0, 0.9, 0.0, [160.0, 0.5, 0.5], true),
        Kind::Bell => s(Form::Cylinder, [0.10, 0.08, 0.10], 0.2, 0.6, 0.3, [45.0, 1.0, 0.7], true),
        Kind::Mouse => s(Form::Cuboid, [0.06, 0.05, 0.10], 0.12, 0.4, 0.0, [0.0, 0.05, 0.55], true),
        Kind::Lamp => s(Form::Cylinder, [0.12, 0.30, 0.12], 1.5, 0.8, 0.0, [50.0, 0.5, 0.3], true),
        Kind::Lever => s(Form::Cuboid, [0.16, 0.05, 0.12], 2.0, 0.9, 0.0, [310.0, 0.7, 0.5], true),
        Kind::Radio => s(Form::Cuboid, [0.20, 0.12, 0.08], 0.8, 0.8, 0.0, [185.0, 0.6, 0.4], true),
        Kind::Hand => s(Form::Ball, [0.12, 0.12, 0.12], 0.0, 0.6, 0.0, [25.0, 0.5, 0.7], false),
        Kind::Light => s(Form::Disc, [0.08, 0.0, 0.08], 0.0, 0.0, 0.0, [60.0, 1.0, 0.9], false),
        Kind::Treat => s(Form::Ball, [0.05, 0.05, 0.05], 0.02, 0.8, 0.0, [340.0, 0.9, 0.65], true),
        Kind::Other => s(Form::Cuboid, [0.20, 0.20, 0.20], 2.4, 0.7, 0.1, [0.0, 0.0, 0.5], false),
    }
}

/// One sort of food: its own look and its taste. A bite lowers hunger by one meal times
/// the taste.
#[derive(Clone, Copy, Debug)]
pub struct Food {
    pub name: &'static str,
    pub form: Form,
    pub scale: [f32; 3],
    pub color: [f32; 3],
    pub taste: f32,
}

pub const FOODS: [Food; 3] = [
    Food {
        name: "kibble",
        form: Form::Cylinder,
        scale: [0.04, 0.024, 0.04],
        color: [30.0, 0.6, 0.4],
        taste: 1.0,
    },
    Food {
        name: "berry",
        form: Form::Ball,
        scale: [0.04, 0.04, 0.04],
        color: [320.0, 0.8, 0.45],
        taste: 1.5,
    },
    Food {
        name: "leaf",
        form: Form::Cuboid,
        scale: [0.06, 0.012, 0.04],
        color: [110.0, 0.6, 0.45],
        taste: 0.5,
    },
];

pub fn food_index(name: &str) -> Option<usize> {
    FOODS.iter().position(|f| f.name == name)
}

/// The look of a shape and a colour: hue_a, hue_b, light, size, round, tall, hollow,
/// corners, each from 0 to 1. `color` is hue in degrees, saturation, lightness.
pub fn look(form: Form, scale: [f32; 3], color: [f32; 3]) -> [f32; LOOK] {
    let hue = color[0] * (PI / 180.0);
    let sat = clamp01(color[1]);
    let width = scale[0].max(scale[2]).max(1e-4);
    let tall = (scale[1] / width).min(2.0) * 0.5;
    [
        clamp01(0.5 + 0.5 * sat * sin(hue)),
        clamp01(0.5 + 0.5 * sat * cos(hue)),
        clamp01(color[2]),
        clamp01(form.bounding_radius(scale) / 0.5),
        form.roundness(),
        clamp01(tall),
        form.hollowness(scale),
        clamp01(form.corners() / 8.0),
    ]
}

/// The colour (hue in degrees, saturation, lightness) that a look's first three readings
/// stand for.
pub fn color_of_look(look: &[f32]) -> [f32; 3] {
    let s = 2.0 * (look[0] - 0.5);
    let c = 2.0 * (look[1] - 0.5);
    let sat = clamp01(sqrt(s * s + c * c));
    let hue = if sat > 1e-4 {
        crate::math::atan2(s, c) * (180.0 / PI)
    } else {
        0.0
    };
    [hue, sat, clamp01(look[2])]
}
