use crate::anatomy::*;
use crate::den::{Den, Kind};
use crate::glide::{Glide, Medium};
use crate::moves::*;
use crate::raster::Glyph;
use crate::rig::Eyes;
use crate::swim::{Arm, Stroke, Swim};
use glam::{Vec3, vec3};
use std::f32::consts::{PI, TAU};

mod axolotl;
mod bear;
mod birb;
mod bunny;
mod capybara;
mod cat;
mod chicken;
mod clownfish;
mod cow;
mod dolphin;
mod donkey;
mod dragon;
mod duck;
mod eel;
mod ferret;
mod fox;
mod frog;
mod gecko;
mod goat;
mod goldfish;
pub(crate) mod hedgehog;
mod horse;
mod jellyfish;
mod leopard_cat;
mod manatee;
mod manta;
mod monkey;
mod mouse;
mod octopus;
mod orangutan;
mod orca;
mod panda;
mod parrot;
mod penguin;
mod pig;
mod puffer;
mod rat;
mod sea;
mod seahorse;
mod seal;
mod sealion;
mod seaotter;
mod shark;
mod sheep;
mod shiba;
mod squid;
mod stoat;
mod tang;
mod tortoise;
mod turtle;
mod whaleshark;
mod wolf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Species {  
    Cat,
     #[default]
    LeopardCat,
    Shiba,
    Fox,
    Bunny,
    Panda,
    Capybara,
    Axolotl,
    Frog,
    Duck,
    Penguin,
    Wolf,
    Stoat,
    Ferret,
    Mouse,
    Rat,
    Hedgehog,
    Birb,
    Parrot,
    Gecko,
    Dragon,
    Tortoise,
    Cow,
    Pig,
    Sheep,
    Goat,
    Horse,
    Donkey,
    Chicken,
    Orangutan,
    Monkey,
    Bear,
    WhaleShark,
    Shark,
    Dolphin,
    Orca,
    Manta,
    Manatee,
    Seal,
    SeaLion,
    SeaOtter,
    Turtle,
    Octopus,
    Squid,
    Jellyfish,
    Seahorse,
    Eel,
    Clownfish,
    Tang,
    Goldfish,
    Puffer,
}

impl Species {
    pub const ALL: [Species; 51] = [
        Species::Cat,
        Species::LeopardCat,
        Species::Shiba,
        Species::Fox,
        Species::Bunny,
        Species::Panda,
        Species::Capybara,
        Species::Axolotl,
        Species::Frog,
        Species::Duck,
        Species::Penguin,
        Species::Wolf,
        Species::Stoat,
        Species::Ferret,
        Species::Mouse,
        Species::Rat,
        Species::Hedgehog,
        Species::Birb,
        Species::Parrot,
        Species::Gecko,
        Species::Dragon,
        Species::Tortoise,
        Species::Cow,
        Species::Pig,
        Species::Sheep,
        Species::Goat,
        Species::Horse,
        Species::Donkey,
        Species::Chicken,
        Species::Orangutan,
        Species::Monkey,
        Species::Bear,
        Species::WhaleShark,
        Species::Shark,
        Species::Dolphin,
        Species::Orca,
        Species::Manta,
        Species::Manatee,
        Species::Seal,
        Species::SeaLion,
        Species::SeaOtter,
        Species::Turtle,
        Species::Octopus,
        Species::Squid,
        Species::Jellyfish,
        Species::Seahorse,
        Species::Eel,
        Species::Clownfish,
        Species::Tang,
        Species::Goldfish,
        Species::Puffer,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Species::Cat => "cat",
            Species::LeopardCat => "leopard_cat",
            Species::Shiba => "shiba",
            Species::Fox => "fox",
            Species::Bunny => "bunny",
            Species::Panda => "panda",
            Species::Capybara => "capybara",
            Species::Axolotl => "axolotl",
            Species::Frog => "frog",
            Species::Duck => "duck",
            Species::Penguin => "penguin",
            Species::Wolf => "wolf",
            Species::Stoat => "stoat",
            Species::Ferret => "ferret",
            Species::Mouse => "mouse",
            Species::Rat => "rat",
            Species::Hedgehog => "hedgehog",
            Species::Birb => "birb",
            Species::Parrot => "parrot",
            Species::Gecko => "gecko",
            Species::Dragon => "dragon",
            Species::Tortoise => "tortoise",
            Species::Cow => "cow",
            Species::Pig => "pig",
            Species::Sheep => "sheep",
            Species::Goat => "goat",
            Species::Horse => "horse",
            Species::Donkey => "donkey",
            Species::Chicken => "chicken",
            Species::Orangutan => "orangutan",
            Species::Monkey => "monkey",
            Species::Bear => "bear",
            Species::WhaleShark => "whaleshark",
            Species::Shark => "shark",
            Species::Dolphin => "dolphin",
            Species::Orca => "orca",
            Species::Manta => "manta",
            Species::Manatee => "manatee",
            Species::Seal => "seal",
            Species::SeaLion => "sealion",
            Species::SeaOtter => "seaotter",
            Species::Turtle => "turtle",
            Species::Octopus => "octopus",
            Species::Squid => "squid",
            Species::Jellyfish => "jellyfish",
            Species::Seahorse => "seahorse",
            Species::Eel => "eel",
            Species::Clownfish => "clownfish",
            Species::Tang => "tang",
            Species::Goldfish => "goldfish",
            Species::Puffer => "puffer",
        }
    }

    pub fn from_id(id: &str) -> Option<Species> {
        Species::ALL.into_iter().find(|s| s.id().eq_ignore_ascii_case(id.trim()))
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn blueprint(self) -> Blueprint {
        match self {
            Species::Cat => cat::blueprint(),
            Species::LeopardCat => leopard_cat::blueprint(),
            Species::Shiba => shiba::blueprint(),
            Species::Fox => fox::blueprint(),
            Species::Bunny => bunny::blueprint(),
            Species::Panda => panda::blueprint(),
            Species::Capybara => capybara::blueprint(),
            Species::Axolotl => axolotl::blueprint(),
            Species::Frog => frog::blueprint(),
            Species::Duck => duck::blueprint(),
            Species::Penguin => penguin::blueprint(),
            Species::Wolf => wolf::blueprint(),
            Species::Stoat => stoat::blueprint(),
            Species::Ferret => ferret::blueprint(),
            Species::Mouse => mouse::blueprint(),
            Species::Rat => rat::blueprint(),
            Species::Hedgehog => hedgehog::blueprint(),
            Species::Birb => birb::blueprint(),
            Species::Parrot => parrot::blueprint(),
            Species::Gecko => gecko::blueprint(),
            Species::Dragon => dragon::blueprint(),
            Species::Tortoise => tortoise::blueprint(),
            Species::Cow => cow::blueprint(),
            Species::Pig => pig::blueprint(),
            Species::Sheep => sheep::blueprint(),
            Species::Goat => goat::blueprint(),
            Species::Horse => horse::blueprint(),
            Species::Donkey => donkey::blueprint(),
            Species::Chicken => chicken::blueprint(),
            Species::Orangutan => orangutan::blueprint(),
            Species::Monkey => monkey::blueprint(),
            Species::Bear => bear::blueprint(),
            Species::WhaleShark => whaleshark::blueprint(),
            Species::Shark => shark::blueprint(),
            Species::Dolphin => dolphin::blueprint(),
            Species::Orca => orca::blueprint(),
            Species::Manta => manta::blueprint(),
            Species::Manatee => manatee::blueprint(),
            Species::Seal => seal::blueprint(),
            Species::SeaLion => sealion::blueprint(),
            Species::SeaOtter => seaotter::blueprint(),
            Species::Turtle => turtle::blueprint(),
            Species::Octopus => octopus::blueprint(),
            Species::Squid => squid::blueprint(),
            Species::Jellyfish => jellyfish::blueprint(),
            Species::Seahorse => seahorse::blueprint(),
            Species::Eel => eel::blueprint(),
            Species::Clownfish => clownfish::blueprint(),
            Species::Tang => tang::blueprint(),
            Species::Goldfish => goldfish::blueprint(),
            Species::Puffer => puffer::blueprint(),
        }
    }
}

impl Species {
    pub fn is_bird(self) -> bool {
        matches!(self, Species::Duck | Species::Penguin | Species::Birb | Species::Parrot | Species::Chicken)
    }

    pub fn is_winged(self) -> bool {
        self.is_bird() || self.swim().is_some()
    }

    pub fn walkers() -> impl Iterator<Item = Species> {
        Species::ALL.into_iter().filter(|s| s.swim().is_none())
    }

    pub fn swim(self) -> Option<Swim> {
        match self {
            Species::WhaleShark => Some(whaleshark::SWIM),
            Species::Shark => Some(shark::SWIM),
            Species::Dolphin => Some(dolphin::SWIM),
            Species::Orca => Some(orca::SWIM),
            Species::Manta => Some(manta::SWIM),
            Species::Manatee => Some(manatee::SWIM),
            Species::Seal => Some(seal::SWIM),
            Species::SeaLion => Some(sealion::SWIM),
            Species::SeaOtter => Some(seaotter::SWIM),
            Species::Turtle => Some(turtle::SWIM),
            Species::Octopus => Some(octopus::SWIM),
            Species::Squid => Some(squid::SWIM),
            Species::Jellyfish => Some(jellyfish::SWIM),
            Species::Seahorse => Some(seahorse::SWIM),
            Species::Eel => Some(eel::SWIM),
            Species::Clownfish => Some(clownfish::SWIM),
            Species::Tang => Some(tang::SWIM),
            Species::Goldfish => Some(goldfish::SWIM),
            Species::Puffer => Some(puffer::SWIM),
            _ => None,
        }
    }

    pub fn glide(self) -> Option<Glide> {
        let robin = Glide {
            medium: Medium::Air,
            speed: 4.4,
            push: 10.5,
            turn: 6.5,
            height: 0.55,
            beat: 6.0,
            prone: 0.22,
            from: 1.9,
            stop: 1.15,
        };
        match self {
            Species::Birb => Some(robin),
            Species::Parrot => Some(Glide { speed: 4.8, beat: 5.5, prone: 0.80, height: 0.62, ..robin }),
            Species::Duck => Some(Glide {
                speed: 4.2,
                push: 8.5,
                beat: 5.6,
                prone: 0.12,
                height: 0.45,
                from: 2.6,
                ..robin
            }),
            Species::Chicken => Some(Glide {
                speed: 3.6,
                push: 8.0,
                beat: 6.5,
                prone: 0.10,
                height: 0.26,
                from: 3.4,
                ..robin
            }),
            Species::Penguin => Some(Glide {
                medium: Medium::Belly,
                speed: 4.0,
                push: 7.5,
                turn: 4.5,
                height: 0.16,
                beat: 2.4,
                prone: 1.52,
                from: 2.0,
                stop: 1.2,
            }),
            _ => None,
        }
    }

    pub fn habits(self) -> &'static Habits {
        match self {
            Species::Cat => &cat::HABITS,
            Species::LeopardCat => &leopard_cat::HABITS,
            Species::Shiba => &shiba::HABITS,
            Species::Fox => &fox::HABITS,
            Species::Bunny => &bunny::HABITS,
            Species::Panda => &panda::HABITS,
            Species::Capybara => &capybara::HABITS,
            Species::Axolotl => &axolotl::HABITS,
            Species::Frog => &frog::HABITS,
            Species::Duck => &duck::HABITS,
            Species::Penguin => &penguin::HABITS,
            Species::Wolf => &wolf::HABITS,
            Species::Stoat => &stoat::HABITS,
            Species::Ferret => &ferret::HABITS,
            Species::Mouse => &mouse::HABITS,
            Species::Rat => &rat::HABITS,
            Species::Hedgehog => &hedgehog::HABITS,
            Species::Birb => &birb::HABITS,
            Species::Parrot => &parrot::HABITS,
            Species::Gecko => &gecko::HABITS,
            Species::Dragon => &dragon::HABITS,
            Species::Tortoise => &tortoise::HABITS,
            Species::Cow => &cow::HABITS,
            Species::Pig => &pig::HABITS,
            Species::Sheep => &sheep::HABITS,
            Species::Goat => &goat::HABITS,
            Species::Horse => &horse::HABITS,
            Species::Donkey => &donkey::HABITS,
            Species::Chicken => &chicken::HABITS,
            Species::Orangutan => &orangutan::HABITS,
            Species::Monkey => &monkey::HABITS,
            Species::Bear => &bear::HABITS,
            Species::WhaleShark => &whaleshark::HABITS,
            Species::Shark => &shark::HABITS,
            Species::Dolphin => &dolphin::HABITS,
            Species::Orca => &orca::HABITS,
            Species::Manta => &manta::HABITS,
            Species::Manatee => &manatee::HABITS,
            Species::Seal => &seal::HABITS,
            Species::SeaLion => &sealion::HABITS,
            Species::SeaOtter => &seaotter::HABITS,
            Species::Turtle => &turtle::HABITS,
            Species::Octopus => &octopus::HABITS,
            Species::Squid => &squid::HABITS,
            Species::Jellyfish => &jellyfish::HABITS,
            Species::Seahorse => &seahorse::HABITS,
            Species::Eel => &eel::HABITS,
            Species::Clownfish => &clownfish::HABITS,
            Species::Tang => &tang::HABITS,
            Species::Goldfish => &goldfish::HABITS,
            Species::Puffer => &puffer::HABITS,
        }
    }
}

const BACK: Vec3 = vec3(-1.0, 0.0, 0.0);
const AHEAD: Vec3 = vec3(1.0, 0.0, 0.0);

fn both(parts: &mut Vec<Part>, bones: [usize; 2], make: impl Fn(usize, f32) -> Part) {
    parts.push(make(bones[0], 1.0));
    parts.push(make(bones[1], -1.0));
}

fn pointed_ears(parts: &mut Vec<Part>, base: Vec3, tip: Vec3, [wide, sharp]: [f32; 2]) {
    both(parts, [EAR_L, EAR_R], |bone, s| {
        let ends = [mirror(base, s), mirror(tip, s)];
        fin(bone, ends, [wide, sharp], vec3(1.0, 0.35 * s, 0.1), 0.5, Paint::Fur, 0.045)
    });
}

fn cheeks(parts: &mut Vec<Part>, at: Vec3, r: Vec3, paint: Paint) {
    both(parts, [HEAD, HEAD], |bone, s| ball(bone, mirror(at, s), r, paint, 0.05));
}

fn hooves(parts: &mut [Part]) {
    let hoof = |bone: usize| bone >= LIMBS && (bone - LIMBS) % LIMB_BONES == TOES;
    parts.iter_mut().filter(|p| hoof(p.bone)).for_each(|p| p.paint = Paint::Dark);
}

fn side_ears(parts: &mut Vec<Part>, base: Vec3, tip: Vec3, [wide, sharp]: [f32; 2]) {
    both(parts, [EAR_L, EAR_R], |bone, s| {
        let ends = [mirror(base, s), mirror(tip, s)];
        fin(bone, ends, [wide, sharp], vec3(1.0, 0.25 * s, 0.35), 0.5, Paint::Fur, 0.03)
    });
}

fn mane(parts: &mut Vec<Part>, bone: usize, along: &[(Vec3, f32)], paint: Paint) {
    for (at, r) in along {
        parts.push(ball(bone, *at, vec3(*r, *r * 0.72, *r), paint, 0.022));
    }
}

const fn coat(name: &'static str, tones: [u32; 4], pattern: Pattern) -> Coat {
    let [fur, light, dark, accent] = tones;
    Coat { name, fur, light, dark, accent, pattern }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_round_trip() {
        for s in Species::ALL {
            assert_eq!(Species::from_id(s.id()), Some(s));
            assert_eq!(Species::ALL[s.index()], s);
        }
    }

    #[test]
    fn every_animal_has_a_choice_of_coats() {
        for s in Species::ALL {
            assert!(s.blueprint().coats.len() >= 2, "{}", s.id());
        }
    }
}
