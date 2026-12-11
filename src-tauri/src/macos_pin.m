// A nonactivating panel receives pointer gestures without taking typing away
// from the other application. No temporary image or second WebView is needed.
#import <AppKit/AppKit.h>
#include <stdbool.h>

@interface EQPinnedPanel : NSPanel
@end
@implementation EQPinnedPanel
- (BOOL)canBecomeKeyWindow { return NO; }
- (BOOL)canBecomeMainWindow { return NO; }
@end

@interface EQPinCloseButton : NSButton
@end
@implementation EQPinCloseButton
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
- (BOOL)acceptsFirstResponder { return NO; }
- (void)drawRect:(NSRect)dirty {
    NSRect b = NSInsetRect(self.bounds, 1, 1);
    [[NSColor colorWithWhite:0.09 alpha:self.highlighted ? 1 : 0.88] setFill];
    [[NSBezierPath bezierPathWithOvalInRect:b] fill];
    NSPoint c = NSMakePoint(NSMidX(b), NSMidY(b));
    NSBezierPath *cross = [NSBezierPath bezierPath];
    cross.lineWidth = 1.6; cross.lineCapStyle = NSLineCapStyleRound;
    [cross moveToPoint:NSMakePoint(c.x-4,c.y-4)]; [cross lineToPoint:NSMakePoint(c.x+4,c.y+4)];
    [cross moveToPoint:NSMakePoint(c.x+4,c.y-4)]; [cross lineToPoint:NSMakePoint(c.x-4,c.y+4)];
    [NSColor.whiteColor setStroke]; [cross stroke];
}
@end

@interface EQPinSurface : NSView {
    NSImage *_image;
    uint64_t _cost;
    void (*_releaseCost)(uint64_t);
    NSButton *_close;
    NSTrackingArea *_tracking;
    BOOL _hover, _resizing;
    NSPoint _dragStart;
    NSRect _original;
}
- (instancetype)initWithFrame:(NSRect)frame cost:(uint64_t)cost releaseCost:(void (*)(uint64_t))releaseCost image:(NSImage *)image english:(BOOL)english;
@end
@implementation EQPinSurface
- (instancetype)initWithFrame:(NSRect)frame cost:(uint64_t)cost releaseCost:(void (*)(uint64_t))releaseCost image:(NSImage *)image english:(BOOL)english {
    if ((self = [super initWithFrame:frame])) {
        _image = [image retain]; _cost=cost; _releaseCost=releaseCost;
        _close = [[EQPinCloseButton alloc] initWithFrame:NSMakeRect(NSWidth(frame)-28, NSHeight(frame)-28, 24, 24)];
        _close.title = @"×"; _close.bordered = NO; _close.focusRingType = NSFocusRingTypeNone;
        _close.autoresizingMask = NSViewMinXMargin | NSViewMinYMargin;
        _close.target = self; _close.action = @selector(closePin:);
        _close.toolTip = english ? @"Close pinned image" : @"Sabit görüntüyü kapat";
        [_close setAccessibilityLabel:_close.toolTip];
        _close.hidden = YES;
        [self addSubview:_close]; [_close release];
    }
    return self;
}
- (void)dealloc {
    if (_tracking) { [self removeTrackingArea:_tracking]; [_tracking release]; }
    [_image release]; if (_releaseCost) _releaseCost(_cost); [super dealloc];
}
- (BOOL)acceptsFirstMouse:(NSEvent *)event { return YES; }
- (BOOL)acceptsFirstResponder { return NO; }
- (void)closePin:(id)sender { [self.window close]; }
- (void)updateTrackingAreas {
    [super updateTrackingAreas];
    if (_tracking) { [self removeTrackingArea:_tracking]; [_tracking release]; }
    _tracking = [[NSTrackingArea alloc] initWithRect:NSZeroRect options:
        NSTrackingMouseEnteredAndExited|NSTrackingActiveAlways|NSTrackingInVisibleRect owner:self userInfo:nil];
    [self addTrackingArea:_tracking];
    // Mouse may already be above a newly shown pin, without having crossed it.
    if (self.window) {
        _hover = NSPointInRect([self convertPoint:self.window.mouseLocationOutsideOfEventStream fromView:nil], self.bounds);
        _close.hidden = !_hover;
    }
}
- (void)mouseEntered:(NSEvent *)e { _hover=YES; _close.hidden=NO; self.needsDisplay=YES; }
- (void)mouseExited:(NSEvent *)e { _hover=NO; _close.hidden=YES; self.needsDisplay=YES; }
- (NSRect)grip { return NSMakeRect(NSWidth(self.bounds)-18, 0, 18, 18); }
- (void)resetCursorRects {
    [super resetCursorRects];
    [self addCursorRect:self.bounds cursor:NSCursor.openHandCursor];
    NSCursor *resize=NSCursor.crosshairCursor;
    if (@available(macOS 15.0, *))
        resize=[NSCursor frameResizeCursorFromPosition:NSCursorFrameResizePositionBottomRight inDirections:NSCursorFrameResizeDirectionsAll];
    [self addCursorRect:self.grip cursor:resize];
    if (!_close.hidden) [self addCursorRect:_close.frame cursor:NSCursor.pointingHandCursor];
}
- (void)drawRect:(NSRect)dirty {
    NSRect b=self.bounds;
    [[NSColor colorWithWhite:0.09 alpha:1] setFill]; NSRectFill(b);
    NSSize natural = _image.size;
    CGFloat scale=MIN(NSWidth(b)/natural.width,NSHeight(b)/natural.height);
    NSSize fit=NSMakeSize(scale*natural.width,scale*natural.height);
    [_image drawInRect:NSMakeRect((NSWidth(b)-fit.width)/2,(NSHeight(b)-fit.height)/2,fit.width,fit.height)
              fromRect:NSZeroRect operation:NSCompositingOperationSourceOver fraction:1 respectFlipped:YES hints:nil];
    // Paint the frame over the displayed image, not into the exported bitmap.
    // Adjacent dark and light edges keep the pin visible on any background.
    [[NSColor colorWithWhite:0.10 alpha:1] setFill];
    NSFrameRectWithWidth(b, 1);
    [[NSColor colorWithWhite:0.92 alpha:1] setFill];
    NSFrameRectWithWidth(NSInsetRect(b, 1, 1), 1);
    if (_hover || _resizing) {
        NSBezierPath *grip=[NSBezierPath bezierPath];
        for (int s=5;s<=11;s+=5) {
            [grip moveToPoint:NSMakePoint(NSMaxX(b)-3-s,3)];
            [grip lineToPoint:NSMakePoint(NSMaxX(b)-3,3+s)];
        }
        grip.lineCapStyle=NSLineCapStyleRound; grip.lineWidth=3.5; [[NSColor colorWithWhite:0 alpha:.7] setStroke]; [grip stroke];
        grip.lineWidth=1.5; [NSColor.whiteColor setStroke]; [grip stroke];
    }
}
- (void)mouseDown:(NSEvent *)e {
    _resizing = NSPointInRect([self convertPoint:e.locationInWindow fromView:nil], self.grip);
    if (_resizing) { _original=self.window.frame; _dragStart=[self.window convertPointToScreen:e.locationInWindow]; }
    else [self.window performWindowDragWithEvent:e];
}
- (void)mouseDragged:(NSEvent *)e {
    if (!_resizing) return;
    NSPoint now=[self.window convertPointToScreen:e.locationInWindow];
    CGFloat ratio=NSWidth(_original)/NSHeight(_original);
    CGFloat dx=now.x-_dragStart.x, dy=_dragStart.y-now.y;
    CGFloat w=MAX(MAX(36,36*ratio), NSWidth(_original)+(fabs(dx)>=fabs(dy)?dx:dy*ratio));
    CGFloat h=w/ratio;
    [self.window setFrame:NSMakeRect(NSMinX(_original),NSMaxY(_original)-h,w,h) display:YES];
}
- (void)mouseUp:(NSEvent *)event { _resizing=NO; self.needsDisplay=YES; }
@end

bool capture_show_pin(void *captureWindow, const unsigned char *png, size_t length,
                      double x, double y, double w, double h, bool english, uint64_t cost, void (*releaseCost)(uint64_t)) {
    @autoreleasepool {
        NSWindow *source = (NSWindow *)captureWindow;
        if (!source || ![NSThread isMainThread]) return false;
        NSImage *image = [[[NSImage alloc] initWithData:[NSData dataWithBytes:png length:length]] autorelease];
        if (!image || image.size.width<=0 || image.size.height<=0) return false;
        NSRect b = [source convertRectToScreen:[source.contentView convertRect:source.contentView.bounds toView:nil]];
        CGFloat width=MIN(NSWidth(b),MAX(36,round(w*NSWidth(b))));
        CGFloat height=MIN(NSHeight(b),MAX(36,round(h*NSHeight(b))));
        NSRect initial=NSMakeRect(MIN(NSMaxX(b)-width,NSMinX(b)+round(x*NSWidth(b))),
            MAX(NSMinY(b),NSMaxY(b)-round(y*NSHeight(b))-height),width,height);
        EQPinnedPanel *panel = [[EQPinnedPanel alloc] initWithContentRect:initial
            styleMask:NSWindowStyleMaskBorderless|NSWindowStyleMaskNonactivatingPanel
            backing:NSBackingStoreBuffered defer:NO];
        if (!panel) return false;
        panel.releasedWhenClosed=YES;
        panel.title = english ? @"Pinned image" : @"Sabit görüntü";
        panel.hidesOnDeactivate=NO; panel.floatingPanel=YES; panel.becomesKeyOnlyIfNeeded=YES;
        panel.level=NSFloatingWindowLevel; panel.hasShadow=YES; panel.animationBehavior=NSWindowAnimationBehaviorNone;
        panel.collectionBehavior=NSWindowCollectionBehaviorCanJoinAllSpaces|NSWindowCollectionBehaviorFullScreenAuxiliary;
        EQPinSurface *view = [[EQPinSurface alloc] initWithFrame:NSMakeRect(0,0,width,height) cost:cost releaseCost:releaseCost image:image english:english];
        if (!view) { [panel close]; return false; }
        panel.contentView=view; [view release];
        [panel orderFrontRegardless];
        return true;
    }
}
