#import <CoreGraphics/CoreGraphics.h>
#import <Foundation/Foundation.h>

// WindowServer returns visible windows, front to back, in Quartz global points.
// This metadata call never retrieves a window's contents or requests Accessibility.
void capture_window_rects(uint32_t excluded, void *context,
                          void (*visit)(void *, double, double, double, double)) {
    @autoreleasepool {
        CFArrayRef info = CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly |
                                                    kCGWindowListExcludeDesktopElements, kCGNullWindowID);
        if (!info) return;
        for (NSDictionary *window in (__bridge NSArray *)info) {
            NSInteger layer = [window[(__bridge NSString *)kCGWindowLayer] integerValue];
            if (layer < 0 || layer > CGWindowLevelForKey(kCGFloatingWindowLevelKey) ||
                [window[(__bridge NSString *)kCGWindowNumber] unsignedIntValue] == excluded ||
                [window[(__bridge NSString *)kCGWindowAlpha] doubleValue] <= 0) continue;
            CGRect bounds;
            CFDictionaryRef values = (__bridge CFDictionaryRef)window[(__bridge NSString *)kCGWindowBounds];
            if (values && CGRectMakeWithDictionaryRepresentation(values, &bounds))
                visit(context, bounds.origin.x, bounds.origin.y, bounds.size.width, bounds.size.height);
        }
        CFRelease(info);
    }
}
