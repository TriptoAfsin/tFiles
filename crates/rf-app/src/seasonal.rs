//! The New Year's decorations: frost in the corners of the search fields.
//!
//! WHAT IT COSTS. Nothing moves: it is drawn in the frames the views draw anyway, from numbers that depend only on the shape it
//! sits on, so no frame is asked for and no timer runs.
//!
//! WHEN. Settings > General > Seasonal > "New Year's decorations" (`seasonal_decor`, off by default and offered by a notice strip), and only while [`SEASON`] holds today. The season
//! is a flag in the code: an update sets it for the next season, and its
//! last day ends it by itself in a copy that is never updated.

use gpui_kit::*;

use crate::settings::Settings;

/// A season of decorations: its first and its last day (year, month, day), both included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Season {
    pub first: (i32, u32, u32),
    pub last: (i32, u32, u32),
}

impl Season {
    /// Whether `date` is one of the season's days.
    pub fn holds(&self, date: chrono::NaiveDate) -> bool {
        let day = |(y, m, d): (i32, u32, u32)| chrono::NaiveDate::from_ymd_opt(y, m, d);
        matches!((day(self.first), day(self.last)), (Some(a), Some(b)) if a <= date && date <= b)
    }
}

/// THE FLAG: the season an update turned on, or `None`. Set it for the next one in the update that should bring it.
pub const SEASON: Option<Season> = Some(Season { first: (2026, 12, 10), last: (2027, 1, 7) });

/// The season that holds today, if any.
pub fn season_now() -> Option<Season> {
    SEASON.filter(|s| s.holds(chrono::Local::now().date_naive()))
}

/// Whether the decorations are drawn now: the switch is on and a season holds today.
pub fn on(cx: &App) -> bool {
    cx.try_global::<Settings>().is_some_and(|s| s.seasonal_decor) && season_now().is_some()
}

fn fill(points: &[Point<Pixels>]) -> Option<Path<Pixels>> {
    let mut b = PathBuilder::fill();
    b.add_polygon(points, true);
    b.build().ok()
}

// ------------------------------------------------------------------------------------------------ ice on the search fields

/// Frost on a search field, as rime sits on a cold pane (crystals and cracks were tried first and read as damage): a pale icy sheet from each
/// end and a fine grain of frost over it, dense at the ends and thinning out towards the middle. No lines. Put it as a child of the
/// field (which must be `relative()`); it takes no clicks. `radius`: the field's corner radius.
pub fn frost(radius: f32, dark: bool) -> AnyElement {
    frost_corners(radius, radius, dark)
}

/// [`frost`] with one radius for the top corners and another for the bottom ones, as HyperSearch's band needs.
pub fn frost_corners(top: f32, bottom: f32, dark: bool) -> AnyElement {
    let ice = if dark { hsla(198. / 360., 0.45, 0.86, 0.18) } else { hsla(200. / 360., 0.55, 0.97, 0.75) };
    let sheet = |angle: f32| {
        div()
            .absolute()
            .inset_0()
            .rounded_t(px(top))
            .rounded_b(px(bottom))
            .bg(linear_gradient(angle, linear_color_stop(ice, 0.0), linear_color_stop(ice.opacity(0.0), 0.36)))
    };
    let grain = if dark { hsla(195. / 360., 0.40, 0.95, 1.0) } else { hsla(204. / 360., 0.35, 0.62, 1.0) };
    let strength = if dark { 0.60 } else { 0.50 };
    div()
        .absolute()
        .inset_0()
        .child(sheet(90.))
        .child(sheet(270.))
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
                    for (x, y, r, a) in grains(w, h, top, bottom) {
                        let mut pts = Vec::with_capacity(6);
                        for k in 0..6 {
                            let t = (k as f32 * 60.0).to_radians();
                            pts.push(point(px(ox + x + t.cos() * r), px(oy + y + t.sin() * r)));
                        }
                        if let Some(path) = fill(&pts) {
                            window.paint_path(path, grain.opacity(strength * a));
                        }
                    }
                },
            )
            .absolute()
            .inset_0(),
        )
        .into_any_element()
}

/// The frost's grains: place (px in the field), radius (px) and strength (0 to 1), the same for the same field every time. Each end
/// gets a patch about two and a half heights deep, densest at the end; grains that would fall outside the rounded corners (`top`
/// and `bottom` their radii) are left out.
pub fn grains(w: f32, h: f32, top: f32, bottom: f32) -> Vec<(f32, f32, f32, f32)> {
    if w < 8.0 || h < 8.0 {
        return Vec::new();
    }
    // a small fixed sequence of numbers between 0 and 1 (no randomness: the frost must not shimmer from frame to frame)
    let mut seed: u32 = 0x9E37_79B9;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed % 10_000) as f32 / 10_000.0
    };
    let depth = (2.5 * h).min(w * 0.45);
    let mut out = Vec::new();
    for end in 0..2 {
        for _ in 0..70 {
            // denser at the end: the distance from it is a random number to a power
            let d = next().powf(2.2) * depth;
            let y = 1.5 + next() * (h - 3.0);
            let x = if end == 0 { d + 1.0 } else { w - d - 1.0 };
            if !in_field(x, y, w, h, top, bottom) {
                continue;
            }
            let fade = 1.0 - d / depth;
            let size = 0.35 + next() * 0.75;
            out.push((x, y, size, fade * (0.35 + 0.65 * next())));
        }
    }
    out
}

/// Whether (`x`, `y`) lies inside a `w` x `h` field with corner radii `top` and `bottom`, a pixel in from the edge.
fn in_field(x: f32, y: f32, w: f32, h: f32, top: f32, bottom: f32) -> bool {
    // the radius never passes half of either side: on a field narrower than two radii `clamp(r, w - r)` has min > max and
    // panics (issue 2306: the shell host died at once with min = 12.8, max = 12.307693 on a thin Dock)
    let r = if y < h / 2.0 { top } else { bottom }.min(h / 2.0).min(w / 2.0);
    let cx_ = x.clamp(r, w - r);
    let cy_ = y.clamp(r, h - r);
    (x - cx_).powi(2) + (y - cy_).powi(2) <= (r - 1.0).max(0.0).powi(2) + 0.01 || (x >= r && x <= w - r && y >= 1.0 && y <= h - 1.0)
}

#[cfg(test)]
mod tests {
    use super::Season;

    #[test]
    fn a_field_narrower_than_two_radii_does_not_panic() {
        // issue 2306: radius 12.8 on a field 25.107693 wide
        assert!(super::in_field(12.0, 5.0, 25.107693, 40.0, 12.8, 12.8));
        let _ = super::in_field(1.0, 1.0, 3.0, 3.0, 12.8, 12.8);
    }

    #[test]
    fn a_season_holds_from_its_first_day_to_its_last() {
        let s = Season { first: (2026, 12, 10), last: (2027, 1, 7) };
        let d = |y, m, d| chrono::NaiveDate::from_ymd_opt(y, m, d).unwrap();
        assert!(!s.holds(d(2026, 12, 9)));
        assert!(s.holds(d(2026, 12, 10)));
        assert!(s.holds(d(2026, 12, 31)));
        assert!(s.holds(d(2027, 1, 7)));
        assert!(!s.holds(d(2027, 1, 8)));
        // a copy that is never updated: next winter stays plain until an update sets the next season
        assert!(!s.holds(d(2027, 12, 20)));
        assert!(!Season { first: (2026, 2, 30), last: (2027, 1, 7) }.holds(d(2026, 12, 20)), "a day that does not exist holds nothing");
    }

    #[test]
    fn the_frost_stays_in_the_field_is_dense_at_the_ends_and_is_the_same_every_time() {
        let (w, h) = (240.0, 32.0);
        let g = super::grains(w, h, 16.0, 16.0);
        assert_eq!(g, super::grains(w, h, 16.0, 16.0), "no shimmer from frame to frame");
        assert!(g.len() > 60);
        let middle = g.iter().filter(|p| p.0 > w * 0.4 && p.0 < w * 0.6).count();
        assert_eq!(middle, 0, "the middle stays clear");
        for (x, y, r, a) in g {
            assert!(x >= 0.0 && x <= w && y >= 0.0 && y <= h && r > 0.0 && (0.0..=1.0).contains(&a));
        }
        assert!(super::grains(4.0, 32.0, 8.0, 8.0).is_empty());
    }

    #[test]
    fn the_frost_keeps_to_corners_rounded_at_the_top_only() {
        // HyperSearch's band: 60 px high, its window's 8 px rounding above, straight below
        let (w, h) = (640.0, 60.0);
        assert!(!super::in_field(1.5, 1.5, w, h, 8.0, 0.0), "outside the rounded top left corner");
        assert!(!super::in_field(w - 1.5, 1.5, w, h, 8.0, 0.0), "outside the rounded top right corner");
        assert!(super::in_field(1.5, h - 1.5, w, h, 8.0, 0.0), "a square bottom corner is frosted to its end");
        assert!(super::in_field(w - 1.5, h - 1.5, w, h, 8.0, 0.0));
        assert!(!super::in_field(1.5, h - 1.5, w, h, 8.0, 8.0), "where it is rounded it is not");
        for (x, y, _, _) in super::grains(w, h, 8.0, 0.0) {
            assert!(super::in_field(x, y, w, h, 8.0, 0.0), "({x}, {y})");
        }
    }

}
