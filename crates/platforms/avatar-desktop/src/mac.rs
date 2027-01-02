use std::cell::Cell;
use std::io;
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, msg_send};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSColor, NSEvent,
    NSEventModifierFlags, NSFloatingWindowLevel, NSPanel, NSScreen, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_foundation::{
    NSNumber, NSPoint, NSRect, NSSize, NSString, NSTimer, NSURL, NSURLRequest, ns_string,
};
use objc2_web_kit::{WKWebView, WKWebViewConfiguration};

use crate::Standing;

const LOOKS_PER_SECOND: f64 = 30.0;
const EDGE: f64 = 24.0;
const LEFT_BUTTON: usize = 1;

fn corner_of_screen(marker: MainThreadMarker, standing: &Standing) -> NSRect {
    let size = NSSize::new(standing.width, standing.height);
    let origin = NSScreen::mainScreen(marker).map_or(NSPoint::new(EDGE, 0.0), |screen| {
        let visible = screen.visibleFrame();
        let right = visible.origin.x + visible.size.width;
        NSPoint::new(right - standing.width - EDGE, visible.origin.y)
    });
    NSRect::new(origin, size)
}

fn clear_panel(marker: MainThreadMarker, frame: NSRect) -> Retained<NSPanel> {
    let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(marker),
        frame,
        style,
        NSBackingStoreType::Buffered,
        false,
    );
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(false);
    panel.setIgnoresMouseEvents(true);
    panel.setHidesOnDeactivate(false);
    panel.setLevel(NSFloatingWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary,
    );
    panel
}

fn clear_page(
    marker: MainThreadMarker,
    frame: NSRect,
    url: &str,
) -> io::Result<Retained<WKWebView>> {
    let bounds = NSRect::new(NSPoint::new(0.0, 0.0), frame.size);
    let configuration = unsafe { WKWebViewConfiguration::new(marker) };
    let page = unsafe {
        WKWebView::initWithFrame_configuration(WKWebView::alloc(marker), bounds, &configuration)
    };
    let no = NSNumber::new_bool(false);
    let key = ns_string!("drawsBackground");
    let _: () = unsafe { msg_send![&*page, setValue: &*no as &AnyObject, forKey: key] };
    let address = NSURL::URLWithString(&NSString::from_str(url))
        .ok_or_else(|| io::Error::other(format!("not an address: {url}")))?;
    unsafe { page.loadRequest(&NSURLRequest::requestWithURL(&address)) };
    Ok(page)
}

fn holds(frame: NSRect, point: NSPoint) -> bool {
    let across = point.x - frame.origin.x;
    let up = point.y - frame.origin.y;
    (0.0..=frame.size.width).contains(&across) && (0.0..=frame.size.height).contains(&up)
}

fn look_script(frame: NSRect, pointer: NSPoint) -> String {
    let across = (pointer.x - frame.origin.x - frame.size.width / 2.0) / frame.size.height;
    let up = (pointer.y - frame.origin.y - frame.size.height * 0.8) / frame.size.height;
    format!("window.avatar?.lookToward?.({across:.3},{up:.3})")
}

fn drag(panel: &NSPanel, pointer: NSPoint, grip: &Cell<Option<NSPoint>>) {
    let frame = panel.frame();
    let option = NSEvent::modifierFlags_class().contains(NSEventModifierFlags::Option);
    let held = option && (grip.get().is_some() || holds(frame, pointer));
    panel.setIgnoresMouseEvents(!held);
    if !held || NSEvent::pressedMouseButtons() & LEFT_BUTTON == 0 {
        grip.set(None);
        return;
    }
    let gripped = grip.get().unwrap_or_else(|| {
        NSPoint::new(pointer.x - frame.origin.x, pointer.y - frame.origin.y)
    });
    grip.set(Some(gripped));
    panel.setFrameOrigin(NSPoint::new(pointer.x - gripped.x, pointer.y - gripped.y));
}

pub fn stand(standing: &Standing) -> io::Result<()> {
    let marker = MainThreadMarker::new()
        .ok_or_else(|| io::Error::other("the desktop character needs the main thread"))?;
    let application = NSApplication::sharedApplication(marker);
    application.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let frame = corner_of_screen(marker, standing);
    let panel = clear_panel(marker, frame);
    let page = clear_page(marker, frame, &standing.url)?;
    panel.setContentView(Some(&page));
    panel.orderFrontRegardless();
    let grip = Cell::new(None);
    let last = Cell::new(NSPoint::new(f64::NAN, f64::NAN));
    let look = RcBlock::new(move |_: NonNull<NSTimer>| {
        let pointer = NSEvent::mouseLocation();
        drag(&panel, pointer, &grip);
        if pointer != last.replace(pointer) {
            let script = NSString::from_str(&look_script(panel.frame(), pointer));
            unsafe { page.evaluateJavaScript_completionHandler(&script, None) };
        }
    });
    let _timer = unsafe {
        NSTimer::scheduledTimerWithTimeInterval_repeats_block(1.0 / LOOKS_PER_SECOND, true, &look)
    };
    application.run();
    Ok(())
}
