//! Color data from shadcn/ui, commit c1ead5c92572ce6e95dc7bb3221feaf2b3aa59a7.
//! See the third-party notices in assets.

pub(crate) type Colors = &'static [(&'static str, [f32; 4])];
type Palette = (&'static str, Colors, Colors);

mod amber;
mod blue;
mod cyan;
mod emerald;
mod fuchsia;
mod green;
mod indigo;
mod lime;
mod mauve;
mod mist;
mod neutral;
mod olive;
mod orange;
mod pink;
mod purple;
mod red;
mod rose;
mod sky;
mod stone;
mod taupe;
mod teal;
mod violet;
mod yellow;
mod zinc;

pub(crate) const PALETTES: &[Palette] = &[
    neutral::COLORS,
    stone::COLORS,
    zinc::COLORS,
    mauve::COLORS,
    olive::COLORS,
    mist::COLORS,
    taupe::COLORS,
    amber::COLORS,
    blue::COLORS,
    cyan::COLORS,
    emerald::COLORS,
    fuchsia::COLORS,
    green::COLORS,
    indigo::COLORS,
    lime::COLORS,
    orange::COLORS,
    pink::COLORS,
    purple::COLORS,
    red::COLORS,
    rose::COLORS,
    sky::COLORS,
    teal::COLORS,
    violet::COLORS,
    yellow::COLORS,
];
