/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Elements with `backdrop-filter: blur()` as an embedder sees them, for an embedder that
//! composites a page over content Servo never sees and blurs that content itself.

use std::sync::OnceLock;

use servo_base::id::WebViewId;

/// One element with a blur in its `backdrop-filter`, in device pixels of the webview.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Backdrop {
    /// The left edge of the element's border box, after every transform.
    pub x: f32,
    /// The top edge.
    pub y: f32,
    /// The width of the transformed border box's bounds.
    pub width: f32,
    /// Its height.
    pub height: f32,
    /// The border box's corner radii: top left, top right, bottom right, bottom left.
    pub radii: [f32; 4],
    /// The blur's standard deviation.
    pub blur: f32,
    /// The product of the element's and its ancestors' used opacity.
    pub opacity: f32,
}

type Observer = Box<dyn Fn(WebViewId, Vec<Backdrop>) + Send + Sync>;

static OBSERVER: OnceLock<Observer> = OnceLock::new();

/// Sets, once per process, what receives each webview's backdrops whenever layout builds its
/// display list, an empty list included; returns whether it was set now. While it is set,
/// WebRender no longer blurs these elements' backdrops: the embedder does.
pub fn observe(observer: Observer) -> bool {
    OBSERVER.set(observer).is_ok()
}

pub(crate) fn observed() -> bool {
    OBSERVER.get().is_some()
}

pub(crate) fn report(webview: WebViewId, backdrops: Vec<Backdrop>) {
    if let Some(observer) = OBSERVER.get() {
        observer(webview, backdrops);
    }
}
