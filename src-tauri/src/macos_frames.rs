//! wry asks `on_navigation` about every frame without saying which one it is. Without this file
//! a YouTube/Vimeo player embedded in a lesson would be treated as "the page is leaving
//! www.fluenvo.com", get blocked, and pop up in the system browser.
//!
//! The proxy below lets subframe loads through and passes everything else to wry's own delegate.

use block2::Block;
use objc2::{
    define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject, Sel},
    sel, DefinedClass, MainThreadMarker, MainThreadOnly,
};
use objc2_web_kit::{
    WKNavigationAction, WKNavigationActionPolicy, WKNavigationDelegate, WKWebView,
};

struct Ivars {
    inner: Retained<ProtocolObject<dyn WKNavigationDelegate>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct FrameAwareDelegate;

    unsafe impl NSObjectProtocol for FrameAwareDelegate {}

    unsafe impl WKNavigationDelegate for FrameAwareDelegate {
        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        fn decide(
            &self,
            webview: &WKWebView,
            action: &WKNavigationAction,
            handler: &Block<dyn Fn(WKNavigationActionPolicy)>,
        ) {
            // No target frame means "new window", which is not a subframe.
            let subframe = unsafe { action.targetFrame() }
                .is_some_and(|frame| unsafe { !frame.isMainFrame() });
            if subframe && unsafe { !action.shouldPerformDownload() } {
                handler.call((WKNavigationActionPolicy::Allow,));
                return;
            }
            let inner = &self.ivars().inner;
            let _: () = unsafe {
                msg_send![&**inner, webView: webview, decidePolicyForNavigationAction: action, decisionHandler: handler]
            };
        }
    }

    // Every other delegate method goes to wry untouched.
    impl FrameAwareDelegate {
        #[unsafe(method(respondsToSelector:))]
        fn responds(&self, selector: Sel) -> bool {
            let inner = &self.ivars().inner;
            selector == sel!(webView:decidePolicyForNavigationAction:decisionHandler:)
                || unsafe { msg_send![&**inner, respondsToSelector: selector] }
        }

        #[unsafe(method(forwardingTargetForSelector:))]
        fn forward(&self, _selector: Sel) -> *mut AnyObject {
            Retained::as_ptr(&self.ivars().inner) as *mut AnyObject
        }
    }
);

pub fn install(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    window.with_webview(|platform| {
        let mtm = MainThreadMarker::new().expect("with_webview runs on the main thread");
        // SAFETY: on macOS `inner()` is the live WKWebView of this window.
        let webview = unsafe { &*(platform.inner() as *const WKWebView) };
        let Some(inner) = (unsafe { webview.navigationDelegate() }) else {
            return;
        };
        let this = mtm.alloc::<FrameAwareDelegate>().set_ivars(Ivars { inner });
        let proxy: Retained<FrameAwareDelegate> = unsafe { msg_send![super(this), init] };
        unsafe { webview.setNavigationDelegate(Some(ProtocolObject::from_ref(&*proxy))) };
        // WKWebView holds its delegate weakly. The app has one window for its whole life,
        // so the proxy is kept forever on purpose.
        std::mem::forget(proxy);
    })
}
