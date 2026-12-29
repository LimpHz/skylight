#import <EventKit/EventKit.h>
#import <Foundation/Foundation.h>
#import <objc/runtime.h>

typedef void (*CalendarCallback)(int, int, bool, const char *);

static EKEventStore *store;

static void report(int year, int month, bool allowed, CalendarCallback callback) {
    if (!allowed || callback == NULL) {
        if (callback != NULL) callback(year, month, false, "[]");
        return;
    }

    NSCalendar *calendar = NSCalendar.currentCalendar;
    NSDateComponents *startComponents = [NSDateComponents new];
    startComponents.year = year;
    startComponents.month = month;
    startComponents.day = 1;
    NSDate *start = [calendar dateFromComponents:startComponents];
    NSDate *end = [calendar dateByAddingUnit:NSCalendarUnitMonth value:1 toDate:start options:0];
    if (start == nil || end == nil) {
        callback(year, month, true, "[]");
        return;
    }

    NSPredicate *predicate = [store predicateForEventsWithStartDate:start endDate:end calendars:nil];
    NSArray<EKEvent *> *found = [[store eventsMatchingPredicate:predicate] sortedArrayUsingComparator:^NSComparisonResult(EKEvent *a, EKEvent *b) {
        return [a.startDate compare:b.startDate];
    }];
    NSDateFormatter *time = [NSDateFormatter new];
    time.timeStyle = NSDateFormatterShortStyle;
    time.dateStyle = NSDateFormatterNoStyle;
    NSMutableArray *items = [NSMutableArray arrayWithCapacity:found.count];
    for (EKEvent *event in found) {
        NSDateComponents *parts = [calendar components:NSCalendarUnitYear | NSCalendarUnitMonth | NSCalendarUnitDay fromDate:event.startDate];
        NSInteger day = parts.year == year && parts.month == month ? parts.day : 1;
        [items addObject:@{
            @"day": @(day),
            @"time": event.isAllDay ? @"All day" : [time stringFromDate:event.startDate],
            @"end_time": event.isAllDay ? @"" : [time stringFromDate:event.endDate],
            @"title": event.title ?: @""
        }];
    }
    NSData *data = [NSJSONSerialization dataWithJSONObject:items options:0 error:nil];
    NSString *json = data ? [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding] : @"[]";
    callback(year, month, true, json.UTF8String);
}

void skylight_calendar_fetch(int year, int month, CalendarCallback callback) {
    dispatch_async(dispatch_get_main_queue(), ^{
        if (store == nil) store = [EKEventStore new];
        void (^finished)(BOOL, NSError *) = ^(BOOL granted, NSError *error) {
            report(year, month, granted && error == nil, callback);
        };
        SEL fullAccess = sel_registerName("requestFullAccessToEventsWithCompletion:");
        if ([store respondsToSelector:fullAccess]) {
            IMP request = [store methodForSelector:fullAccess];
            ((void (*)(id, SEL, void (^)(BOOL, NSError *)))request)(store, fullAccess, finished);
        } else {
            [store requestAccessToEntityType:EKEntityTypeEvent completion:finished];
        }
    });
}
