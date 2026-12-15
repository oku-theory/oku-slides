//! Recolored copies of image assets: an element whose widget has an asset param and a `recolor`
//! choice (`base/image`) is drawn from a copy of its asset whose pixels follow the theme.
//!
//! Typst cannot filter an image, so the pixels are rewritten here, in the render worker (the
//! bounded, sandboxed process that does all the Typst work), never in the host. An asset is
//! untrusted bytes: decoding runs under size limits, the result is capped and re-encoded as PNG.
//! The copy is served to Typst as `/tints/<key>.png`, where the key is the hash of the asset, the
//! mode and the colors: an unchanged image is not recomputed from one render to the next.
//!
//! - `duotone`: the image in two colors, shadows `ink` to highlights `accent`.
//! - `soft`: a light wash, shadows `accent` to highlights `accent-soft`.
//!
//! An asset that cannot be recolored (a vector image, bytes that do not decode, a side over the
//! bound) is drawn as it is. The reason is logged once, the failure is remembered (the asset is
//! not decoded again at each render) and each element concerned gets a warning in the render.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::io::Cursor;

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, RgbImage};
use oku_slides_core::{ParamType, WidgetRegistry};
use serde_json::Value as Json;
use sha2::{Digest, Sha256};
use typst::foundations::Bytes;
use typst::syntax::FileId;

use crate::charts::for_each_element;
use crate::diagnostic::{Cause, Diagnostic, Severity};
use crate::error::RenderError;
use crate::palette::resolve_color;
use crate::world::file_id;

/// Field added to a recolored element in `/deck.json`: the key of its copy.
pub(crate) const TINT_FIELD: &str = "tint-image";

/// Longest side of a recolored copy, in pixels: a larger image is scaled down to it.
const MAX_SIDE: u32 = 2400;
/// Largest side the decoder accepts, in pixels, and the memory it may take: the bound of a bomb.
const MAX_DECODE_SIDE: u32 = 12_000;
const MAX_DECODE_BYTES: u64 = 512 << 20;

/// The mode name that leaves an image as it is.
const NONE: &str = "none";

/// The theme colors a recolored copy is made of, as `[r, g, b]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Colors {
    pub ink: [u8; 3],
    pub accent: [u8; 3],
    pub accent_soft: [u8; 3],
}

#[derive(Debug, Default)]
pub(crate) struct Tints {
    colors: Option<Colors>,
    files: HashMap<FileId, Bytes>,
    /// Copies that failed, so a bad asset is decoded once.
    failed: HashSet<FileId>,
    /// The elements whose copy failed, with the mode they asked for, as of the last attach.
    failures: Vec<(String, String)>,
}

impl Tints {
    /// Sets the theme colors; `true` when they changed.
    pub(crate) fn set_colors(&mut self, colors: Option<Colors>) -> bool {
        let changed = self.colors != colors;
        self.colors = colors;
        changed
    }

    /// A warning for each element whose image could not be recolored and is drawn as it is.
    pub(crate) fn diagnostics(&self) -> Vec<Diagnostic> {
        self.failures
            .iter()
            .map(|(element, mode)| Diagnostic {
                severity: Severity::Warning,
                place: None,
                message: format!("the image of {element} cannot be recolored ({mode}): it is drawn as it is"),
                hints: Vec::new(),
                at: None,
                cause: Some(Cause::RecolorFailed { element: element.clone(), mode: mode.clone() }),
            })
            .collect()
    }

    pub(crate) fn file(&self, id: FileId) -> Option<&Bytes> {
        self.files.get(&id)
    }

    /// Adds [`TINT_FIELD`] to each element asking for a recolor and makes its copy. `asset` gives
    /// the bytes of an asset by its hex digest.
    pub(crate) fn attach<'a>(
        &mut self,
        deck: &mut Json,
        registry: &WidgetRegistry,
        asset: impl Fn(&str) -> Option<&'a Bytes>,
    ) -> Result<(), RenderError> {
        self.failures.clear();
        let mut wanted = HashSet::new();
        let mut wanted_or_failed = HashSet::new();
        let mut failure = None;
        for_each_element(deck, &mut |e| {
            e.remove(TINT_FIELD);
            let Some(kind) = e.get("kind").and_then(Json::as_str) else { return };
            if !tintable(registry, kind) {
                return;
            }
            let params = e.get("params");
            let mode = params.and_then(|p| p.get("recolor")).and_then(Json::as_str).unwrap_or(NONE);
            let Some(hex) = params
                .and_then(|p| p.get("asset"))
                .and_then(Json::as_str)
                .map(|a| a.trim_start_matches("sha256:").to_owned())
            else {
                return;
            };
            let (Some(colors), Some(bytes)) = (self.colors, asset(&hex)) else { return };
            if mode == NONE {
                return;
            }
            let key = key(&hex, mode, colors);
            let id = match file_id(&format!("/tints/{key}.png")) {
                Ok(id) => id,
                Err(err) => {
                    failure.get_or_insert(err);
                    return;
                }
            };
            wanted_or_failed.insert(id);
            let element = e.get("id").and_then(Json::as_str).unwrap_or_default().to_owned();
            if self.failed.contains(&id) {
                self.failures.push((element, mode.to_owned()));
                return;
            }
            if let Entry::Vacant(slot) = self.files.entry(id) {
                match recolor(bytes, mode, colors) {
                    Ok(png) => {
                        slot.insert(Bytes::new(png));
                    }
                    Err(reason) => {
                        tracing::warn!(asset = %hex, mode, %reason, "image not recolored, drawn as it is");
                        self.failed.insert(id);
                        self.failures.push((element, mode.to_owned()));
                        return;
                    }
                }
            }
            wanted.insert(id);
            e.insert(TINT_FIELD.to_owned(), Json::String(key));
        });
        self.files.retain(|id, _| wanted.contains(id));
        self.failed.retain(|id| wanted_or_failed.contains(id));
        failure.map_or(Ok(()), Err)
    }
}

impl Colors {
    /// The `ink`, `accent` and `accent-soft` colors of the resolved theme tokens; `None` when one
    /// is missing or not an opaque hex color.
    pub(crate) fn of_tokens(tokens: &Json) -> Option<Self> {
        let empty = serde_json::Map::new();
        let table = tokens.get("color").and_then(Json::as_object).unwrap_or(&empty);
        let get = |name: &str| rgb(&resolve_color(table, &Json::String(name.to_owned()))?);
        Some(Self { ink: get("ink")?, accent: get("accent")?, accent_soft: get("accent-soft")? })
    }
}

/// `[r, g, b]` of `#rgb` or `#rrggbb`.
fn rgb(hex: &str) -> Option<[u8; 3]> {
    let digits = hex.strip_prefix('#')?;
    let byte = |s: &str| u8::from_str_radix(s, 16).ok();
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    match digits.len() {
        3 => {
            let d = |i: usize| byte(&digits[i..=i]).map(|v| v * 17);
            Some([d(0)?, d(1)?, d(2)?])
        }
        6 => Some([byte(&digits[0..2])?, byte(&digits[2..4])?, byte(&digits[4..6])?]),
        _ => None,
    }
}

/// Whether the widget `kind` has an asset and a `recolor` choice.
fn tintable(registry: &WidgetRegistry, kind: &str) -> bool {
    let Some(schema) = registry.get(kind) else { return false };
    matches!(schema.param("recolor").map(|p| &p.ty), Some(ParamType::Choice { .. }))
        && matches!(schema.param("asset").map(|p| &p.ty), Some(ParamType::Asset))
}

fn key(hex: &str, mode: &str, c: Colors) -> String {
    let mut h = Sha256::new();
    h.update(hex.as_bytes());
    h.update([0]);
    h.update(mode.as_bytes());
    h.update([0]);
    h.update(c.ink);
    h.update(c.accent);
    h.update(c.accent_soft);
    h.finalize().iter().take(16).fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// The PNG of `bytes` recolored in `mode`, or why it cannot be.
fn recolor(bytes: &Bytes, mode: &str, colors: Colors) -> Result<Vec<u8>, String> {
    let (dark, light) = match mode {
        "duotone" => (colors.ink, colors.accent),
        "soft" => (colors.accent, colors.accent_soft),
        other => return Err(format!("unknown recolor mode {other}")),
    };
    let mut reader =
        ImageReader::new(Cursor::new(bytes.as_slice())).with_guessed_format().map_err(|e| e.to_string())?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_DECODE_SIDE);
    limits.max_image_height = Some(MAX_DECODE_SIDE);
    limits.max_alloc = Some(MAX_DECODE_BYTES);
    reader.limits(limits);
    let mut codec = reader.into_decoder().map_err(|e| e.to_string())?;
    let orientation = codec.orientation().map_err(|e| e.to_string())?;
    let mut decoded = DynamicImage::from_decoder(codec).map_err(|e| e.to_string())?;
    decoded.apply_orientation(orientation);
    let decoded = if decoded.width().max(decoded.height()) > MAX_SIDE {
        decoded.resize(MAX_SIDE, MAX_SIDE, image::imageops::FilterType::Triangle)
    } else {
        decoded
    };
    let out = map_tones(&decoded, dark, light);
    let mut png = Vec::new();
    DynamicImage::ImageRgb8(out).write_to(&mut Cursor::new(&mut png), ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(png)
}

/// Each pixel's luminance, stretched between the 2nd and 98th percentile, mapped from `dark` to
/// `light`. Transparent pixels are drawn over white first.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "tones are clamped to 0..=255 before they become integers"
)]
fn map_tones(img: &DynamicImage, dark: [u8; 3], light: [u8; 3]) -> RgbImage {
    let rgba = img.to_rgba8();
    let lum = |p: &image::Rgba<u8>| {
        let a = f32::from(p[3]) / 255.0;
        let over = |c: u8| f32::from(c) * a + 255.0 * (1.0 - a);
        0.2126 * over(p[0]) + 0.7152 * over(p[1]) + 0.0722 * over(p[2])
    };
    let mut histogram = [0_u64; 256];
    for p in rgba.pixels() {
        histogram[lum(p).round().clamp(0.0, 255.0) as usize] += 1;
    }
    let total: u64 = histogram.iter().sum();
    let percentile = |share: u64| {
        let mut seen = 0;
        histogram
            .iter()
            .position(|n| {
                seen += n;
                seen * 100 >= total * share
            })
            .unwrap_or(255) as f32
    };
    let (low, high) = (percentile(2), percentile(98));
    let span = (high - low).max(1.0);
    let mix = |t: f32, i: usize| f32::from(dark[i]).mul_add(1.0 - t, f32::from(light[i]) * t).round() as u8;
    RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let t = ((lum(rgba.get_pixel(x, y)) - low) / span).clamp(0.0, 1.0);
        image::Rgb([mix(t, 0), mix(t, 1), mix(t, 2)])
    })
}

#[cfg(test)]
#[path = "tints_tests.rs"]
mod tints_tests;
