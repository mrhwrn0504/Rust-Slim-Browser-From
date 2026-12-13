// =========================================================================
// Form Browser - Windows 7 SP1 x64 (Gecko 115 ESR) Lean Profile Overrides
// Append or apply on top of config/user.js for native Windows 7 SP1 support.
// =========================================================================

// Disable Windows 11-only overlay scrollbar & Fluent track flags on Win7
user_pref("widget.windows.overlay-scrollbars.enabled", false);
user_pref("widget.non-native-theme.win11.scrollbar.force-overlay-style", false);
user_pref("widget.non-native-theme.win11.scrollbar.round-track", false);
user_pref("widget.non-native-theme.scrollbar.style", 0);
user_pref("widget.non-native-theme.scrollbar.size.override", 12);

// Safe Direct3D 11 / Basic compositing on Windows 7 SP1 drivers
user_pref("gfx.webrender.compositor", false);
user_pref("gfx.webrender.compositor.force-enabled", false);
user_pref("gfx.webrender.pre-cache-shaders", false);
user_pref("widget.windows.window_occlusion_tracking.enabled", false);
user_pref("media.wmf.dxva.enabled", true);
user_pref("media.hardware-video-decoding.enabled", true);
user_pref("browser.startup.preXulSkeletonUI.enabled", false);
user_pref("browser.startup.blankWindow", true);
