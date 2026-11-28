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
    [appMenu addItemWithTitle:@"OxideBridge Hakkında" action:@selector(orderFrontStandardAboutPanel:) keyEquivalent:@""];
    [appMenu addItem:[NSMenuItem separatorItem]];
    [appMenu addItemWithTitle:@"Gizle" action:@selector(hide:) keyEquivalent:@"h"];
    [appMenu addItemWithTitle:@"Çıkış" action:@selector(terminate:) keyEquivalent:@"q"];
    [appItem setSubmenu:appMenu];

    // Edit menu (enables Cmd+C/V/X/A/Z in WKWebView)
    NSMenuItem *editItem = [[NSMenuItem alloc] init];
    [mainMenu addItem:editItem];
    NSMenu *editMenu = [[NSMenu alloc] initWithTitle:@"Düzen"];
    [editMenu addItemWithTitle:@"Geri Al" action:@selector(undo:) keyEquivalent:@"z"];
    [editMenu addItemWithTitle:@"Yinele" action:@selector(redo:) keyEquivalent:@"Z"];
    [editMenu addItem:[NSMenuItem separatorItem]];
    [editMenu addItemWithTitle:@"Kes" action:@selector(cut:) keyEquivalent:@"x"];
    [editMenu addItemWithTitle:@"Kopyala" action:@selector(copy:) keyEquivalent:@"c"];
    [editMenu addItemWithTitle:@"Yapıştır" action:@selector(paste:) keyEquivalent:@"v"];
    [editMenu addItemWithTitle:@"Tümünü Seç" action:@selector(selectAll:) keyEquivalent:@"a"];
    [editItem setSubmenu:editMenu];

    // View menu
    NSMenuItem *viewItem = [[NSMenuItem alloc] init];
    [mainMenu addItem:viewItem];
    NSMenu *viewMenu = [[NSMenu alloc] initWithTitle:@"Görünüm"];
    [viewMenu addItemWithTitle:@"Yenile" action:@selector(reloadPage:) keyEquivalent:@"r"];
    [viewItem setSubmenu:viewMenu];

    // Window menu
    NSMenuItem *winItem = [[NSMenuItem alloc] init];
    [mainMenu addItem:winItem];
    NSMenu *winMenu = [[NSMenu alloc] initWithTitle:@"Pencere"];
    [winMenu addItemWithTitle:@"Küçült" action:@selector(performMiniaturize:) keyEquivalent:@"m"];
    [winMenu addItemWithTitle:@"Tam Ekran / Büyüt" action:@selector(performZoom:) keyEquivalent:@""];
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
        [alert setMessageText:@"OxideBridge Başlatılamadı"];
        [alert setInformativeText:@"Yerel dönüştürücü sunucusu başlatılırken bir hata oluştu."];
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
    [self.window setBackgroundColor:[NSColor colorWithSRGBRed:0.043 green:0.059 blue:0.090 alpha:1.0]];
    [self.window center];

    WKWebViewConfiguration *config = [[WKWebViewConfiguration alloc] init];
    [config.userContentController addScriptMessageHandler:self name:@"copyText"];
    [config.userContentController addScriptMessageHandler:self name:@"saveFile"];
    [config.userContentController addScriptMessageHandler:self name:@"saveBinaryFile"];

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
    }
}

#pragma mark - WKUIDelegate (<input type="file"> support)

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
    @autoreleasepool {
        NSApplication *app = [NSApplication sharedApplication];
        [app setActivationPolicy:NSApplicationActivationPolicyRegular];
        OxideAppDelegate *delegate = [[OxideAppDelegate alloc] init];
        [app setDelegate:delegate];
        [app run];
    }
    return 0;
}
