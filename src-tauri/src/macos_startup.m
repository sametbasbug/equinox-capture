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


// Preferred UI languages, not the region used for dates and numbers.
bool capture_prefers_turkish(void) {
    @autoreleasepool {
        for (NSString *preferred in NSLocale.preferredLanguages) {
            NSString *language = [NSLocale componentsFromLocaleIdentifier:preferred][NSLocaleLanguageCode];
            if ([language isEqualToString:@"tr"]) return true;
            if ([language isEqualToString:@"en"]) return false;
        }
        return false;
    }
}
