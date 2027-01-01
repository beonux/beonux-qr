// SPDX-FileCopyrightText: 2027 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! A picture in the middle of a code, which the code can do without.
//!
//! The picture gets a light field of whole modules. What the field takes away
//! is counted in every block of the error correction, and the code is made
//! stronger or larger until that is at most half of what it repairs.

use super::{Design, DesignError};
use crate::code::hidden::{can_lose, Field};
use crate::{EcLevel, QRCode, QrCode, Wishes};
use image::metadata::Orientation;
use image::{imageops, DynamicImage, ImageBuffer, ImageDecoder, ImageFormat, ImageReader, Limits};
use image::{Rgba, RgbaImage};
use std::io::Cursor;

/// The widest and highest picture that is read, in pixels.
const WIDEST: u32 = 4096;
/// The longest side that is kept: 300 pixels to the inch on a poster's logo.
const KEPT: u32 = 512;
/// The largest file, in bytes.
const MOST: usize = 4 << 20;

/// A picture for the middle of a code.
#[derive(Clone, PartialEq, Eq)]
pub struct Logo {
    pixels: RgbaImage,
}

impl core::fmt::Debug for Logo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let (width, height) = self.pixels.dimensions();
        write!(f, "Logo({width} by {height})")
    }
}

impl Logo {
    /// Reads a PNG or a JPEG, up to 4 MiB and 4096 pixels wide and high. Only
    /// its pixels are kept, at most 512 along a side: no place where a photo
    /// was taken, and no name.
    ///
    /// # Errors
    ///
    /// Returns [`DesignError::Logo`] when the file is no such picture.
    ///
    /// ```
    /// use qrc::design::{Design, Logo};
    /// use qrc::QRCode;
    ///
    /// # let file = QRCode::from_string("a picture".to_string()).to_png_bytes(64).unwrap();
    /// let design = Design { logo: Some(Logo::new(&file)?), ..Design::default() };
    /// let code = QRCode::from_string("https://example.com".to_string());
    /// assert!(code.designed(&design)?.to_svg(512).contains("<image"));
    /// # Ok::<(), qrc::design::DesignError>(())
    /// ```
    pub fn new(file: &[u8]) -> Result<Self, DesignError> {
        if file.len() > MOST {
            return Err(DesignError::Logo);
        }
        let picture = decode(file).ok_or(DesignError::Logo)?;
        let pixels = if picture.width().max(picture.height()) > KEPT {
            let fitted = |side: u32| fitted(side, picture.width().max(picture.height()));
            let (width, height) = (fitted(picture.width()), fitted(picture.height()));
            resized(&picture.to_rgba8(), width, height)
        } else {
            picture.to_rgba8()
        };
        Ok(Logo { pixels })
    }

    /// The field for a code this wide: odd sides, so that it lies in the
    /// middle, the longer one at most a quarter of the code.
    fn field(&self, side: usize) -> Field {
        let long = (side / 4 - 1) | 1;
        let (width, height) = self.pixels.dimensions();
        let of = |length: u32| {
            let whole = ((long - 1) as u32 * length).div_ceil(width.max(height));
            (whole as usize + 1) | 1
        };
        Field::amid(side, (of(width), of(height)))
    }
}

fn decode(file: &[u8]) -> Option<DynamicImage> {
    let format = image::guess_format(file).ok()?;
    if ![ImageFormat::Png, ImageFormat::Jpeg].contains(&format) {
        return None;
    }
    let mut reader = ImageReader::with_format(Cursor::new(file), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(WIDEST);
    limits.max_image_height = Some(WIDEST);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().ok()?;
    let turned = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(turned);
    Some(picture)
}

/// One side of a picture whose longer side becomes [`KEPT`].
fn fitted(side: u32, longer: u32) -> u32 {
    (side * KEPT).div_ceil(longer)
}

/// The picture at another size. Colours count by how solid they are, so that
/// a clear pixel leaves no dark line beside a solid one.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 255
pub(super) fn resized(picture: &RgbaImage, width: u32, height: u32) -> RgbaImage {
    let weighed = ImageBuffer::from_fn(picture.width(), picture.height(), |x, y| {
        let [r, g, b, a] = picture.get_pixel(x, y).0.map(|c| f32::from(c) / 255.0);
        Rgba([r * a, g * a, b * a, a])
    });
    let fitted = imageops::resize(&weighed, width, height, imageops::FilterType::Triangle);
    ImageBuffer::from_fn(width, height, |x, y| {
        let [r, g, b, a] = fitted.get_pixel(x, y).0;
        // Nothing is left of a colour that is not there.
        let solid = a.max(1e-3);
        Rgba([r / solid, g / solid, b / solid, a].map(|c| (c * 255.0).round() as u8))
    })
}

/// A logo at its place in a picture, in modules.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Placed {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub pixels: RgbaImage,
}

impl Placed {
    /// As large as the field allows with half a module free on each side.
    #[allow(clippy::cast_precision_loss)] // below a thousand
    fn new(logo: &Logo, field: Field, corner: (usize, usize)) -> Self {
        let (width, height) = logo.pixels.dimensions();
        let room = (field.width as f64 - 1.0, field.height as f64 - 1.0);
        let scale = (room.0 / f64::from(width)).min(room.1 / f64::from(height));
        let (wide, high) = (f64::from(width) * scale, f64::from(height) * scale);
        let middle =
            |from: usize, edge: usize, length: usize| (from + edge) as f64 + length as f64 / 2.0;
        Placed {
            left: middle(corner.0, field.left, field.width) - wide / 2.0,
            top: middle(corner.1, field.top, field.height) - high / 2.0,
            width: wide,
            height: high,
            pixels: logo.pixels.clone(),
        }
    }
}

/// The code of a design, and its logo with the field that is kept free.
pub(super) type Chosen = (QrCode, Option<(Placed, Field)>);

/// The code for a design, strong enough for its logo.
pub(super) fn choose(
    code: &QRCode,
    design: &Design,
    corner: (usize, usize),
) -> Result<Chosen, DesignError> {
    let plain = code.try_to_qrcode().map_err(DesignError::Code)?;
    let Some(logo) = &design.logo else {
        return Ok((plain, None));
    };
    let levels = [EcLevel::L, EcLevel::M, EcLevel::Q, EcLevel::H];
    let above = levels.into_iter().filter(|level| *level >= plain.level());
    let all = (plain.version()..=40).flat_map(|v| above.clone().map(move |level| (v, level)));
    for (version, level) in all {
        let field = logo.field(17 + 4 * usize::from(version));
        if !can_lose(version, level, field) {
            continue;
        }
        let wishes = Wishes {
            least_version: version,
            ..code.wishes
        };
        // It may need a larger version at this level, and then comes later.
        match QrCode::with(&code.data, level, &wishes) {
            Ok(found) if found.version() == version => {
                return Ok((found, Some((Placed::new(logo, field, corner), field))));
            }
            _ => {}
        }
    }
    Err(DesignError::LogoRoom)
}
