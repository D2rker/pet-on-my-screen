use image::{
    GenericImageView, ImageFormat, RgbaImage,
    imageops::{FilterType, resize},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const MANIFEST: &str = include_str!("../recovered/pets/cat-demo/runtime/pet.json");
const INDEX: &str = include_str!("../recovered/pets/cat-demo/runtime/atlas.json");
const PNG: &[u8] = include_bytes!("../recovered/pets/cat-demo/runtime/atlas.png");

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Companion {
    #[default]
    Mochi,
    Ginger,
    Luna,
    Pip,
    Peaches,
    Tom,
    Biscuit,
    Maple,
    Koda,
    Dot,
    Toffee,
}
impl Companion {
    pub const ALL: [Self; 11] = [
        Self::Mochi,
        Self::Ginger,
        Self::Luna,
        Self::Pip,
        Self::Peaches,
        Self::Tom,
        Self::Biscuit,
        Self::Maple,
        Self::Koda,
        Self::Dot,
        Self::Toffee,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Mochi => "Mochi · Ragdoll",
            Self::Ginger => "Ginger · Orange tabby",
            Self::Luna => "Luna · British Shorthair",
            Self::Pip => "Pip · Tuxedo",
            Self::Peaches => "Peaches · Calico",
            Self::Tom => "Tom · Cartoon cat",
            Self::Biscuit => "Biscuit · Welsh corgi",
            Self::Maple => "Maple · Golden retriever",
            Self::Koda => "Koda · Siberian husky",
            Self::Dot => "Dot · Dalmatian",
            Self::Toffee => "Toffee · Dachshund",
        }
    }
    pub fn portrait(self, size: u32) -> RgbaImage {
        // Embed the small gallery portraits so opening the picker never decodes ten full atlases.
        let bytes: &[u8] = match self {
            Self::Mochi => include_bytes!("../docs/pets/mochi.png"),
            Self::Ginger => include_bytes!("../docs/pets/ginger.png"),
            Self::Luna => include_bytes!("../docs/pets/luna.png"),
            Self::Pip => include_bytes!("../docs/pets/pip.png"),
            Self::Peaches => include_bytes!("../docs/pets/peaches.png"),
            Self::Tom => include_bytes!("../docs/pets/tom.png"),
            Self::Biscuit => include_bytes!("../docs/pets/biscuit.png"),
            Self::Maple => include_bytes!("../docs/pets/maple.png"),
            Self::Koda => include_bytes!("../docs/pets/koda.png"),
            Self::Dot => include_bytes!("../docs/pets/dot.png"),
            Self::Toffee => include_bytes!("../docs/pets/toffee.png"),
        };
        let mut image = image::load_from_memory(bytes).unwrap().into_rgba8();
        premultiply(&mut image);
        resize(&image, size, size, FilterType::Lanczos3)
    }

    pub fn dog(self) -> bool {
        matches!(
            self,
            Self::Biscuit | Self::Maple | Self::Koda | Self::Dot | Self::Toffee
        )
    }
    pub fn actions(self) -> &'static [(&'static str, &'static str); 8] {
        if self.dog() {
            &[
                ("Play bow", "bow"),
                ("Zoomies", "run"),
                ("Roll over", "roll"),
                ("Sniff around", "sniff"),
                ("Wag tail", "wag"),
                ("Sit", "sit"),
                ("Lie down", "down"),
                ("Belly rub", "belly"),
            ]
        } else {
            &[
                ("Laser chase", "laser"),
                ("Zoomies", "run"),
                ("Roll over", "roll"),
                ("Sit", "sit"),
                ("Swat", "swat"),
                ("Knead", "knead"),
                ("Stalk", "crawl"),
                ("Stretch", "stretch"),
            ]
        }
    }
}

#[derive(Deserialize)]
pub struct Pet {
    states: HashMap<String, Animation>,
    display: Display,
}
#[derive(Deserialize)]
struct Display {
    #[serde(rename = "interactionZones")]
    zones: Vec<Zone>,
}
#[derive(Deserialize)]
struct Zone {
    id: String,
    shape: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}
#[derive(Deserialize)]
struct Animation {
    frames: Vec<String>,
    fps: u64,
    #[serde(rename = "loop")]
    repeat: bool,
    #[serde(rename = "holdMs", default)]
    hold: u64,
}

impl Pet {
    fn load(who: Companion) -> Self {
        let mut pet: Self = serde_json::from_str(MANIFEST).unwrap();
        if who == Companion::Mochi {
            pet.states.insert(
                "watch".into(),
                Animation {
                    frames: vec!["jump_0".into()],
                    fps: 1,
                    repeat: false,
                    hold: 0,
                },
            );
            return pet;
        }
        pet.states.clear();
        // Indices run left to right, then top to bottom.
        let mut clip = |name: &str, frames: &[u8], fps, repeat| {
            pet.states.insert(
                name.into(),
                Animation {
                    frames: frames.iter().map(u8::to_string).collect(),
                    fps,
                    repeat,
                    hold: 0,
                },
            );
        };
        clip(
            "idle",
            &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
            6,
            true,
        );
        clip("idle_blink", &[0, 1, 0], 6, false);
        clip("idle_look", &[9, 9, 0], 3, false);
        clip("walk", &[4, 5, 6, 7], if who.dog() { 7 } else { 5 }, true);
        if who == Companion::Tom {
            clip("run", &[20, 21, 22, 23, 24, 25, 26, 27], 20, true);
            clip("sit", &[28, 28, 29, 28], 4, false);
            clip("petting", &[29, 30, 30, 29], 3, true);
            clip("petting_happy", &[30, 30, 29, 28], 3, false);
            clip("drag", &[31], 2, false);
        } else {
            let run = if who.dog() {
                [4, 5, 6, 7]
            } else {
                [20, 21, 22, 23]
            };
            clip("run", &run, 11, true);
            clip("sit", &[0, 0, 1, 0], 4, false);
            clip("petting", &[1, 2, 2, 1], 3, true);
            clip("petting_happy", &[2, 2, 2, 0], 3, false);
            clip("drag", &[3], 2, false);
        }
        clip("sleep_enter", &[9, 9, 8], 3, false);
        clip("sleep", &[8], 1, true);
        clip("wake", &[9, 11, 0], 3, false);
        clip("stretch", &[9, 11, 11, 11, 0], 4, false);
        clip("fall", &[3, 9], 5, false);
        clip("land", &[9, 0], 5, false);
        clip("happy", &[0, 2, 2, 2, 0, 2], 4, false);
        clip("eat", &[10], 1, false);
        clip("roll", &[9, 14, 14, 14, 14, 9], 3, false);
        if who.dog() {
            clip("type", &[0, 2, 3, 2], 5, true);
            clip("shake", &[0, 3, 3, 3, 3, 2], 4, false);
            clip("wag", &[0, 2, 0, 2, 0, 2, 0, 2, 2, 0], 5, false);
            clip("down", &[9], 1, false);
            clip("belly", &[9, 14, 14, 14, 14, 14, 14, 14, 9, 2], 4, false);
            clip("bow", &[2, 11, 11, 11, 2], 4, false);
            clip("watch", &[16, 16, 22, 22, 21, 20, 21, 20, 21, 16], 5, true);
            clip(
                "jump",
                &[23, 23, 17, 17, 18, 18, 18, 19, 19, 23, 20, 16],
                15,
                false,
            );
            clip("sniff", &[15, 15, 15, 15, 15, 0], 3, false);
            clip("retrieve", &[4, 5, 6, 7], 12, true);
            clip("carry", &[12], 1, true);
            clip("deliver", &[13, 13, 13, 13, 2], 3, false);
        } else {
            clip("type", &[3, 0], 5, true);
            clip("idle_groom", &[15, 15, 1, 15, 15, 15], 3, false);
            clip("knead", &[9, 9, 3, 9, 9, 3, 9], 3, false);
            clip("annoyed", &[1, 3, 1], 4, false);
            clip("tail_annoyed", &[3, 0, 3], 3, false);
            clip("crawl", &[13, 13, 13, 13, 13, 13, 4, 5, 6, 7], 5, true);
            clip("climb", &[3, 12, 3], 4, false);
            clip("watch", &[16], 1, false);
            clip(
                "jump",
                &[13, 13, 17, 17, 18, 18, 18, 12, 19, 13, 16, 16],
                15,
                false,
            );
            clip("pounce", &[13, 12, 12, 12], 7, false);
            clip("swat", &[3, 0, 3, 0], 7, false);
        }
        pet
    }
}

pub struct Sheet {
    pub size: i32,
    pub frames: HashMap<String, RgbaImage>,
}

// Layered windows need premultiplied BGRA, including at antialiased edges.
fn premultiply(tile: &mut RgbaImage) {
    for pixel in tile.pixels_mut() {
        pixel.0.swap(0, 2);
        let a = pixel[3] as u16;
        for c in &mut pixel.0[..3] {
            *c = ((*c as u16 * a + 127) / 255) as u8;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lure {
    Fish,
    Chicken,
    Biscuit,
    Yarn,
    Tennis,
    Duck,
    Butterfly,
}

impl Lure {
    pub const ALL: [(Self, &'static str); 7] = [
        (Self::Fish, "Fish"),
        (Self::Chicken, "Chicken drumstick"),
        (Self::Biscuit, "Bone biscuit"),
        (Self::Yarn, "Ball of yarn"),
        (Self::Tennis, "Tennis ball"),
        (Self::Duck, "Rubber duck"),
        (Self::Butterfly, "Butterfly"),
    ];
    fn food(self) -> bool {
        matches!(self, Self::Fish | Self::Chicken | Self::Biscuit)
    }
    pub fn frame(self, now: u64) -> u32 {
        if self == Self::Butterfly {
            [6, 7, 8, 7][(now / 85 % 4) as usize]
        } else {
            self as u32
        }
    }
    pub fn image(frame: u32, size: u32) -> RgbaImage {
        static ITEMS: std::sync::OnceLock<RgbaImage> = std::sync::OnceLock::new();
        let items = ITEMS.get_or_init(|| {
            let mut img = image::load_from_memory(include_bytes!("../pets/chase.png"))
                .unwrap()
                .into_rgba8();
            premultiply(&mut img);
            img
        });
        let side = items.width() / 3;
        let tile =
            image::imageops::crop_imm(items, (frame % 3) * side, (frame / 3) * side, side, side);
        resize(&*tile, size, size, FilterType::Triangle)
    }
}

impl Sheet {
    pub fn load(size: i32, who: Companion) -> Self {
        let mut frames = HashMap::new();
        let mut add = |name: String, mut tile: RgbaImage| {
            premultiply(&mut tile);
            let mut scaled = resize(&tile, size as u32, size as u32, FilterType::Triangle);
            for pixel in scaled.pixels_mut() {
                if pixel[3] <= 24 {
                    pixel.0 = [0; 4];
                }
            }
            frames.insert(name, scaled);
        };
        if who == Companion::Tom {
            // Tom's sheet has four columns, with two rows for the running cycle.
            let src = image::load_from_memory(include_bytes!("../pets/tom.png"))
                .unwrap()
                .into_rgba8();
            let side = src.width() / 4;
            for i in 0..4 * (src.height() / side) {
                add(
                    i.to_string(),
                    src.view(i % 4 * side, i / 4 * side, side, side).to_image(),
                );
            }
            return Self { size, frames };
        }
        if who != Companion::Mochi {
            // Hand-aligned ground lines keep paws stationary across each 4x4 sheet.
            let (bytes, floor): (&[u8], [u32; 16]) = match who {
                Companion::Ginger => (
                    include_bytes!("../pets/ginger.png"),
                    [
                        295, 295, 288, 297, 570, 570, 571, 572, 868, 870, 875, 891, 1177, 1169,
                        1177, 1212,
                    ],
                ),
                Companion::Luna => (
                    include_bytes!("../pets/luna.png"),
                    [
                        299, 299, 299, 300, 583, 583, 583, 583, 892, 883, 899, 908, 1188, 1183,
                        1197, 1221,
                    ],
                ),
                Companion::Biscuit => (
                    include_bytes!("../pets/biscuit.png"),
                    [
                        287, 287, 287, 287, 565, 564, 564, 564, 876, 878, 896, 889, 1183, 1219,
                        1190, 1192,
                    ],
                ),
                Companion::Maple => (
                    include_bytes!("../pets/maple.png"),
                    [
                        297, 297, 297, 297, 569, 569, 570, 569, 868, 875, 898, 896, 1210, 1235,
                        1196, 1215,
                    ],
                ),
                Companion::Pip => (
                    include_bytes!("../pets/pip.png"),
                    [
                        288, 288, 288, 289, 574, 571, 568, 568, 877, 870, 889, 895, 1190, 1165,
                        1182, 1212,
                    ],
                ),
                Companion::Peaches => (
                    include_bytes!("../pets/peaches.png"),
                    [
                        291, 291, 289, 291, 564, 563, 562, 562, 883, 876, 890, 888, 1186, 1189,
                        1184, 1215,
                    ],
                ),
                Companion::Koda => (
                    include_bytes!("../pets/koda.png"),
                    [
                        297, 297, 297, 297, 574, 576, 574, 576, 872, 877, 900, 895, 1193, 1237,
                        1195, 1215,
                    ],
                ),
                Companion::Dot => (
                    include_bytes!("../pets/dot.png"),
                    [
                        297, 297, 297, 299, 566, 567, 567, 568, 869, 871, 891, 896, 1188, 1222,
                        1201, 1203,
                    ],
                ),
                Companion::Toffee => (
                    include_bytes!("../pets/toffee.png"),
                    [
                        297, 297, 297, 297, 564, 566, 563, 566, 870, 870, 886, 886, 1192, 1215,
                        1195, 1195,
                    ],
                ),
                Companion::Mochi | Companion::Tom => unreachable!(),
            };
            let source = image::load_from_memory_with_format(bytes, ImageFormat::Png)
                .unwrap()
                .into_rgba8();
            for (i, bottom) in floor.into_iter().enumerate() {
                let col = i % 4;
                let edges = match (who, i / 4) {
                    (Companion::Luna, 1) => [0, 314, 627, 950, 1254],
                    (Companion::Dot | Companion::Koda, 3) => [0, 321, 616, 941, 1254],
                    (Companion::Toffee, 3) => [0, 328, 605, 938, 1254],
                    _ => [0, 314, 627, 941, 1254],
                };
                let y = source.height() * (i / 4) as u32 / 4;
                let part = image::imageops::crop_imm(
                    &source,
                    edges[col],
                    y,
                    edges[col + 1] - edges[col],
                    bottom + 3 - y,
                );
                let mut tile = RgbaImage::new(332, 332);
                let left = (332 - i64::from(part.width())) / 2;
                image::imageops::replace(&mut tile, &*part, left, (320 + y - bottom) as i64);
                add(i.to_string(), tile);
            }
            // Each motion sheet has one row per animal. Align the lowest
            // opaque paw to the same floor as the original walking frames.
            let row = match who {
                Companion::Maple | Companion::Ginger => 0,
                Companion::Biscuit | Companion::Luna => 1,
                Companion::Koda | Companion::Pip => 2,
                Companion::Dot | Companion::Peaches => 3,
                Companion::Toffee => 4,
                Companion::Mochi | Companion::Tom => unreachable!(),
            };
            let mut poses = |bytes: &[u8], start: usize, xs: [u32; 5], ys: &[u32], side: u32| {
                let src = image::load_from_memory(bytes).unwrap().into_rgba8();
                for col in 0..4 {
                    let part = src.view(
                        xs[col],
                        ys[row],
                        xs[col + 1] - xs[col],
                        ys[row + 1] - ys[row],
                    );
                    let (mut left, mut right, mut floor) = (part.width(), 0, 0);
                    for (x, y, pixel) in part.pixels() {
                        if pixel[3] > 110 {
                            left = left.min(x);
                            right = right.max(x);
                            floor = floor.max(y);
                        }
                    }
                    let mut tile = RgbaImage::new(side, side);
                    let x = (i64::from(side) - i64::from(left + right)) / 2;
                    let y = i64::from(side * 96 / 100) - i64::from(floor);
                    image::imageops::replace(&mut tile, &*part, x, y);
                    add((start + col).to_string(), tile);
                }
            };
            if who.dog() {
                poses(
                    include_bytes!("../pets/dogs-leap.png"),
                    16,
                    [0, 280, 526, 821, 1122],
                    &[0, 320, 585, 858, 1126, 1402],
                    292,
                );
                poses(
                    include_bytes!("../pets/dogs-ready.png"),
                    20,
                    [0, 280, 561, 841, 1122],
                    &[0, 294, 550, 835, 1111, 1402],
                    282,
                );
            } else {
                poses(
                    include_bytes!("../pets/cats-leap.png"),
                    16,
                    [0, 315, 606, 958, 1261],
                    &[0, 309, 613, 920, 1247],
                    347,
                );
                poses(
                    include_bytes!("../pets/cats-run.png"),
                    20,
                    [0, 314, 637, 947, 1254],
                    &[0, 314, 628, 940, 1254],
                    314,
                );
            }
            return Self { size, frames };
        }
        let index: serde_json::Value = serde_json::from_str(INDEX).unwrap();
        let source = image::load_from_memory_with_format(PNG, ImageFormat::Png)
            .unwrap()
            .into_rgba8();
        for (name, entry) in index["frames"].as_object().unwrap() {
            let rect = &entry["frame"];
            let tile = image::imageops::crop_imm(
                &source,
                rect["x"].as_u64().unwrap() as u32,
                rect["y"].as_u64().unwrap() as u32,
                512,
                512,
            )
            .to_image();
            add(name.clone(), tile);
        }
        Self { size, frames }
    }
}

const AUTO: &[(&str, u32, u64)] = &[
    ("walk", 14, 9000),
    ("crawl", 6, 30000),
    ("idle_blink", 10, 8000),
    ("idle_look", 14, 16000),
    ("sit", 12, 18000),
    ("stretch", 12, 24000),
    ("happy", 10, 28000),
    ("eat", 5, 35000),
    ("idle_groom", 11, 35000),
    ("roll", 8, 45000),
    ("knead", 9, 40000),
];
const DOG_AUTO: &[(&str, u32, u64)] = &[
    ("walk", 24, 6000),
    ("sniff", 20, 12000),
    ("bow", 12, 18000),
    ("shake", 5, 35000),
    ("happy", 12, 12000),
    ("idle_look", 10, 12000),
    ("sit", 12, 12000),
    ("roll", 8, 30000),
];
const DOG_SHOW: &[&str] = &[
    "sit", "shake", "happy", "bow", "roll", "sniff", "walk", "run", "shake", "happy",
];
const SHOW: &[&str] = &[
    "idle_blink",
    "idle_look",
    "sit",
    "stretch",
    "idle_groom",
    "happy",
    "eat",
    "jump",
    "roll",
    "knead",
    "petting",
    "petting_happy",
    "walk",
    "crawl",
    "climb",
    "run",
    "pounce",
    "swat",
    "sleep_enter",
    "sleep",
    "wake",
    "idle",
];

// Mouse coordinates are fractions of the usable display so a size or DPI
// change keeps the route on screen. Speed and contact use pet widths.
pub struct Mouse {
    pos: f64,
    goal: f64,
    leg: usize,
    run_at: u64,
    pub right: bool,
}

impl Mouse {
    pub fn image(who: Companion, frame: u32, size: u32) -> RgbaImage {
        use std::sync::OnceLock;
        static POPPY: OnceLock<RgbaImage> = OnceLock::new();
        static JERRY: OnceLock<RgbaImage> = OnceLock::new();
        let (sheet, bytes): (_, &[u8]) = if who == Companion::Tom {
            (&JERRY, include_bytes!("../pets/jerry.png"))
        } else {
            (&POPPY, include_bytes!("../pets/poppy.png"))
        };
        let src = sheet.get_or_init(|| {
            let mut img = image::load_from_memory(bytes).unwrap().into_rgba8();
            premultiply(&mut img);
            img
        });
        let side = src.width() / 4;
        let tile = image::imageops::crop_imm(
            src,
            frame % 4 * src.width() / 4,
            frame / 4 * side,
            side,
            side,
        );
        resize(&*tile, size, size, FilterType::Triangle)
    }

    pub fn frame(&self, now: u64, tagged: bool) -> u32 {
        if tagged {
            7
        } else if now < self.run_at {
            if self.run_at - now < 150 { 6 } else { 4 }
        } else if now - self.run_at < 120 {
            5
        } else {
            ((now - self.run_at) / 65 % 4) as u32
        }
    }

    fn turn(&mut self) {
        let edge = fastrand::f64() * 0.06;
        self.goal = if self.right { 1. - edge } else { edge };
    }

    pub fn step(&mut self, now: u64, dt: f64, width: f64, tagged: bool) -> f64 {
        // Reserve a quarter pet width on each end for the mouse's radius.
        let span = (width - 0.5).max(0.01);
        if !tagged && now >= self.run_at {
            let dx = self.goal - self.pos;
            let speed = if now - self.run_at < 320 { 4.6 } else { 3.1 };
            let step = speed * dt.min(0.05) / span;
            if dx.abs() <= step {
                self.pos = self.goal;
                self.right = !self.right;
                self.leg = (self.leg + 1) % 3;
                self.run_at = now + if self.leg == 0 { 4000 } else { 230 };
                self.turn();
            } else {
                self.pos += step.copysign(dx);
            }
        }
        0.25 + self.pos * span
    }
}

pub struct Scene {
    pub who: Companion,
    pet: Pet,
    pub state: &'static str,
    start: u64,
    until: u64,
    pub last_input: u64,
    pub lively: bool,
    pub quiet: bool,
    pub chase: bool,
    pub laser: bool,
    pub lure: Option<Lure>,
    pub mouse: Option<Mouse>,
    velocity: (f64, f64),
    pub caught: Option<(f64, f64)>,
    near_since: Option<u64>,
    next_reach: u64,
    last_aim: Option<(f64, f64)>,
    jump_distance: f64,
    edge_reach: f64,
    approaching: bool,
    reach: Option<(f64, f64)>,
    next_turn: u64,
    swats: u8,
    next_swat: u64,
    next_pounce: u64,
    pub direction: i32,
    pub show: usize,
    history: HashMap<&'static str, u64>,
    taps: Vec<&'static str>,
    last_tap: Option<u64>,
    tail: Option<u64>,
    feed: Option<u64>,
    fetch_home: f64,
    fetch_goal: f64,
    fetch_ms: u64,
}

impl Scene {
    pub fn new(who: Companion, lively: bool) -> Self {
        Self {
            who,
            pet: Pet::load(who),
            state: "idle",
            start: 0,
            until: 0,
            last_input: 0,
            lively,
            quiet: false,
            chase: false,
            laser: false,
            lure: None,
            mouse: None,
            velocity: (0., 0.),
            caught: None,
            near_since: None,
            next_reach: 0,
            last_aim: None,
            jump_distance: 0.,
            edge_reach: 0.,
            approaching: false,
            reach: None,
            next_turn: 0,
            swats: 0,
            next_swat: 0,
            next_pounce: 0,
            direction: -1,
            show: 0,
            history: HashMap::new(),
            taps: Vec::new(),
            last_tap: None,
            tail: None,
            feed: None,
            fetch_home: 0.,
            fetch_goal: 0.,
            fetch_ms: 0,
        }
    }
    pub fn frame(&self, now: u64) -> &str {
        let anim = &self.pet.states[self.state];
        if self.state == "jump" && self.reach.is_some_and(|(_, y)| y >= -0.05) {
            let p = self.flight(now);
            if p > 0. && p < 1. {
                return if self.who == Companion::Mochi {
                    "swat_3"
                } else {
                    "19"
                };
            }
        }
        if self.reach.is_some() && self.state != "jump" {
            let raised = now >= self.start + 120 && now + 90 < self.until;
            return match (self.who == Companion::Mochi, raised) {
                (true, true) => "swat_2",
                (true, false) => "swat_0",
                (false, true) => "3",
                (false, false) => "0",
            };
        }
        let i = ((now.saturating_sub(self.start)) * anim.fps / 1000) as usize;
        let n = anim.frames.len();
        &anim.frames[if anim.repeat { i % n } else { i.min(n - 1) }]
    }
    pub fn flipped(&self) -> bool {
        if self.who != Companion::Mochi && self.state == "swat" {
            return self.direction < 0;
        }
        self.direction > 0
            && matches!(
                self.state,
                "walk"
                    | "watch"
                    | "run"
                    | "jump"
                    | "crawl"
                    | "climb"
                    | "pounce"
                    | "swat"
                    | "shake"
                    | "sniff"
                    | "retrieve"
                    | "carry"
                    | "bow"
            )
    }
    pub fn zone(&self, mut x: f64, y: f64) -> &'static str {
        if self.flipped() {
            x = 512.0 - x;
        }
        if self.who != Companion::Mochi {
            if y < 290. {
                return "head";
            }
            let tail_right = self.who != Companion::Luna;
            if y > 340. && ((tail_right && x > 358.) || (!tail_right && x < 154.)) {
                return "tail";
            }
            if y >= 402. {
                return "legs";
            }
            return if x < 158. {
                "left"
            } else if x > 354. {
                "right"
            } else {
                "body"
            };
        }
        for z in &self.pet.display.zones {
            let dx = 2.0 * (x - z.x) / z.width - 1.0;
            let dy = 2.0 * (y - z.y) / z.height - 1.0;
            if if z.shape == "ellipse" {
                dx * dx + dy * dy <= 1.0
            } else {
                dx.abs() <= 1.0 && dy.abs() <= 1.0
            } {
                return match z.id.as_str() {
                    "tail" => "tail",
                    "head" => "head",
                    "legs" => "legs",
                    "flank_left" => "left",
                    "flank_right" => "right",
                    _ => "body",
                };
            }
        }
        "body"
    }
    pub fn play(&mut self, state: &'static str, now: u64) {
        self.reach = None;
        self.jump_distance = 0.;
        self.edge_reach = 0.;
        self.approaching = false;
        let a = &self.pet.states[state];
        let natural = (1000 * a.frames.len() as u64).div_ceil(a.fps) + a.hold;
        let ms = match state {
            "type" => 700,
            "watch" => 2200,
            "eat" => 3000,
            "walk" if self.who.dog() => 3500,
            "walk" => 6000,
            "crawl" => 5000,
            "climb" => 1600,
            "idle_blink" => 650,
            "idle_look" => 1200,
            "idle_groom" | "sit" => 1800,
            "happy" => 1600,
            "stretch" => 1700,
            "annoyed" => 1100,
            "tail_annoyed" => 1300,
            _ => 0,
        };
        self.start = now;
        self.state = state;
        self.until = now
            + if self.show != 0 && a.repeat {
                2000
            } else {
                natural.max(ms)
            };
    }
    pub fn cancel(&mut self, now: u64) {
        self.show = 0;
        self.chase = false;
        self.laser = false;
        self.lure = None;
        self.mouse = None;
        self.velocity = (0., 0.);
        self.caught = None;
        self.near_since = None;
        self.last_aim = None;
        self.swats = 0;
        self.next_swat = 0;
        self.next_pounce = 0;
        self.last_input = now;
        self.play("idle", now);
    }
    pub fn action(&mut self, index: usize, now: u64) {
        let state = self.who.actions()[index].1;
        let stop_laser = self.laser && state == "laser";
        self.cancel(now);
        if state == "laser" {
            self.laser = !stop_laser;
            self.chase = self.laser;
            return;
        }
        self.play(state, now);
        match state {
            "run" => {
                self.next_turn = now + 700;
                self.until = now + 4200;
            }
            "down" => self.until = now + 4500,
            "swat" => self.until = now + 900,
            _ => {}
        }
    }

    fn jump_at(&mut self, now: u64, dx: f64, dy: f64) {
        self.direction = if dx < 0. { -1 } else { 1 };
        self.play("jump", now);
        self.reach = Some((dx, dy));
        self.last_aim = self.reach;
        self.near_since = Some(now);
        self.next_reach = self.until + 120;
    }
    // Forward motion changes the pet's position permanently. Only the height
    // follows a parabola. Use elapsed time so missed frames never lose a step.
    pub fn jump_step(&mut self, now: u64, room: f64) -> f64 {
        let Some((dx, _)) = self.reach else { return 0. };
        if self.state != "jump" {
            return 0.;
        }
        let p = self.flight(now);
        let sign = self.direction as f64;
        // At the apex (p = 0.5) the paw travels exactly the gap to the target.
        let gap = (dx.abs() - self.jump_paw().0.abs()).clamp(0., 0.81);
        let distance = gap * p * (7. - 2. * p) / 3.;
        let step = sign * (distance - self.jump_distance.abs()).clamp(0., room.max(0.));
        self.jump_distance += step;
        // Let the paw reach the edge without moving the landing spot off screen.
        self.edge_reach = sign * (distance.min(gap) - self.jump_distance.abs()).clamp(0., 0.25);
        // These points are relative to the pet. Keep them fixed on screen.
        for (x, _) in [&mut self.last_aim, &mut self.caught].into_iter().flatten() {
            *x -= step;
        }
        step
    }
    fn flight(&self, now: u64) -> f64 {
        let t = (now - self.start) as f64 / (self.until - self.start) as f64;
        // Keep the extended paw visible at contact for about 70 ms.
        if t < 0.43 {
            ((t - 0.17) / 0.52).clamp(0., 0.5)
        } else {
            (0.5 + (t - 0.52) / 0.46).clamp(0.5, 1.)
        }
    }
    pub fn pointer_only(&self) -> bool {
        self.chase && !self.laser && self.lure.is_none() && self.mouse.is_none()
    }
    // Distances are fractions of the displayed pet size. Keep watching a
    // moving pointer after landing, but don't keep jumping at a parked mouse.
    pub fn hover(&mut self, now: u64, dx: f64, dy: f64, enabled: bool, edge: i32) {
        let radius = if self.approaching || matches!(self.state, "watch" | "jump") {
            2.45
        } else {
            1.65
        };
        let seated = self.reach.is_some() && self.state != "jump";
        if !enabled
            || self.lure.is_some()
            || self.mouse.is_some()
            || self.laser
            || self.show != 0
            || (!self.pointer_only() && (self.quiet || dx.hypot(dy) > radius))
        {
            if self.approaching || seated {
                self.play("watch", now);
            }
            self.near_since = None;
            self.last_aim = None;
            return;
        }
        // Near a screen edge, take the run-up from the side with space.
        let min_gap = self.paw_for_height(dy).0 - 0.01;
        let side = if edge != 0 && dx.abs() < min_gap {
            edge
        } else if dx < 0. {
            -1
        } else {
            1
        };
        let ahead = dx * side as f64;
        let (paw_x, paw_y) = self.raised_paw();
        let offset = (dx - side as f64 * paw_x, dy - paw_y);
        let close = offset.0.abs() <= 0.08 && offset.1.abs() <= 0.06;
        if seated {
            if close {
                self.direction = side;
                self.reach = Some(offset);
                self.last_aim = Some((dx, dy));
                return;
            }
            // Drop the old pose as soon as the cursor leaves the paw.
            self.play("watch", now);
            self.next_reach = now;
            self.last_aim = None;
        }
        let short = ahead < min_gap;
        if self.state == "jump" {
            let Some((x, y)) = self.reach else { return };
            if now < self.start + 130 {
                if !short && ahead <= 1.10 {
                    self.direction = side;
                    self.reach = Some((dx, dy));
                    self.last_aim = self.reach;
                    return;
                }
                self.play("watch", now);
                self.next_reach = now;
                self.last_aim = None;
            } else {
                // Follow small changes through the ascent. Keep a real miss if
                // the pointer crosses behind the animal or escapes its reach.
                if self.flight(now) <= 0.5 && side == self.direction && (dy < -0.05) == (y < -0.05)
                {
                    let sign = self.direction as f64;
                    let paw = self.jump_paw().0.abs();
                    let aim_x = sign
                        * (sign * (dx + self.jump_distance).clamp(x - 0.04, x + 0.04))
                            .clamp(paw, paw + 0.81);
                    let aim_y = dy.clamp(y - 0.05, y + 0.05);
                    self.reach = Some((aim_x, aim_y));
                    self.last_aim = Some((aim_x - self.jump_distance, aim_y));
                }
                return;
            }
        }
        if !self.approaching
            && !matches!(
                self.state,
                "idle" | "idle_blink" | "idle_look" | "sit" | "watch"
            )
        {
            return;
        }
        let since = *self.near_since.get_or_insert(now);
        if now < since + 70
            || self
                .last_aim
                .is_some_and(|(x, y)| (dx - x).hypot(dy - y) < 0.16)
        {
            return;
        }
        self.direction = side;
        if !close && (short || ahead > if self.approaching { 0.83 } else { 1.06 }) {
            if short {
                self.direction = -side;
            }
            if !self.approaching {
                self.play("walk", now);
                self.approaching = true;
                self.last_aim = None;
            }
            return;
        }
        if self.state != "watch" {
            self.play("watch", now);
        }
        if now < since + 250 || now < self.next_reach {
            return;
        }
        if !(-2.45..=0.46).contains(&dy) {
            return;
        }
        if !close {
            self.jump_at(now, dx, dy);
            return;
        }
        self.play(if self.who.dog() { "shake" } else { "swat" }, now);
        self.last_aim = Some((dx, dy));
        self.reach = Some(offset);
        self.until = now + 650;
        self.next_reach = self.until + 120;
    }

    // Contact points measured on the rendered sprites in pet widths from centre.
    fn raised_paw(&self) -> (f64, f64) {
        match self.who {
            Companion::Mochi => (0.44, 0.10),
            Companion::Luna => (0.32, -0.14),
            Companion::Ginger | Companion::Pip => (0.26, -0.14),
            Companion::Peaches => (0.24, -0.10),
            Companion::Tom => (0.314, -0.175),
            Companion::Biscuit => (0.17, 0.18),
            Companion::Maple => (0.03, 0.11),
            Companion::Koda => (0.21, 0.09),
            Companion::Dot => (0.15, 0.04),
            Companion::Toffee => (0.075, 0.12),
        }
    }
    fn paw_for_height(&self, dy: f64) -> (f64, f64) {
        if dy >= -0.05 {
            return match self.who {
                Companion::Mochi => (0.26, 0.38),
                Companion::Toffee => (0.30, 0.395),
                Companion::Tom => (0.334, 0.372),
                _ if self.who.dog() => (0.345, 0.39),
                _ => (0.30, 0.405),
            };
        }
        match self.who {
            Companion::Mochi => (0.305, 0.09),
            Companion::Luna => (0.385, 0.115),
            Companion::Pip => (0.41, 0.135),
            Companion::Tom => (0.325, 0.110),
            Companion::Ginger | Companion::Peaches => (0.385, 0.135),
            Companion::Biscuit => (0.38, 0.09),
            Companion::Maple => (0.385, 0.0),
            Companion::Koda => (0.39, 0.11),
            Companion::Dot => (0.41, 0.03),
            Companion::Toffee => (0.38, 0.075),
        }
    }
    fn jump_paw(&self) -> (f64, f64) {
        let (x, y) = self.paw_for_height(self.reach.map_or(-1., |(_, y)| y));
        (self.direction as f64 * x, y)
    }
    pub fn reach_offset(&self, now: u64, size: i32) -> (i32, i32) {
        if self.state != "jump" && self.reach.is_none() {
            return (0, 0);
        }
        let t = (now - self.start) as f64 / (self.until - self.start) as f64;
        if self.state == "jump" {
            // Keep the crouch and landing grounded and aim the forepaw at the cursor.
            let p = self.flight(now);
            let dy = self
                .reach
                .map_or(-0.62, |(_, y)| (y - self.jump_paw().1).clamp(-2.6, 0.));
            let arc = 4. * p * (1. - p);
            return (
                (size as f64 * self.edge_reach * arc).round() as i32,
                (size as f64 * dy * arc).round() as i32,
            );
        }
        let Some((dx, dy)) = self.reach else {
            return (0, 0);
        };
        let p = (t.min(1. - t) * 3.5).clamp(0., 1.);
        let distance = size as f64 * p * p * (3. - 2. * p);
        (
            (distance * dx).round() as i32,
            (distance * dy).round() as i32,
        )
    }
    pub fn perform(&mut self, now: u64) {
        self.cancel(now);
        self.show = 1;
        self.play(self.routine()[0], now);
    }
    fn routine(&self) -> &'static [&'static str] {
        if self.who.dog() { DOG_SHOW } else { SHOW }
    }
    pub fn typing(&mut self, now: u64) {
        self.last_input = now;
        if self.show != 0
            || self.reach.is_some()
            || self.approaching
            || matches!(self.state, "run" | "jump")
            || self.chase
            || matches!(
                self.state,
                "eat" | "drag" | "fall" | "land" | "petting" | "retrieve" | "carry" | "deliver"
            )
        {
            return;
        }
        if self.state == "type" {
            self.until = now + 700;
        } else {
            self.play("type", now);
        }
    }
    pub fn feed(&mut self, now: u64) {
        if self.state == "eat" {
            return;
        }
        self.cancel(now);
        if self.feed.is_some_and(|t| now - t < 15000) {
            self.play("idle_look", now);
        } else {
            self.feed = Some(now);
            self.play("eat", now);
        }
    }
    pub fn toggle_mouse(&mut self, now: u64, x: f64, width: f64) {
        let stop = self.mouse.is_some();
        self.cancel(now);
        if stop {
            return;
        }
        let right = x < width / 2.;
        let start = x + if right { 1. } else { -1. };
        let mut mouse = Mouse {
            pos: ((start - 0.25) / (width - 0.5).max(0.01)).clamp(0., 1.),
            goal: 0.,
            leg: 0,
            run_at: now + 350,
            right,
        };
        mouse.turn();
        self.direction = if right { 1 } else { -1 };
        self.chase = true;
        self.next_pounce = now + 550;
        self.mouse = Some(mouse);
        self.play(if self.who.dog() { "bow" } else { "crawl" }, now);
    }
    pub fn start_chase(&mut self, lure: Lure, now: u64) {
        self.cancel(now);
        self.chase = true;
        self.lure = Some(lure);
        self.next_pounce = now + 400;
    }

    // Distances and velocity use pet widths so the same chase works at every DPI.
    // The jump has a fixed destination. Pulling the lure away can make it miss.
    pub fn pursue(&mut self, now: u64, dt: f64, dx: f64, dy: f64, size: i32) -> (f64, f64) {
        if self.lure.is_none() && self.mouse.is_none() {
            return (0., 0.);
        }
        let dog = self.who.dog();
        if self.state == "jump" {
            if now < self.until {
                let t = (now - self.start) as f64 / (self.until - self.start) as f64;
                if self.caught.is_none() && (0.43..=0.52).contains(&t) {
                    let (rx, ry) = self.reach_offset(now, size);
                    let (px, py) = self.jump_paw();
                    let gap = (dx - px - rx as f64 / size as f64)
                        .hypot(dy - py - ry as f64 / size as f64);
                    if gap < 0.08 {
                        self.caught = Some((dx, dy));
                    }
                }
                return (0., 0.);
            }
            if self.caught.is_some() {
                if let Some(mouse) = self.mouse.as_mut() {
                    mouse.run_at = now + 260;
                    self.caught = None;
                    self.next_pounce = now + 650;
                    self.play("watch", now);
                    return (0., 0.);
                }
                let lure = self.lure.unwrap();
                let reaction = if lure.food() {
                    "eat"
                } else if dog && lure == Lure::Tennis {
                    "deliver"
                } else if dog {
                    "wag"
                } else {
                    "swat"
                };
                self.play(reaction, now);
                self.until = now + if lure.food() { 2200 } else { 1400 };
            } else {
                self.play(if dog { "bow" } else { "crawl" }, now);
                self.next_pounce = now + 240;
            }
        }
        if let Some((cx, cy)) = self.caught {
            if now >= self.until && !matches!(self.state, "happy" | "idle") {
                self.play("happy", now);
            }
            if self.state == "happy" && now >= self.until {
                self.play("idle", now);
            }
            // A parked mouse must not repeatedly feed the pet.
            if !matches!(self.state, "happy" | "idle") || (cx - dx).hypot(cy - dy) < 0.48 {
                return (0., 0.);
            }
            self.caught = None;
            self.next_pounce = now + 350;
        }
        let min_gap = self.paw_for_height(dy).0 - 0.01;
        if dx.abs() >= min_gap {
            self.direction = if dx > 0. { 1 } else { -1 };
        }
        let running = self.mouse.as_ref().is_some_and(|m| now >= m.run_at);
        let in_reach = (-1.5..=0.36).contains(&dy);
        if !running && now >= self.next_pounce && (min_gap..=1.10).contains(&dx.abs()) && in_reach {
            self.velocity = (0., 0.);
            self.jump_at(now, dx, dy);
            return (0., 0.);
        }
        // Run just behind the mouse with the feet on the same line. When it
        // stops, use the same approach and paw contact as a stationary toy.
        let tx = if !running && dx.abs() < min_gap {
            dx - self.direction as f64 * 0.6
        } else {
            dx.signum() * (dx.abs() - if running { 0.68 } else { 0.55 }).max(0.)
        };
        let ty = if in_reach { 0. } else { dy };
        let d = tx.hypot(ty);
        let (pose, speed) = if self.mouse.is_some() && (running || d > 1.15) {
            ("run", (d * 4.).min(4.15))
        } else if d < 0.10 {
            (if dog { "bow" } else { "crawl" }, 0.)
        } else if d < 1.15 {
            if dog { ("walk", 1.30) } else { ("crawl", 0.92) }
        } else if dog {
            ("run", 3.05)
        } else {
            ("run", 2.68)
        };
        if self.state != pose {
            self.play(pose, now);
        }
        // Limit acceleration, including when the pointer reverses direction.
        let goal = speed / d.max(0.01);
        let (vx, vy) = self.velocity;
        let (ax, ay) = (tx * goal - vx, ty * goal - vy);
        let dt = dt.min(0.05);
        let blend = (dt * 10. / ax.hypot(ay).max(0.01)).min(1.);
        self.velocity = (vx + ax * blend, vy + ay * blend);
        (self.velocity.0 * dt, self.velocity.1 * dt)
    }

    // A caught item moves with the jumping paw, then the mouth, bowl or toy.
    pub fn lure_pose(&self, now: u64, dx: f64, dy: f64, size: i32) -> Option<(f64, f64, f64)> {
        let lure = self.lure?;
        if self.caught.is_none() {
            return Some((dx, dy, 0.32));
        }
        let sign = self.direction as f64;
        let (px, py) = self.jump_paw();
        let t = (now - self.start) as f64;
        let (rest_x, rest_y) = if lure.food() {
            if self.who == Companion::Mochi {
                (0.14, 0.38)
            } else {
                (-0.19, 0.33)
            }
        } else if lure == Lure::Butterfly {
            (sign * 0.27, -0.06)
        } else if self.who.dog() {
            (0., -0.015)
        } else {
            (sign * 0.24, 0.35)
        };
        match self.state {
            "jump" => {
                let (x, y) = self.reach_offset(now, size);
                let progress = t / (self.until - self.start) as f64;
                let p = ((progress - 0.64) / 0.32).clamp(0., 1.);
                let land = p * p * (3. - 2. * p);
                Some((
                    (px + x as f64 / size as f64) * (1. - land) + rest_x * land,
                    (py + y as f64 / size as f64) * (1. - land) + rest_y * land,
                    0.29 - 0.05 * land,
                ))
            }
            "eat" if t < 1600. => {
                let bite = (t / 320.).floor();
                Some((
                    rest_x,
                    rest_y + 0.016 * (t * 0.018).sin(),
                    0.245 - bite * 0.038,
                ))
            }
            "swat" | "wag" if lure == Lure::Butterfly && t < 1050. => {
                let p = t / 1050.;
                Some((rest_x + sign * p * 0.38, rest_y - p * 0.9, 0.25 * (1. - p)))
            }
            "swat" if t < 1250. => {
                let p = t / 1250.;
                Some((
                    rest_x + sign * p * 0.55,
                    rest_y - (1. - p) * 0.56 * (p * 9.42).sin().abs(),
                    0.24,
                ))
            }
            "wag" if t < 1350. => Some((0.02 * (t * 0.022).sin(), rest_y, 0.21)),
            _ => None,
        }
    }
    pub fn fetch(&mut self, now: u64, x: f64, left: f64, right: f64, scale: f64) {
        self.cancel(now);
        self.direction = if x - left > right - x { -1 } else { 1 };
        self.fetch_home = x;
        self.fetch_goal = (x + self.direction as f64 * 440. * scale).clamp(left, right.max(left));
        self.fetch_ms = ((self.fetch_goal - x).abs() / scale * 3.0).max(600.) as u64;
        self.play("retrieve", now);
    }
    // Return the dog's x and, while the ball is loose, its x and height above ground.
    pub fn fetch_step(&mut self, now: u64) -> (f64, Option<(f64, f64)>) {
        let t = now - self.start;
        let distance = self.fetch_goal - self.fetch_home;
        if self.state == "retrieve" {
            let throw = (t as f64 / 570.).min(1.);
            let run = (t.saturating_sub(180) as f64 / self.fetch_ms as f64).min(1.);
            if run < 1. {
                let height = (1. - throw) * (54. + 320. * throw);
                return (
                    self.fetch_home + distance * run,
                    Some((self.fetch_home + distance * throw, height)),
                );
            }
            self.direction *= -1;
            self.play("carry", now);
            return (self.fetch_goal, None);
        }
        let back = (t as f64 / self.fetch_ms as f64).min(1.);
        if back >= 1. {
            self.play("deliver", now);
        }
        (self.fetch_goal - distance * back, None)
    }
    pub fn lift(&self, now: u64) -> f64 {
        if self.who == Companion::Mochi {
            return 0.;
        }
        let t = (now - self.start) as f64;
        match self.state {
            "carry" => 6. * (t * std::f64::consts::PI / 215.).sin().abs(),
            "belly" if (250. ..2000.).contains(&t) => {
                4. * ((t - 250.) * std::f64::consts::PI / 175.).sin().abs()
            }
            "eat" => 2. * (t * std::f64::consts::PI / 380.).sin().abs(),
            "pounce" => {
                let p = t / (self.until - self.start) as f64;
                4. * p * (1. - p) * 14.
            }
            _ => 0.,
        }
    }
    pub fn tap(&mut self, zone: &'static str, now: u64) {
        self.cancel(now);
        let gap = self.last_tap.map_or(u64::MAX, |t| now - t);
        self.last_tap = Some(now);
        if gap > 3000 {
            self.taps.clear();
        }
        self.taps.push(zone);
        if self.taps.len() > 4 {
            self.taps.remove(0);
        }
        if self.taps == ["head", "body", "legs", "tail"] {
            self.perform(now);
            return;
        }
        let double = gap < 280;
        if self.who.dog() {
            self.play(
                match (zone, double) {
                    ("legs", _) => "shake",
                    ("body", true) => "roll",
                    ("head", true) | ("left" | "right", _) => "bow",
                    ("tail", _) => "sniff",
                    _ => "happy",
                },
                now,
            );
            return;
        }
        let name = match (zone, double) {
            ("tail", true) => "annoyed",
            ("tail", false) if self.tail.is_some_and(|t| now - t < 10000) => "idle_look",
            ("tail", false) => {
                self.tail = Some(now);
                "tail_annoyed"
            }
            ("head", true) => "jump",
            ("body", true) => "roll",
            ("legs", true) => "swat",
            ("left" | "right", true) => {
                self.direction = if zone == "left" { -1 } else { 1 };
                "walk"
            }
            ("left" | "right", false) => "idle_look",
            ("legs", false) => "idle_groom",
            _ => "happy",
        };
        self.play(name, now);
        if name == "walk" {
            self.until = now + 850;
        }
    }
    fn choose(&mut self, now: u64) {
        let mut sum = 0;
        let mut pick = "idle";
        let choices = if self.who.dog() { DOG_AUTO } else { AUTO };
        for &(name, mut weight, cooldown) in choices {
            if self.quiet
                && !matches!(
                    name,
                    "idle_blink" | "idle_look" | "sit" | "idle_groom" | "knead"
                )
            {
                continue;
            }
            if self.history.get(name).is_some_and(|t| now - t < cooldown) {
                continue;
            }
            if name == "walk" && self.lively {
                weight = 48;
            }
            sum += weight;
            if fastrand::u32(0..sum) < weight {
                pick = name;
            }
        }
        self.history.insert(pick, now);
        self.direction = if fastrand::bool() { 1 } else { -1 };
        self.play(pick, now);
    }
    // Cursor distance is measured in logical pixels from the centre of the pet.
    pub fn tick(&mut self, now: u64, distance: f64) -> f64 {
        if self.show != 0 {
            if now >= self.until {
                if self.show == self.routine().len() {
                    self.cancel(now);
                } else {
                    self.show += 1;
                    self.play(self.routine()[self.show - 1], now);
                }
            }
            return 0.0;
        }
        if self.approaching {
            return self.direction as f64 * if self.who.dog() { 190. } else { 150. };
        }
        if self.laser {
            if distance < if self.swats > 0 { 64. } else { 42. } {
                if self.swats < 2 && now >= self.next_swat {
                    self.play("swat", now);
                    self.next_swat = self.until + 1400;
                    self.swats += 1;
                } else if self.state != "idle" && now >= self.until {
                    self.play("idle", now);
                }
                return 0.0;
            }
            self.swats = 0;
            if distance < 210. && now >= self.next_pounce {
                self.play("pounce", now);
                self.next_pounce = now + 2600;
            }
            if self.state == "pounce" && now < self.until {
                return 360.;
            }
            if self.state != "run" {
                self.play("run", now);
            }
            return 230.;
        } else if self.state == "idle" {
            if self.pointer_only() {
                return 0.;
            }
            let active = self.lively && !self.quiet;
            if now - self.last_input >= if active { 600000 } else { 120000 } {
                self.play("sleep_enter", now);
            } else if now - self.start
                >= if active {
                    4000
                } else if self.who.dog() && !self.quiet {
                    6500
                } else {
                    10000
                }
            {
                self.choose(now);
            }
        } else if now >= self.until && !matches!(self.state, "sleep" | "drag" | "petting") {
            let next = match self.state {
                "jump" if self.reach.is_some() => "watch",
                "sleep_enter" => "sleep",
                "fall" => "land",
                "land" if self.who.dog() => "happy",
                "land" if fastrand::bool() => "jump",
                "petting_happy" if fastrand::bool() => "roll",
                "eat" => "happy",
                "deliver" => "happy",
                _ => "idle",
            };
            self.play(next, now);
        }
        let speed = match self.state {
            "run" => {
                if now >= self.next_turn {
                    self.direction *= -1;
                    self.next_turn = now + 700;
                }
                if self.who.dog() { 355. } else { 320. }
            }
            "walk" if self.who.dog() => 88.,
            "walk" => 56.,
            "crawl" => 18.,
            _ => 0.,
        };
        speed * self.direction as f64
    }
}

#[test]
fn mouse_runs_along_the_bottom_and_escapes() {
    for who in Companion::ALL {
        for (width, size, ms) in [(5., 192, 16), (12., 160, 33), (26., 128, 20)] {
            let mut s = Scene::new(who, false);
            let mut x = width - 0.5;
            let dt = ms as f64 / 1000.;
            s.toggle_mouse(0, x, width);
            assert!(!s.pointer_only());
            let (mut left, mut right, mut tags) = (false, false, 0);
            for now in (0..90000).step_by(ms) {
                s.hover(now, 0.3, -0.7, true, 0);
                s.typing(now);
                let room = if s.direction < 0 {
                    x - 0.5
                } else {
                    width - 0.5 - x
                };
                x += s.jump_step(now, room);
                let caught = s.caught.is_some();
                let ax = s.mouse.as_mut().unwrap().step(now, dt, width, caught);
                assert!((0.25..=width - 0.25).contains(&ax));
                left |= ax < width * 0.15;
                right |= ax > width * 0.85;
                if s.state != "jump" && (ax < 1. || ax > width - 1.) {
                    s.direction = if ax < 1. { -1 } else { 1 };
                }
                let (mx, my) = s.pursue(now, dt, ax - x, 0.25, size);
                assert_eq!(my, 0.);
                x = (x + mx).clamp(0.5, width - 0.5);
                if !caught && s.caught.is_some() {
                    tags += 1;
                    assert_eq!(s.state, "jump");
                    assert_eq!(s.mouse.as_ref().unwrap().frame(now, true), 7);
                }
                if tags >= 2 && left && right {
                    break;
                }
            }
            assert!(
                tags >= 2 && left && right,
                "{who:?} width {width} tags={tags}"
            );
            s.toggle_mouse(90000, x, width);
            assert!(s.mouse.is_none() && !s.chase && s.state == "idle");
            s.toggle_mouse(90001, x, width);
            s.start_chase(Lure::Fish, 90002);
            assert!(s.mouse.is_none() && s.lure == Some(Lure::Fish));
        }
    }
}

#[test]
fn catches_and_misses() {
    for who in Companion::ALL {
        for (lure, _) in Lure::ALL {
            let mut scene = Scene::new(who, false);
            scene.start_chase(lure, 0);
            let mut dx = if who.dog() { -4.0 } else { 4.0 };
            let mut dy = 1.4;
            let mut jumped = false;
            let mut reacted = false;
            for now in (0..8000).step_by(16) {
                dx -= scene.jump_step(now, 5.);
                let (mx, my) = scene.pursue(now, 0.016, dx, dy, 160);
                assert!(mx.hypot(my) < 0.05);
                dx -= mx;
                dy -= (my * 160.).round() / 160.;
                jumped |= scene.state == "jump";
                if scene.caught.is_some() && !matches!(scene.state, "jump" | "idle" | "happy") {
                    let expected = if lure.food() {
                        "eat"
                    } else if !who.dog() {
                        "swat"
                    } else if lure == Lure::Tennis {
                        "deliver"
                    } else {
                        "wag"
                    };
                    assert_eq!(scene.state, expected);
                    reacted = true;
                }
            }
            assert!(jumped && reacted, "{who:?} {lure:?}");
            assert!(scene.lure_pose(8000, dx, dy, 160).is_none());
            scene.pursue(8016, 0.016, dx + 2., dy, 160);
            assert!(scene.lure_pose(8016, dx + 2., dy, 160).is_some());
            scene.cancel(8020);
            assert!(!scene.chase && scene.lure.is_none());
        }
        let mut s = Scene::new(who, false);
        s.start_chase(Lure::Fish, 0);
        s.pursue(450, 0.016, 0.86, -0.65, 160);
        assert_eq!(s.state, "jump");
        for now in (466..1500).step_by(16) {
            s.pursue(now, 0.016, -2., -0.65, 160);
            assert!(s.caught.is_none());
        }
        assert_eq!(s.state, "run");
        s.start_chase(Lure::Fish, 1500);
        let mut dx = 0.;
        let mut dy = -0.7;
        for now in (1500..4000).step_by(16) {
            dx -= s.jump_step(now, 5.);
            let (mx, my) = s.pursue(now, 0.016, dx, dy, 160);
            assert_eq!(my, 0.);
            dx -= mx;
            dy -= my;
        }
        assert_eq!(s.state, "eat", "{who:?} overhead");
    }
}

#[test]
fn cursor_meets_the_rendered_paw() {
    // Positions from the clip, in fractions of the 200 px pet window.
    for who in Companion::ALL {
        let sheet = Sheet::load(200, who);
        for (start_x, py, drift, edge) in [
            (-0.31, -1.46, 0., 0),
            (0.59, -0.08, 0., 0),
            (0.16, -1.32, 0., 0),
            (-0.91, 0.14, 0., 0),
            (0., -0.6, 0., 0),
            (0.68, 0.34, 0., 0),
            (0.55, -0.85, 0.28, 0),
            (0.49, -0.7, 0., 1),
        ] {
            let mut s = Scene::new(who, false);
            let mut x = 0.;
            let mut contacts = 0;
            for now in (0..2000).step_by(16) {
                let px = start_x + drift * ((now as f64 - 420.) / 160.).clamp(0., 1.);
                s.hover(now, px - x, py, true, edge);
                x += s.jump_step(now, if edge == 0 { 4. } else { 0. });
                x += s.tick(now, 0.) * 0.016 / 160.;
                if s.state == "jump" && s.flight(now) == 0.5 {
                    let (rx, ry) = s.reach_offset(now, 200);
                    let mut u = (100. + 200. * (px - x)).round() as i32 - rx;
                    if s.flipped() {
                        u = 199 - u;
                    }
                    let v = (100. + 200. * py).round() as i32 - ry;
                    let name = s.frame(now);
                    assert!(
                        sheet.frames[name][(u as u32, v as u32)][3] > 100,
                        "{who:?} frame {name} cursor ({px},{py}) hit transparent pixel ({u},{v})"
                    );
                    let (ax, ay) = s.jump_paw();
                    assert!(
                        (px - x - ax - rx as f64 / 200.).hypot(py - ay - ry as f64 / 200.) < 0.02
                    );
                    contacts += 1;
                }
            }
            assert!(
                (3..=6).contains(&contacts),
                "{who:?} ({start_x},{py}) {contacts}"
            );
        }
    }
    let mut s = Scene::new(Companion::Maple, false);
    s.hover(0, 0.03, 0.11, true, 0);
    s.hover(260, 0.03, 0.11, true, 0);
    assert_eq!(s.state, "shake");
    s.hover(440, 0.59, -0.08, true, 0);
    assert_eq!(s.state, "jump");
}

#[test]
fn follows_pointer_across_two_landings() {
    for who in Companion::ALL {
        for right_edge in [0., 3.] {
            let mut s = Scene::new(who, false);
            let mut x = 0.;
            let mut landings = Vec::new();
            // Replay the two sides of the pointer movement in the screen recording.
            for now in (0..5400).step_by(16) {
                let (px, py) = if now < 1150 {
                    (-0.75, -0.74)
                } else {
                    (if right_edge == 0. { 0.49 } else { 0.75 }, -0.58)
                };
                s.hover(
                    now,
                    px - x,
                    py,
                    true,
                    if right_edge == 0. && px > 0. { 1 } else { 0 },
                );
                let step = s.jump_step(now, if s.direction > 0 { right_edge - x } else { 3. });
                if s.state == "jump" {
                    assert!(step * s.direction as f64 >= 0.);
                }
                x += step;
                let jumping = s.state == "jump";
                x += s.tick(now, 0.) * 0.016 / 160.;
                if jumping && s.state != "jump" {
                    assert_eq!(s.state, "watch");
                    assert_eq!(s.reach_offset(now, 160), (0, 0));
                    landings.push(x);
                }
            }
            assert_eq!(landings.len(), 2, "{who:?} {landings:?}");
            assert!(
                landings[0] < -0.5
                    && landings[1] >= right_edge.min(0.45)
                    && landings[1] <= right_edge,
                "{who:?} {landings:?}"
            );
            assert_eq!(s.state, "idle");
        }
    }
}

#[test]
fn nearby_cursor_and_actions() {
    for who in Companion::ALL {
        let mut s = Scene::new(who, false);
        s.hover(0, 0.7, 0., false, 0);
        s.hover(400, 0.7, 0., false, 0);
        s.quiet = true;
        s.hover(800, 0.7, 0., true, 0);
        s.hover(1200, 0.7, 0., true, 0);
        s.quiet = false;
        assert_eq!(s.state, "idle");
        let (paw_x, paw_y) = s.raised_paw();
        for (start, side) in [(1500, -1.), (5000, 1.)] {
            s.hover(start, side * 3., 0., true, 0);
            s.hover(start + 10, side * (paw_x + 0.02), paw_y, true, 0);
            s.hover(start + 250, side * (paw_x + 0.02), paw_y, true, 0);
            assert_eq!(s.state, "watch");
            let now = start + 260;
            s.hover(now, side * (paw_x + 0.02), paw_y, true, 0);
            assert_eq!(s.state, if who.dog() { "shake" } else { "swat" });
            assert_eq!(s.reach_offset(now, 160), (0, 0));
            assert_eq!(s.reach_offset(now + 400, 160).0.signum(), side as i32);
            assert_eq!(
                s.flipped(),
                (who.dog() || who == Companion::Mochi) == (side > 0.)
            );
            s.tick(s.until, 0.);
            assert_eq!(s.reach_offset(now + 1200, 160), (0, 0));
            s.hover(now + 2500, side * (paw_x + 0.02), paw_y, true, 0);
            assert_eq!(s.state, "idle");
        }
        s.hover(8000, 3., 0., true, 0);
        s.hover(8100, -0.6, -0.9, true, 0);
        s.hover(8350, -0.6, -0.9, true, 0);
        assert_eq!(s.state, "jump");
        assert_eq!(s.reach_offset(8350, 160), (0, 0));
        s.hover(8450, -0.85, -1., true, 0);
        let forward = s.jump_step(8720, 3.);
        let apex = s.reach_offset(8720, 160);
        assert!(
            forward < -0.34 && apex.0 == 0 && apex.1 <= -150,
            "{who:?} {apex:?}"
        );
        let rest = s.jump_step(s.until, 3.);
        assert!(rest < 0.);
        assert_eq!(s.reach_offset(s.until, 160), (0, 0));
        s.tick(s.until, 0.);
        assert_eq!(s.state, "watch");
        s.hover(11000, -0.85 - forward - rest, -1., true, 0);
        s.tick(s.until, 0.);
        assert_eq!(s.state, "idle");
        for (i, &(_, state)) in who.actions().iter().enumerate() {
            let now = 12000 + i as u64 * 10000;
            s.action(i, now);
            if state == "laser" {
                assert!(!who.dog() && s.laser && s.chase);
                s.action(i, now + 500);
                assert!(!s.laser && !s.chase);
            } else {
                assert_eq!(s.state, state);
                if state == "run" {
                    assert!(s.tick(now, 0.) * s.tick(now + 700, 0.) < 0.);
                }
                s.tick(s.until, 0.);
                assert_eq!(s.state, "idle");
            }
        }
    }
}

#[test]
fn check_companions() {
    for who in Companion::ALL.into_iter().skip(1) {
        let sheet = Sheet::load(160, who);
        let mut s = Scene::new(who, false);
        assert_eq!(
            sheet.frames.len(),
            if who == Companion::Tom { 32 } else { 24 }
        );
        if who == Companion::Tom {
            // The pointer lands on the white glove, including during low catches.
            for (name, (x, y)) in [
                ("3", s.raised_paw()),
                ("18", s.paw_for_height(-1.)),
                ("19", s.paw_for_height(0.)),
            ] {
                let dx = if name == "3" { x } else { -x };
                let u = (80. + dx * 160.).round() as u32;
                let v = (80. + y * 160.).round() as u32;
                assert!(
                    sheet.frames[name][(u, v)].0.iter().all(|&c| c > 212),
                    "Tom {name} glove at {u},{v}"
                );
            }
        }
        let mut used = std::collections::HashSet::new();
        for a in s.pet.states.values() {
            for name in &a.frames {
                let pixels = &sheet.frames[name];
                // The painted fur can be slightly translucent, including the body.
                let body = pixels.pixels().filter(|p| p[3] > 210).count();
                let min_body = if matches!(name.as_str(), "17" | "18") {
                    4400
                } else {
                    5000
                };
                assert!(
                    (min_body..12000).contains(&body),
                    "{who:?} frame {name}: {body}"
                );
                assert!(
                    (0..pixels.height())
                        .all(|y| pixels[(0, y)][3] == 0 && pixels[(pixels.width() - 1, y)][3] == 0)
                );
                assert!(
                    pixels
                        .pixels()
                        .all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3])
                );
                used.insert(name);
            }
        }
        assert_eq!(used.len(), sheet.frames.len());
        s.perform(0);
        for &name in s.routine() {
            assert_eq!(s.state, name);
            s.tick(s.until, 0.);
        }
        assert_eq!(s.state, "idle");
        s.tap("legs", 50000);
        s.tap("legs", 50100);
        assert_eq!(s.state, if who.dog() { "shake" } else { "swat" });
        s.cancel(51000);
        s.chase = true;
        s.hover(51000, 4., 0., true, 0);
        s.hover(51100, 4., 0., true, 0);
        assert!(s.tick(51100, 0.) > 0.);
        assert_eq!(s.state, "walk");
        s.cancel(51500);
        if who.dog() {
            for home in [-790., 350.] {
                s.fetch(52000, home, -800., 400., 1.);
                let (start, ball) = s.fetch_step(52000);
                assert_eq!(start, home);
                assert!(ball.is_some());
                s.typing(52100);
                assert_eq!(s.state, "retrieve");
                let (goal, ball) = s.fetch_step(54000);
                assert!((-800. ..=400.).contains(&goal) && goal != home && ball.is_none());
                assert_eq!(s.state, "carry");
                assert_eq!(s.fetch_step(56000).0, home);
                assert_eq!(s.state, "deliver");
                s.tick(s.until, 0.);
                assert_eq!(s.state, "happy");
            }
        }
    }
}

#[test]
fn check_mochi() {
    let mut s = Scene::new(Companion::Mochi, false);
    let sheet = Sheet::load(160, Companion::Mochi);
    assert_eq!(s.pet.states.len(), 29);
    assert_eq!(sheet.frames.len(), 133);
    for a in s.pet.states.values() {
        for name in &a.frames {
            let pixels = &sheet.frames[name];
            assert!(pixels.pixels().any(|p| p[3] > 128));
            assert!(
                pixels
                    .pixels()
                    .all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3])
            );
        }
    }
    assert_eq!(s.zone(256., 100.), "head");
    assert_eq!(s.zone(106., 408.), "tail");
    s.typing(5);
    s.typing(605);
    s.tick(1304, 0.);
    assert_eq!(s.state, "type");
    s.tick(1305, 0.);
    assert_eq!(s.state, "idle");
    s.tick(120605, 0.);
    assert_eq!(s.state, "sleep_enter");
    s.tick(121205, 0.);
    assert_eq!(s.state, "sleep");
    s.tap("head", 121300);
    s.tap("head", 121510);
    assert_eq!(s.state, "jump");
    s.perform(122000);
    for &name in SHOW {
        assert_eq!(s.state, name);
        s.tick(s.until, 0.);
    }
    assert_eq!(s.show, 0);
    s.chase = true;
    s.laser = true;
    assert_eq!(s.tick(190000, 250.), 230.);
    assert_eq!(s.tick(190100, 150.), 360.);
    assert_eq!(s.state, "pounce");
    s.tick(190700, 15.);
    assert_eq!(s.state, "swat");
    assert_eq!(s.tick(190800, 50.), 0.);
    assert_eq!(s.tick(190900, 65.), 230.);
    assert_eq!(s.tick(192700, 150.), 360.);
}
