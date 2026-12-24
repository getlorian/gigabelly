//! Finds similar photos: resized, re-saved, lightly edited, or taken a second
//! apart. Similarity is a judgment, so results are never preselected.

use crate::dupes::{CloneGroup, DupeProgress};
use crate::guard::{is_package, Guard};
use crate::tree::{NodeId, Tree, F_SKIPPED, ROOT};
use crate::Kind;
use rayon::prelude::*;
use std::path::Path;
use std::sync::atomic::Ordering::Relaxed;

const SIDE: usize = 32;
/// Maximum number of pictures, because comparison is quadratic. The smallest files
/// beyond this are left out.
const MOST: usize = 60_000;

/// A picture scaled to 32x32 regardless of aspect ratio, plus its original size.
pub struct Small {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<[u8; 3]>,
}

#[derive(Clone)]
struct Look {
    id: NodeId,
    pixels: u64,
    shape: f32,
    bytes: u64,
    shapes: u64,
    edges: u64,
    grey: [u8; 64],
    colour: [[f32; 3]; 4],
}

pub fn find(tree: &Tree, guard: &Guard, min_size: u64, threads: usize, p: &DupeProgress) -> Vec<CloneGroup> {
    let mut ids: Vec<NodeId> = vec![];
    tree.walk(ROOT, &mut |id, n| {
        if n.is_dir() {
            let name = tree.name(id);
            // Project folders are skipped: similar pictures there, such as icon
            // sizes, are intentional and removing one breaks the project.
            let project = || tree.children(id).any(|c| matches!(tree.name(c), ".git" | "package.json" | "Cargo.toml" | "Package.swift" | "pubspec.yaml" | "Podfile" | "build.gradle" | "pyproject.toml" | "go.mod"));
            return id == ROOT
                || !(n.flags & F_SKIPPED != 0
                    || name.starts_with('.')
                    || is_package(name)
                    || matches!(name, "node_modules" | "$Recycle.Bin" | "Library" | "AppData" | "System" | "Applications" | "Windows" | "Program Files" | "Program Files (x86)" | "ProgramData" | "usr" | "opt" | "private")
                    || project());
        }
        if n.kind == Kind::Image && n.is_plain_file() && n.size >= min_size {
            ids.push(id);
        }
        true
    });
    ids.sort_unstable_by_key(|&i| (std::cmp::Reverse(tree.node(i).size), i));
    ids.truncate(MOST);
    let Ok(pool) = rayon::ThreadPoolBuilder::new().num_threads(threads).build() else { return vec![] };
    pool.install(|| {
        p.total.store(ids.len() as u64, Relaxed);
        let mut looks: Vec<Look> = ids
            .into_par_iter()
            .filter_map(|id| {
                if p.cancel.load(Relaxed) {
                    return None;
                }
                let path = tree.path(id);
                let look = guard.check_location(&path).ok().and_then(|_| {
                    let small = shrink(&path);
                    if small.is_none() && is_heic(&path) {
                        p.unread.fetch_add(1, Relaxed);
                    }
                    describe(id, tree.node(id).size, &small?)
                });
                p.done.fetch_add(1, Relaxed);
                look
            })
            .collect();
        // The picture with the most pixels leads its group.
        looks.sort_by_key(|l| (std::cmp::Reverse((l.pixels, l.bytes)), l.id));
        let mut taken = vec![false; looks.len()];
        let mut out = vec![];
        for i in 0..looks.len() {
            if taken[i] || p.cancel.load(Relaxed) {
                continue;
            }
            // Candidates are compared only with the group leader. Otherwise a chain
            // of small differences would group unrelated pictures.
            let near: Vec<usize> = (i + 1..looks.len()).into_par_iter().filter(|&j| !taken[j] && alike(&looks[i], &looks[j])).collect();
            if near.is_empty() {
                continue;
            }
            near.iter().for_each(|&j| taken[j] = true);
            out.push(CloneGroup {
                size: looks[i].bytes,
                waste: near.iter().map(|&j| looks[j].bytes).sum(),
                files: std::iter::once(i).chain(near).map(|j| looks[j].id).collect(),
            });
        }
        out.sort_by_key(|g| std::cmp::Reverse(g.waste));
        if p.cancel.load(Relaxed) { vec![] } else { out }
    })
}

fn is_heic(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("heic") || e.eq_ignore_ascii_case("heif"))
}

fn describe(id: NodeId, bytes: u64, s: &Small) -> Option<Look> {
    if s.width.min(s.height) < 64 || s.rgb.len() != SIDE * SIDE {
        return None;
    }
    let grey: Vec<f32> = s.rgb.iter().map(|c| 0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32).collect();
    let mean = grey.iter().sum::<f32>() / grey.len() as f32;
    let spread = (grey.iter().map(|g| (g - mean).powi(2)).sum::<f32>() / grey.len() as f32).sqrt();
    // Nearly uniform pictures all look alike, so they are ignored.
    if spread < 10.0 {
        return None;
    }
    let block = |x: usize, y: usize, w: usize, h: usize| {
        let mut sum = 0.0;
        for r in y..y + h {
            for c in x..x + w {
                sum += grey[r * SIDE + c];
            }
        }
        sum / (w * h) as f32
    };
    // One bit per block: brighter than its right neighbor.
    let mut edges = 0u64;
    for y in 0..8 {
        for x in 0..8 {
            let at = |i: usize| block(i * (SIDE - 4) / 8, y * 4, 4, 4);
            edges = edges << 1 | u64::from(at(x) > at(x + 1));
        }
    }
    // Low-frequency DCT coefficients, one bit each: above the median or not.
    let mut waves = [0f32; 64];
    for (v, row) in waves.chunks_mut(8).enumerate() {
        for (u, w) in row.iter_mut().enumerate() {
            for y in 0..SIDE {
                let cy = ((2 * y + 1) as f32 * v as f32 * std::f32::consts::PI / 64.0).cos();
                for x in 0..SIDE {
                    *w += grey[y * SIDE + x] * cy * ((2 * x + 1) as f32 * u as f32 * std::f32::consts::PI / 64.0).cos();
                }
            }
        }
    }
    waves[0] = 0.0;
    let mut sorted = waves;
    sorted.sort_by(f32::total_cmp);
    let shapes = waves.iter().fold(0u64, |h, w| h << 1 | u64::from(*w > sorted[32]));

    let mut small = [0u8; 64];
    for (i, g) in small.iter_mut().enumerate() {
        *g = block(i % 8 * 4, i / 8 * 4, 4, 4) as u8;
    }
    let mut colour = [[0f32; 3]; 4];
    for (i, c) in s.rgb.iter().enumerate() {
        let q = usize::from(i % SIDE >= SIDE / 2) + 2 * usize::from(i / SIDE >= SIDE / 2);
        for k in 0..3 {
            colour[q][k] += c[k] as f32 / (SIDE * SIDE / 4) as f32;
        }
    }
    Some(Look { id, pixels: s.width as u64 * s.height as u64, shape: s.width as f32 / s.height as f32, bytes, shapes, edges, grey: small, colour })
}

fn alike(a: &Look, b: &Look) -> bool {
    (a.shapes ^ b.shapes).count_ones() <= 8
        && (a.edges ^ b.edges).count_ones() <= 10
        && (a.shape / b.shape - 1.0).abs() < 0.04
        && a.grey.iter().zip(&b.grey).map(|(x, y)| x.abs_diff(*y) as u32).sum::<u32>() < 64 * 11
        && a.colour.iter().zip(&b.colour).all(|(x, y)| x.iter().zip(y).all(|(x, y)| (x - y).abs() < 22.0))
}

/// Encodes RGBA pixels as a 24-bit BMP. Uncompressed because it is only sent to
/// the app's own window.
pub fn bmp(width: usize, height: usize, rgba: &[u8]) -> Vec<u8> {
    let line = (width * 3).next_multiple_of(4);
    let mut out = Vec::with_capacity(54 + line * height);
    out.extend_from_slice(b"BM");
    for v in [54 + (line * height) as u32, 0, 54, 40, width as u32, height as u32, 1 | 24 << 16, 0, (line * height) as u32, 2835, 2835, 0, 0] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    for row in rgba.chunks_exact(width * 4).take(height).rev() {
        let start = out.len();
        row.as_chunks::<4>().0.iter().for_each(|p| out.extend_from_slice(&[p[2], p[1], p[0]]));
        out.resize(start + line, 0);
    }
    out
}

pub use backend::{shrink, thumb};

#[cfg(target_os = "macos")]
mod backend {
    //! ImageIO: reads HEIC and camera files, and decodes at reduced size.
    use super::*;
    use std::ffi::c_void;
    use std::os::unix::ffi::OsStrExt;
    type Ref = *const c_void;

    #[repr(C)]
    struct Rect(f64, f64, f64, f64);
    #[repr(C)]
    struct Opaque([u8; 0]);

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(r: Ref);
        fn CFURLCreateFromFileSystemRepresentation(a: Ref, p: *const u8, len: isize, dir: u8) -> Ref;
        fn CFNumberCreate(a: Ref, kind: isize, v: *const c_void) -> Ref;
        fn CFNumberGetValue(n: Ref, kind: isize, v: *mut c_void) -> u8;
        fn CFDictionaryCreate(a: Ref, k: *const Ref, v: *const Ref, n: isize, kc: *const Opaque, vc: *const Opaque) -> Ref;
        fn CFDictionaryGetValue(d: Ref, k: Ref) -> Ref;
        static kCFTypeDictionaryKeyCallBacks: Opaque;
        static kCFTypeDictionaryValueCallBacks: Opaque;
        static kCFBooleanTrue: Ref;
    }
    #[link(name = "ImageIO", kind = "framework")]
    extern "C" {
        fn CGImageSourceCreateWithURL(url: Ref, o: Ref) -> Ref;
        fn CGImageSourceCreateThumbnailAtIndex(s: Ref, i: usize, o: Ref) -> Ref;
        fn CGImageSourceCopyPropertiesAtIndex(s: Ref, i: usize, o: Ref) -> Ref;
        static kCGImageSourceCreateThumbnailFromImageAlways: Ref;
        static kCGImageSourceCreateThumbnailWithTransform: Ref;
        static kCGImageSourceThumbnailMaxPixelSize: Ref;
        static kCGImagePropertyPixelWidth: Ref;
        static kCGImagePropertyPixelHeight: Ref;
    }
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGImageGetWidth(i: Ref) -> usize;
        fn CGImageGetHeight(i: Ref) -> usize;
        fn CGColorSpaceCreateDeviceRGB() -> Ref;
        fn CGBitmapContextCreate(d: *mut c_void, w: usize, h: usize, bits: usize, row: usize, s: Ref, info: u32) -> Ref;
        fn CGContextDrawImage(c: Ref, r: Rect, i: Ref);
        fn CGContextSetRGBFillColor(c: Ref, r: f64, g: f64, b: f64, a: f64);
        fn CGContextFillRect(c: Ref, r: Rect);
    }

    /// Owns one Core Foundation reference and releases it.
    struct Own(Ref);
    impl Own {
        fn new(r: Ref) -> Option<Own> {
            // Not `then_some`: that would build, and so release, a null one.
            (!r.is_null()).then(|| Own(r))
        }
    }
    impl Drop for Own {
        fn drop(&mut self) {
            // SAFETY: created by a Create/Copy function and never null.
            unsafe { CFRelease(self.0) }
        }
    }
    const SINT32: isize = 3;

    /// Returns the picture with its longer side at most `side` pixels, and its
    /// original width and height.
    fn open(path: &Path, side: i32) -> Option<(Own, u32, u32)> {
        let p = path.as_os_str().as_bytes();
        // SAFETY: every object is checked for null and outlives its use; the
        // number type matches the i32 behind the pointers.
        unsafe {
            let url = Own::new(CFURLCreateFromFileSystemRepresentation(std::ptr::null(), p.as_ptr(), p.len() as isize, 0))?;
            let src = Own::new(CGImageSourceCreateWithURL(url.0, std::ptr::null()))?;
            let props = Own::new(CGImageSourceCopyPropertiesAtIndex(src.0, 0, std::ptr::null()))?;
            let get = |k: Ref| {
                let (n, mut v) = (CFDictionaryGetValue(props.0, k), 0i32);
                (!n.is_null() && CFNumberGetValue(n, SINT32, (&raw mut v).cast()) != 0 && v > 0).then_some(v as u32)
            };
            let (w, h) = (get(kCGImagePropertyPixelWidth)?, get(kCGImagePropertyPixelHeight)?);
            let max = Own::new(CFNumberCreate(std::ptr::null(), SINT32, (&raw const side).cast()))?;
            let keys = [kCGImageSourceCreateThumbnailFromImageAlways, kCGImageSourceCreateThumbnailWithTransform, kCGImageSourceThumbnailMaxPixelSize];
            let values = [kCFBooleanTrue, kCFBooleanTrue, max.0];
            let opts = Own::new(CFDictionaryCreate(std::ptr::null(), keys.as_ptr(), values.as_ptr(), 3, &raw const kCFTypeDictionaryKeyCallBacks, &raw const kCFTypeDictionaryValueCallBacks))?;
            let img = Own::new(CGImageSourceCreateThumbnailAtIndex(src.0, 0, opts.0))?;
            // The thumbnail has EXIF rotation applied; swap the dimensions to match.
            let turned = (CGImageGetWidth(img.0) > CGImageGetHeight(img.0)) != (w > h) && w != h;
            Some(if turned { (img, h, w) } else { (img, w, h) })
        }
    }
    fn draw(img: &Own, w: usize, h: usize) -> Option<Vec<u8>> {
        let mut px = vec![0u8; w * h * 4];
        let all = || Rect(0.0, 0.0, w as f64, h as f64);
        // SAFETY: the buffer is exactly rows * bytes per row and outlives the context.
        unsafe {
            let space = Own::new(CGColorSpaceCreateDeviceRGB())?;
            const RGBX: u32 = 5; // kCGImageAlphaNoneSkipLast
            let c = Own::new(CGBitmapContextCreate(px.as_mut_ptr().cast(), w, h, 8, w * 4, space.0, RGBX))?;
            CGContextSetRGBFillColor(c.0, 1.0, 1.0, 1.0, 1.0);
            CGContextFillRect(c.0, all());
            CGContextDrawImage(c.0, all(), img.0);
        }
        Some(px)
    }

    pub fn shrink(path: &Path) -> Option<Small> {
        let (img, width, height) = open(path, 128)?;
        let px = draw(&img, SIDE, SIDE)?;
        Some(Small { width, height, rgb: px.as_chunks::<4>().0.iter().map(|p| [p[0], p[1], p[2]]).collect() })
    }
    /// Returns a small BMP for the window.
    pub fn thumb(path: &Path, side: u32) -> Option<Vec<u8>> {
        let (img, ..) = open(path, side as i32)?;
        // SAFETY: a live image.
        let (w, h) = unsafe { (CGImageGetWidth(img.0), CGImageGetHeight(img.0)) };
        Some(bmp(w, h, &draw(&img, w, h)?))
    }
}

#[cfg(not(target_os = "macos"))]
mod backend {
    use super::*;
    use image::{imageops::FilterType, DynamicImage, ImageDecoder, ImageReader};

    fn open(path: &Path) -> Option<DynamicImage> {
        let mut d = ImageReader::open(path).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
        let turn = d.orientation().ok()?;
        let mut img = DynamicImage::from_decoder(d).ok()?;
        img.apply_orientation(turn);
        Some(img)
    }
    pub fn shrink(path: &Path) -> Option<Small> {
        let img = open(path)?;
        let s = img.resize_exact(SIDE as u32, SIDE as u32, FilterType::Triangle).to_rgb8();
        Some(Small { width: img.width(), height: img.height(), rgb: s.pixels().map(|p| p.0).collect() })
    }
    pub fn thumb(path: &Path, side: u32) -> Option<Vec<u8>> {
        let s = open(path)?.thumbnail(side, side).to_rgba8();
        Some(bmp(s.width() as usize, s.height() as usize, s.as_raw()))
    }
}
