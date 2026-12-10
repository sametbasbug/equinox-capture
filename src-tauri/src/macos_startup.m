#import <Foundation/Foundation.h>
#import <ServiceManagement/ServiceManagement.h>
#include <stdbool.h>

static bool isCapture(void) {
    return [NSBundle.mainBundle.bundleIdentifier isEqualToString:@"dev.sametbasbug.equinox-capture"];
}

int capture_login_status(void) {
    @autoreleasepool {
        return isCapture() ? (int)SMAppService.mainAppService.status : -1;
    }
}

bool capture_set_login(bool enabled) {
    @autoreleasepool {
        if (!isCapture()) return false;
        SMAppService *service = SMAppService.mainAppService;
        return enabled ? [service registerAndReturnError:NULL] : [service unregisterAndReturnError:NULL];
    }
}
