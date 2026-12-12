#import <Cocoa/Cocoa.h>
#import <WebKit/WebKit.h>
#include <stdint.h>

extern uint16_t oxide_bridge_start_embedded_server(const char *resource_dir);

@interface OxideAppDelegate : NSObject <NSApplicationDelegate, WKUIDelegate, WKScriptMessageHandler>
@property (strong, nonatomic) NSWindow *window;
@property (strong, nonatomic) WKWebView *webView;
@end

@implementation OxideAppDelegate

- (void)buildMainMenu {
    NSMenu *mainMenu = [[NSMenu alloc] init];

    // App menu
    NSMenuItem *appItem = [[NSMenuItem alloc] init];
    [mainMenu addItem:appItem];
    NSMenu *appMenu = [[NSMenu alloc] initWithTitle:@"OxideBridge"];
    [appMenu addItemWithTitle:@"About OxideBridge" action:@selector(orderFrontStandardAboutPanel:) keyEquivalent:@""];
    [appMenu addItem:[NSMenuItem separatorItem]];
    [appMenu addItemWithTitle:@"Hide" action:@selector(hide:) keyEquivalent:@"h"];
    [appMenu addItemWithTitle:@"Quit" action:@selector(terminate:) keyEquivalent:@"q"];
    [appItem setSubmenu:appMenu];

    // Edit menu (enables Cmd+C/V/X/A/Z in WKWebView)
    NSMenuItem *editItem = [[NSMenuItem alloc] init];
    [mainMenu addItem:editItem];
    NSMenu *editMenu = [[NSMenu alloc] initWithTitle:@"Edit"];
    [editMenu addItemWithTitle:@"Undo" action:@selector(undo:) keyEquivalent:@"z"];
    [editMenu addItemWithTitle:@"Redo" action:@selector(redo:) keyEquivalent:@"Z"];
    [editMenu addItem:[NSMenuItem separatorItem]];
    [editMenu addItemWithTitle:@"Cut" action:@selector(cut:) keyEquivalent:@"x"];
    [editMenu addItemWithTitle:@"Copy" action:@selector(copy:) keyEquivalent:@"c"];
    [editMenu addItemWithTitle:@"Paste" action:@selector(paste:) keyEquivalent:@"v"];
    [editMenu addItemWithTitle:@"Select All" action:@selector(selectAll:) keyEquivalent:@"a"];
    [editItem setSubmenu:editMenu];

    // View menu
    NSMenuItem *viewItem = [[NSMenuItem alloc] init];
    [mainMenu addItem:viewItem];
    NSMenu *viewMenu = [[NSMenu alloc] initWithTitle:@"View"];
    [viewMenu addItemWithTitle:@"Reload" action:@selector(reloadPage:) keyEquivalent:@"r"];
    [viewItem setSubmenu:viewMenu];

    // Window menu
    NSMenuItem *winItem = [[NSMenuItem alloc] init];
    [mainMenu addItem:winItem];
    NSMenu *winMenu = [[NSMenu alloc] initWithTitle:@"Window"];
    [winMenu addItemWithTitle:@"Minimize" action:@selector(performMiniaturize:) keyEquivalent:@"m"];
    [winMenu addItemWithTitle:@"Zoom" action:@selector(performZoom:) keyEquivalent:@""];
    [winItem setSubmenu:winMenu];

    [NSApp setMainMenu:mainMenu];
}

- (void)reloadPage:(id)sender {
    [self.webView reload];
}

- (void)applicationDidFinishLaunching:(NSNotification *)notification {
    [self buildMainMenu];

    NSString *resPath = [[NSBundle mainBundle] resourcePath];
    uint16_t port = oxide_bridge_start_embedded_server([resPath UTF8String]);
    if (port == 0) {
        NSAlert *alert = [[NSAlert alloc] init];
        BOOL turkish = [[[NSLocale preferredLanguages] firstObject] hasPrefix:@"tr"];
        [alert setMessageText:turkish ? @"OxideBridge Başlatılamadı" : @"OxideBridge Could Not Start"];
        [alert setInformativeText:turkish
            ? @"Yerel dönüştürücü sunucusu başlatılırken bir hata oluştu."
            : @"The local conversion server could not start."];
        [alert runModal];
        [NSApp terminate:nil];
        return;
    }

    NSRect frame = NSMakeRect(0, 0, 1280, 820);
    NSWindowStyleMask style = NSWindowStyleMaskTitled
        | NSWindowStyleMaskClosable
        | NSWindowStyleMaskMiniaturizable
        | NSWindowStyleMaskResizable;

    self.window = [[NSWindow alloc] initWithContentRect:frame
                                              styleMask:style
                                                backing:NSBackingStoreBuffered
                                                  defer:NO];
    [self.window setTitle:@"OxideBridge — C++ ↔ Rust Studio"];
    [self.window setMinSize:NSMakeSize(920, 620)];
    [self.window setAppearance:[NSAppearance appearanceNamed:NSAppearanceNameDarkAqua]];
    [self.window setBackgroundColor:[NSColor colorWithSRGBRed:0.078 green:0.078 blue:0.082 alpha:1.0]];
    [self.window center];

    WKWebViewConfiguration *config = [[WKWebViewConfiguration alloc] init];
    [config.userContentController addScriptMessageHandler:self name:@"copyText"];
    [config.userContentController addScriptMessageHandler:self name:@"saveFile"];
    [config.userContentController addScriptMessageHandler:self name:@"saveBinaryFile"];
    [config.userContentController addScriptMessageHandler:self name:@"pickFolder"];
    [config.userContentController addScriptMessageHandler:self name:@"openUrl"];
    [config.userContentController addScriptMessageHandler:self name:@"quitApp"];

    self.webView = [[WKWebView alloc] initWithFrame:[[self.window contentView] bounds] configuration:config];
    [self.webView setAutoresizingMask:(NSViewWidthSizable | NSViewHeightSizable)];
    [self.webView setUIDelegate:self];

    [[self.window contentView] addSubview:self.webView];

    NSURL *url = [NSURL URLWithString:[NSString stringWithFormat:@"http://127.0.0.1:%u/", port]];
    [self.webView loadRequest:[NSURLRequest requestWithURL:url]];

    [self.window makeKeyAndOrderFront:nil];
    [NSApp activateIgnoringOtherApps:YES];
}

- (BOOL)applicationShouldTerminateAfterLastWindowClosed:(NSApplication *)sender {
    return YES;
}

#pragma mark - WKScriptMessageHandler

- (void)userContentController:(WKUserContentController *)userContentController
      didReceiveScriptMessage:(WKScriptMessage *)message {
    if (![message.body isKindOfClass:[NSDictionary class]]) return;
    NSDictionary *dict = (NSDictionary *)message.body;

    if ([message.name isEqualToString:@"copyText"]) {
        NSString *text = dict[@"text"];
        if ([text isKindOfClass:[NSString class]]) {
            NSPasteboard *pb = [NSPasteboard generalPasteboard];
            [pb clearContents];
            [pb setString:text forType:NSPasteboardTypeString];
        }
    } else if ([message.name isEqualToString:@"saveFile"]) {
        NSString *filename = dict[@"filename"] ?: @"oxide_output.txt";
        NSString *content = dict[@"content"] ?: @"";
        NSSavePanel *panel = [NSSavePanel savePanel];
        [panel setNameFieldStringValue:filename];
        [panel beginSheetModalForWindow:self.window completionHandler:^(NSModalResponse result) {
            if (result == NSModalResponseOK && panel.URL != nil) {
                [content writeToURL:panel.URL atomically:YES encoding:NSUTF8StringEncoding error:nil];
            }
        }];
    } else if ([message.name isEqualToString:@"saveBinaryFile"]) {
        NSString *filename = dict[@"filename"] ?: @"oxide_project.zip";
        NSString *b64 = dict[@"base64"] ?: @"";
        NSData *data = [[NSData alloc] initWithBase64EncodedString:b64 options:NSDataBase64DecodingIgnoreUnknownCharacters];
        if (data != nil) {
            NSSavePanel *panel = [NSSavePanel savePanel];
            [panel setNameFieldStringValue:filename];
            [panel beginSheetModalForWindow:self.window completionHandler:^(NSModalResponse result) {
                if (result == NSModalResponseOK && panel.URL != nil) {
                    [data writeToURL:panel.URL atomically:YES];
                }
            }];
        }
    } else if ([message.name isEqualToString:@"pickFolder"]) {
        NSNumber *reqId = [dict[@"id"] isKindOfClass:[NSNumber class]] ? dict[@"id"] : @0;
        NSString *title = [dict[@"title"] isKindOfClass:[NSString class]] ? dict[@"title"] : @"Select Folder";
        NSString *initialDir = [dict[@"initialDir"] isKindOfClass:[NSString class]] ? dict[@"initialDir"] : @"";

        NSOpenPanel *panel = [NSOpenPanel openPanel];
        [panel setCanChooseFiles:NO];
        [panel setCanChooseDirectories:YES];
        [panel setCanCreateDirectories:YES];
        [panel setAllowsMultipleSelection:NO];
        [panel setPrompt:@"Select"];
        if (title.length > 0) {
            [panel setMessage:title];
        }
        if (initialDir.length > 0) {
            BOOL isDir = NO;
            if ([[NSFileManager defaultManager] fileExistsAtPath:initialDir isDirectory:&isDir] && isDir) {
                [panel setDirectoryURL:[NSURL fileURLWithPath:initialDir isDirectory:YES]];
            }
        }
        WKWebView *targetWebView = self.webView;
        [panel beginSheetModalForWindow:self.window completionHandler:^(NSModalResponse result) {
            NSString *argJson = @"null";
            if (result == NSModalResponseOK && panel.URL != nil) {
                NSData *jsonData = [NSJSONSerialization dataWithJSONObject:@[panel.URL.path] options:0 error:nil];
                if (jsonData != nil) {
                    NSString *arr = [[NSString alloc] initWithData:jsonData encoding:NSUTF8StringEncoding];
                    if (arr.length >= 2) {
                        argJson = [arr substringWithRange:NSMakeRange(1, arr.length - 2)];
                    }
                }
            }
            NSString *js = [NSString stringWithFormat:@"window.__oxideResolveFolderPick && window.__oxideResolveFolderPick(%@, %@);", reqId, argJson];
            [targetWebView evaluateJavaScript:js completionHandler:nil];
        }];
    } else if ([message.name isEqualToString:@"openUrl"]) {
        NSString *urlStr = [dict[@"url"] isKindOfClass:[NSString class]] ? dict[@"url"] : @"";
        if ([urlStr hasPrefix:@"https://"] || [urlStr hasPrefix:@"http://"]) {
            NSURL *url = [NSURL URLWithString:urlStr];
            if (url != nil) {
                [[NSWorkspace sharedWorkspace] openURL:url];
            }
        }
    } else if ([message.name isEqualToString:@"quitApp"]) {
        dispatch_async(dispatch_get_main_queue(), ^{
            [NSApp terminate:nil];
        });
    }
}

#pragma mark - WKUIDelegate (file panels & JS dialogs)

- (void)webView:(WKWebView *)webView
runJavaScriptAlertPanelWithMessage:(NSString *)message
initiatedByFrame:(WKFrameInfo *)frame
completionHandler:(void (^)(void))completionHandler {
    NSAlert *alert = [[NSAlert alloc] init];
    [alert setMessageText:@"OxideBridge"];
    [alert setInformativeText:message ?: @""];
    [alert addButtonWithTitle:@"OK"];
    [alert beginSheetModalForWindow:self.window completionHandler:^(NSModalResponse returnCode) {
        (void)returnCode;
        completionHandler();
    }];
}

- (void)webView:(WKWebView *)webView
runJavaScriptConfirmPanelWithMessage:(NSString *)message
initiatedByFrame:(WKFrameInfo *)frame
completionHandler:(void (^)(BOOL))completionHandler {
    NSAlert *alert = [[NSAlert alloc] init];
    [alert setMessageText:@"OxideBridge"];
    [alert setInformativeText:message ?: @""];
    [alert addButtonWithTitle:@"OK"];
    [alert addButtonWithTitle:@"Cancel"];
    [alert beginSheetModalForWindow:self.window completionHandler:^(NSModalResponse returnCode) {
        completionHandler(returnCode == NSAlertFirstButtonReturn);
    }];
}

- (void)webView:(WKWebView *)webView
runJavaScriptTextInputPanelWithPrompt:(NSString *)prompt
defaultText:(NSString *)defaultText
initiatedByFrame:(WKFrameInfo *)frame
completionHandler:(void (^)(NSString * _Nullable))completionHandler {
    NSAlert *alert = [[NSAlert alloc] init];
    [alert setMessageText:prompt ?: @""];
    [alert addButtonWithTitle:@"OK"];
    [alert addButtonWithTitle:@"Cancel"];

    NSTextField *input = [[NSTextField alloc] initWithFrame:NSMakeRect(0, 0, 280, 24)];
    [input setStringValue:defaultText ?: @""];
    [alert setAccessoryView:input];
    [[alert window] makeFirstResponder:input];

    [alert beginSheetModalForWindow:self.window completionHandler:^(NSModalResponse returnCode) {
        if (returnCode == NSAlertFirstButtonReturn) {
            completionHandler([input stringValue]);
        } else {
            completionHandler(nil);
        }
    }];
}

- (void)webView:(WKWebView *)webView
runOpenPanelWithParameters:(WKOpenPanelParameters *)parameters
initiatedByFrame:(WKFrameInfo *)frame
completionHandler:(void (^)(NSArray<NSURL *> * _Nullable))completionHandler {
    NSOpenPanel *panel = [NSOpenPanel openPanel];
    BOOL allowDirs = NO;
    if ([parameters respondsToSelector:@selector(allowsDirectories)]) {
        allowDirs = parameters.allowsDirectories;
    }
    [panel setCanChooseFiles:!allowDirs];
    [panel setCanChooseDirectories:allowDirs];
    [panel setAllowsMultipleSelection:parameters.allowsMultipleSelection];
    [panel beginSheetModalForWindow:self.window completionHandler:^(NSModalResponse result) {
        if (result == NSModalResponseOK) {
            completionHandler(panel.URLs);
        } else {
            completionHandler(nil);
        }
    }];
}

@end

int main(int argc, const char * argv[]) {
    (void)argc;
    (void)argv;
    @autoreleasepool {
        NSApplication *app = [NSApplication sharedApplication];
        [app setActivationPolicy:NSApplicationActivationPolicyRegular];
        OxideAppDelegate *delegate = [[OxideAppDelegate alloc] init];
        [app setDelegate:delegate];
        [app run];
    }
    return 0;
}
