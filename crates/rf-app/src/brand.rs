//! rustyfiles' own look outside the interface: the wordmark (the logo beside the name, as outlines, from
//! `assets/rustyfiles-wordmark.svg`, made by `tools/make_wordmark.py`), shown at the top of the About page.

use std::sync::Arc;

use gpui_kit::RenderImage;

/// The wordmark's SVG (tFiles): lime for "t", ink `#f2f0ec` for "Files" and the logo's own colours.
pub const WORDMARK: &str = include_str!("../assets/rustyfiles-wordmark.svg");

/// The small app mark SVG (used where a compact rustyfiles badge is needed, e.g. HyperSearch: issue 2295).
pub const SMALL_LOGO: &str = include_str!("../assets/rustyfiles-small.svg");

/// The ink the wordmark is made with (for a dark background).
pub const WORDMARK_INK: &str = "#f2f0ec";

/// The wordmark's width over its height.
pub fn wordmark_aspect() -> f32 {
    view_box(WORDMARK).map(|(w, h)| w / h).unwrap_or(3.57)
}

fn view_box(svg: &str) -> Option<(f32, f32)> {
    let start = svg.find("viewBox=\"")? + 9;
    let end = start + svg[start..].find('"')?;
    let v: Vec<f32> = svg[start..end].split_whitespace().filter_map(|s| s.parse().ok()).collect();
    (v.len() == 4).then(|| (v[2], v[3]))
}

fn render_svg_image(svg: &str, height_px: u32) -> Option<Arc<RenderImage>> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(svg.as_bytes(), &usvg::Options::default()).ok()?;
    let size = tree.size();
    let scale = height_px.max(1) as f32 / size.height();
    let width = (size.width() * scale).ceil() as u32;
    let mut pix = tiny_skia::Pixmap::new(width.max(1), height_px.max(1))?;
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pix.as_mut());
    let mut data = pix.take();
    for px in data.chunks_exact_mut(4) {
        // premultiplied RGBA -> straight BGRA
        let a = px[3] as u32;
        if a > 0 && a < 255 {
            for c in &mut px[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
        px.swap(0, 2);
    }
    let buf = image::RgbaImage::from_raw(width.max(1), height_px.max(1), data)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buf)])))
}

/// The wordmark drawn `height_px` pixels tall (device pixels), "rusty" in `ink`, ready for GPUI: BGRA, straight alpha.
pub fn wordmark_image(height_px: u32, ink: &str) -> Option<Arc<RenderImage>> {
    let svg = WORDMARK.replace(WORDMARK_INK, ink);
    render_svg_image(&svg, height_px)
}

/// The small rustyfiles mark drawn `height_px` pixels tall (device pixels), ready for GPUI.
pub fn small_logo_image(height_px: u32) -> Option<Arc<RenderImage>> {
    render_svg_image(SMALL_LOGO, height_px)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_wordmark_is_whole_and_draws() {
        assert!(super::WORDMARK.contains(super::WORDMARK_INK), "the ink the app swaps is in the file");
        let a = super::wordmark_aspect();
        // tFiles: "tFiles" is shorter than "rustyfiles", so its wordmark is about 2.5 wide to 1 high
        assert!((2.0..4.5).contains(&a), "{a}");
        let img = super::wordmark_image(40, "#000000").expect("drawn");
        let size = img.size(0);
        assert_eq!(size.height.0, 40);
        let small = super::small_logo_image(40).expect("small logo drawn");
        assert_eq!(small.size(0).height.0, 40);
    }
}
