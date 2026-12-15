//! The colours of the snip's toolbar and notice: dark text on light glass, light text on dark glass, and the accent of the app's own
//! theme. (What is left of the old Dock's look: the snip is the only one that still draws with it.)

use gpui_kit::{Hsla, rgb};

use crate::theme::Palette as ThemePalette;

/// A colour and how opaque it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
    pub rgb: u32,
    pub alpha: f32,
}

impl Tint {
    pub const fn new(rgb: u32, alpha: f32) -> Tint {
        Tint { rgb, alpha }
    }

    pub fn hsla(self) -> Hsla {
        let mut h: Hsla = rgb(self.rgb).into();
        h.a = self.alpha;
        h
    }
}

/// The dark look (light text on dark glass) or the light one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// `0.0` is the dark look, `1.0` the light one.
    pub mix: f32,
}

impl Palette {
    fn dark(self) -> bool {
        self.mix < 0.5
    }

    fn pick(self, dark: Tint, light: Tint) -> Tint {
        if self.dark() { dark } else { light }
    }

    pub fn text(self) -> Tint {
        self.pick(Tint::new(0xFFFFFF, 0.94), Tint::new(0x1A1A1A, 0.92))
    }

    pub fn text_secondary(self) -> Tint {
        self.pick(Tint::new(0xFFFFFF, 0.70), Tint::new(0x000000, 0.62))
    }

    pub fn field_fill(self) -> Tint {
        self.pick(Tint::new(0xFFFFFF, 0.10), Tint::new(0x000000, 0.07))
    }

    pub fn hover_fill(self) -> Tint {
        self.pick(Tint::new(0xFFFFFF, 0.10), Tint::new(0x000000, 0.08))
    }

    pub fn pressed_fill(self) -> Tint {
        self.pick(Tint::new(0xFFFFFF, 0.16), Tint::new(0x000000, 0.13))
    }

    pub fn separator(self) -> Tint {
        self.pick(Tint::new(0xFFFFFF, 0.22), Tint::new(0x000000, 0.20))
    }
}

/// The colours of one frame.
pub struct Look {
    pub pal: Palette,
    pub accent: Hsla,
    /// The glyph or text on a surface filled with the accent: dark on a light accent, white on a deep one.
    pub on_accent: Hsla,
}

impl Look {
    /// The app's own palette supplies the accent (lifted on dark, as everywhere in the app) and the colour that goes on it.
    pub fn of(pal: Palette) -> Look {
        let theme = if pal.dark() { ThemePalette::dark() } else { ThemePalette::light() };
        Look { pal, accent: theme.accent, on_accent: theme.accent_text }
    }
}
