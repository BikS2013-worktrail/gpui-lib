//! Symbols as a macOS application draws them. On macOS they are the system's own SF Symbols, asked of
//! AppKit while the program runs and drawn into a picture in the colour wanted: nothing of Apple's is copied into the
//! program or its assets, which SF Symbols' licence forbids for a program that also runs elsewhere. On Linux and
//! Windows, or when the system has no such symbol, the closest of Lucide's icons is drawn instead.

use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;

/// A symbol: its SF Symbols name and the Lucide icon that stands for it elsewhere. An application keeps its own
/// table of symbols as constants of this type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Symbol {
    pub system: &'static str,
    pub lucide: IconName,
}

impl Symbol {
    pub const fn new(system: &'static str, lucide: IconName) -> Symbol {
        Symbol { system, lucide }
    }
}

/// Which of Lucide's icons stands for a symbol that is given by its SF Symbols name alone, as the controls take
/// theirs (`controls::push_button`, `controls::label`): the application's own table, given once at start.
static STAND_INS: std::sync::OnceLock<fn(&str) -> Option<IconName>> = std::sync::OnceLock::new();

/// Gives the application's table of the icons that stand for its symbols where the system has none (off macOS, or
/// a name macOS does not know). Once, at start; a second call changes nothing. Without it, and for a name the table
/// lacks, a dashed circle stands for the symbol.
pub fn stand_ins_by_name(table: fn(&str) -> Option<IconName>) {
    let _ = STAND_INS.set(table);
}

/// The symbol with this SF Symbols name and the icon the application's table gives for it
/// ([`stand_ins_by_name`]); a dashed circle when there is no table or the table lacks the name.
pub fn named(name: &'static str) -> Symbol {
    let lucide = STAND_INS.get().and_then(|table| table(name)).unwrap_or(IconName::CircleDashed);
    Symbol::new(name, lucide)
}

/// The symbol drawn `size` points high in `color`: the system's on macOS, Lucide's otherwise.
pub fn symbol(symbol: Symbol, size: f32, color: Hsla) -> AnyElement {
    #[cfg(target_os = "macos")]
    if let Some(picture) = mac::picture(symbol.system, size, color) {
        return img(picture).size(px(size)).flex_none().into_any_element();
    }
    Icon::new(symbol.lucide).size(px(size)).text_color(color).into_any_element()
}

/// How heavy a symbol is drawn, as SwiftUI's font weights.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weight {
    Regular,
    Medium,
    Semibold,
    Bold,
}

impl Weight {
    /// AppKit's `NSFontWeight` value.
    #[cfg(target_os = "macos")]
    fn value(self) -> f64 {
        match self {
            Weight::Regular => 0.0,
            Weight::Medium => 0.23,
            Weight::Semibold => 0.3,
            Weight::Bold => 0.4,
        }
    }
}

/// A symbol as SwiftUI's `Image(systemName:)` draws it in a text of `point` points: at its own size (a symbol is
/// not square), in the colour. Lucide's icon in a square of `point` where the system has no such symbol.
pub fn sf(symbol: Symbol, point: f32, weight: Weight, color: Hsla) -> AnyElement {
    #[cfg(target_os = "macos")]
    // Drawn in the full colour and made as clear as the colour asks: a fill over the symbol would darken a clear one.
    if let Some((picture, width, height)) = mac::natural(symbol.system, point, weight, Hsla { a: 1., ..color }) {
        return img(picture).w(px(width)).h(px(height)).flex_none().opacity(color.a).into_any_element();
    }
    let _ = weight;
    Icon::new(symbol.lucide).size(px(point)).text_color(color).into_any_element()
}

/// The size `sf` draws a symbol at, for a caller that lays out by measured places.
pub fn size_of(symbol: Symbol, point: f32, weight: Weight) -> (f32, f32) {
    #[cfg(target_os = "macos")]
    if let Some((_, width, height)) = mac::natural(symbol.system, point, weight, black()) {
        return (width, height);
    }
    let _ = (symbol, weight);
    (point, point)
}

/// The symbol centred in a frame `width` wide (SwiftUI's `.frame(width:)` on an image).
pub fn framed(symbol: Symbol, point: f32, weight: Weight, color: Hsla, width: f32) -> Div {
    div().w(px(width)).flex_none().flex().items_center().justify_center().child(sf(symbol, point, weight, color))
}

/// The colour of what is chosen, as SwiftUI's `Color.accentColor`: the system's accent colour on macOS, `fallback`
/// (the theme's blue) elsewhere.
pub fn accent(fallback: Hsla) -> Hsla {
    #[cfg(target_os = "macos")]
    if let Some(color) = mac::accent() {
        return color;
    }
    fallback
}

/// Whether the system keeps scroll bars in view ("Show scroll bars: Always", `NSScroller.preferredScrollerStyle`
/// legacy): a scroll view then gives 15 points of its width to its scroller.
pub fn legacy_scrollers() -> bool {
    #[cfg(target_os = "macos")]
    {
        let style: isize = unsafe { objc2::msg_send![objc2::class!(NSScroller), preferredScrollerStyle] };
        return style == 0;
    }
    #[cfg(not(target_os = "macos"))]
    false
}

/// The icon Finder shows for a kind of file (`NSWorkspace.icon(for:)`), `size` points square; none off macOS.
/// `kind`: a file name extension, or "eml" for an email.
pub fn file_icon(kind: &str, size: f32) -> Option<AnyElement> {
    #[cfg(target_os = "macos")]
    {
        let picture = mac::file_icon(kind, size)?;
        return Some(img(picture).size(px(size)).flex_none().into_any_element());
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (kind, size);
        None
    }
}

/// The file of a symbol's picture for a line of the system's menu; none where the system has no such symbol.
pub fn menu_file(name: &str) -> Option<std::path::PathBuf> {
    #[cfg(target_os = "macos")]
    {
        mac::menu_file(name)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = name;
        None
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use gpui_kit::*;
    use objc2::AnyThread as _;
    use objc2::rc::Retained;
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSColor, NSColorSpace, NSCompositingOperation, NSDeviceRGBColorSpace, NSGraphicsContext, NSImage, NSImageSymbolConfiguration, NSRectFillUsingOperation};
    use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::sync::Arc;

    /// How many pixels a point is drawn with: sharp on a Retina screen, scaled down well elsewhere.
    const SCALE: f64 = 3.0;

    thread_local! {
        /// The pictures already drawn, by name, size and colour; `None` for a name the system does not know.
        static DRAWN: RefCell<HashMap<(String, u32, [u8; 4]), Option<Arc<Image>>>> = RefCell::new(HashMap::new());
    }

    pub fn accent() -> Option<Hsla> {
        let color = NSColor::controlAccentColor().colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())?;
        Some(Rgba { r: color.redComponent() as f32, g: color.greenComponent() as f32, b: color.blueComponent() as f32, a: color.alphaComponent() as f32 }.into())
    }

    pub fn picture(name: &str, size: f32, color: Hsla) -> Option<Arc<Image>> {
        let rgba = color.to_rgb();
        let channel = |value: f32| (value.clamp(0., 1.) * 255.).round() as u8;
        let key = (name.to_string(), size.to_bits(), [channel(rgba.r), channel(rgba.g), channel(rgba.b), channel(rgba.a)]);
        DRAWN.with(|drawn| {
            if let Some(done) = drawn.borrow().get(&key) {
                return done.clone();
            }
            let made = draw(name, f64::from(size), rgba).map(|png| Arc::new(Image::from_bytes(ImageFormat::Png, png)));
            drawn.borrow_mut().insert(key, made.clone());
            made
        })
    }

    thread_local! {
        /// The symbols drawn at their own size, by name, point size, weight and colour, with that size.
        #[allow(clippy::type_complexity)]
        static NATURAL: RefCell<HashMap<(String, u32, super::Weight, [u8; 4]), Option<(Arc<Image>, f32, f32)>>> = RefCell::new(HashMap::new());
    }

    /// The symbol as a text of `point` points holds it: its picture and its width and height in points.
    pub fn natural(name: &str, point: f32, weight: super::Weight, color: Hsla) -> Option<(Arc<Image>, f32, f32)> {
        let rgba = color.to_rgb();
        let channel = |value: f32| (value.clamp(0., 1.) * 255.).round() as u8;
        let key = (name.to_string(), point.to_bits(), weight, [channel(rgba.r), channel(rgba.g), channel(rgba.b), channel(rgba.a)]);
        NATURAL.with(|drawn| {
            if let Some(done) = drawn.borrow().get(&key) {
                return done.clone();
            }
            let made = draw_natural(name, f64::from(point), weight.value(), rgba).map(|(png, width, height)| (Arc::new(Image::from_bytes(ImageFormat::Png, png)), width, height));
            drawn.borrow_mut().insert(key, made.clone());
            made
        })
    }

    fn draw_natural(name: &str, point: f64, weight: f64, color: Rgba) -> Option<(Vec<u8>, f32, f32)> {
        let symbol = NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)?;
        let configuration = NSImageSymbolConfiguration::configurationWithPointSize_weight(point, weight);
        let symbol: Retained<NSImage> = symbol.imageWithSymbolConfiguration(&configuration)?;
        let own = symbol.size();
        let (width, height) = (own.width.ceil().max(1.0), own.height.ceil().max(1.0));
        let rep = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                (width * SCALE).round() as isize,
                (height * SCALE).round() as isize,
                8,
                4,
                true,
                false,
                NSDeviceRGBColorSpace,
                0,
                0,
            )
        }?;
        rep.setSize(NSSize::new(width, height));
        let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&context));
        symbol.drawInRect(NSRect::new(NSPoint::new((width - own.width) / 2.0, (height - own.height) / 2.0), own));
        NSColor::colorWithSRGBRed_green_blue_alpha(f64::from(color.r), f64::from(color.g), f64::from(color.b), f64::from(color.a)).set();
        NSRectFillUsingOperation(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(width, height)), NSCompositingOperation::SourceAtop);
        context.flushGraphics();
        NSGraphicsContext::restoreGraphicsState_class();
        let png = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
        Some((png.to_vec(), width as f32, height as f32))
    }

    /// The symbol in a square of `size` points, centred, in the colour: a PNG.
    /// A file that holds the symbol as a picture for a line of the system's menu (which takes a picture by its file):
    /// a square of 16 points in black, which the menu tints as its text. Made once for a name, in the system's
    /// folder for temporary files.
    pub fn menu_file(name: &str) -> Option<std::path::PathBuf> {
        thread_local! {
            static FILES: RefCell<HashMap<String, Option<std::path::PathBuf>>> = RefCell::new(HashMap::new());
        }
        FILES.with(|files| {
            if let Some(done) = files.borrow().get(name) {
                return done.clone();
            }
            // Named after the program, so that two applications never share a folder: `<program>-symbols-<pid>`.
            let Some(program) = std::env::current_exe().ok().and_then(|path| path.file_stem().map(|stem| stem.to_string_lossy().into_owned())) else {
                files.borrow_mut().insert(name.to_string(), None);
                return None;
            };
            let folder = std::env::temp_dir().join(format!("{program}-symbols-{}", std::process::id()));
            let made = draw(name, 16.0, Rgba { r: 0., g: 0., b: 0., a: 1. }).and_then(|png| {
                std::fs::create_dir_all(&folder).ok()?;
                let file = folder.join(format!("{name}.png"));
                std::fs::write(&file, png).ok()?;
                Some(file)
            });
            files.borrow_mut().insert(name.to_string(), made.clone());
            made
        })
    }

    thread_local! {
        static ICONS: RefCell<HashMap<(String, u32), Option<Arc<Image>>>> = RefCell::new(HashMap::new());
    }

    pub fn file_icon(kind: &str, size: f32) -> Option<Arc<Image>> {
        let key = (kind.to_string(), size.to_bits());
        ICONS.with(|icons| {
            if let Some(done) = icons.borrow().get(&key) {
                return done.clone();
            }
            let made = draw_file_icon(kind, f64::from(size)).map(|png| Arc::new(Image::from_bytes(ImageFormat::Png, png)));
            icons.borrow_mut().insert(key, made.clone());
            made
        })
    }

    fn draw_file_icon(kind: &str, size: f64) -> Option<Vec<u8>> {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        let icon: Retained<NSImage> = unsafe {
            let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
            let kind = NSString::from_str(kind);
            let icon: Option<Retained<NSImage>> = msg_send![workspace, iconForFileType: &*kind];
            icon?
        };
        let pixels = (size * SCALE).round() as isize;
        let rep = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                pixels,
                pixels,
                8,
                4,
                true,
                false,
                NSDeviceRGBColorSpace,
                0,
                0,
            )
        }?;
        rep.setSize(NSSize::new(size, size));
        let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&context));
        icon.drawInRect(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(size, size)));
        context.flushGraphics();
        NSGraphicsContext::restoreGraphicsState_class();
        let png = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
        Some(png.to_vec())
    }

    fn draw(name: &str, size: f64, color: Rgba) -> Option<Vec<u8>> {
        let symbol = NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)?;
        // The symbol's own size is a little under the square, as SwiftUI draws it in a toolbar.
        let configuration = NSImageSymbolConfiguration::configurationWithPointSize_weight(size * 0.82, 0.0);
        let symbol: Retained<NSImage> = symbol.imageWithSymbolConfiguration(&configuration)?;
        let pixels = (size * SCALE).round() as isize;
        let rep = unsafe {
            NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
                NSBitmapImageRep::alloc(),
                std::ptr::null_mut(),
                pixels,
                pixels,
                8,
                4,
                true,
                false,
                NSDeviceRGBColorSpace,
                0,
                0,
            )
        }?;
        rep.setSize(NSSize::new(size, size));
        let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&context));
        // Fitted in the square with its own proportions, centred.
        let own = symbol.size();
        let fit = (size / own.width.max(1.0)).min(size / own.height.max(1.0)).min(1.0);
        let (width, height) = (own.width * fit, own.height * fit);
        symbol.drawInRect(NSRect::new(NSPoint::new((size - width) / 2.0, (size - height) / 2.0), NSSize::new(width, height)));
        // The symbol is a template: its shape takes the colour asked for.
        NSColor::colorWithSRGBRed_green_blue_alpha(f64::from(color.r), f64::from(color.g), f64::from(color.b), f64::from(color.a)).set();
        NSRectFillUsingOperation(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(size, size)), NSCompositingOperation::SourceAtop);
        context.flushGraphics();
        NSGraphicsContext::restoreGraphicsState_class();
        let png = unsafe { rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) }?;
        Some(png.to_vec())
    }
}
