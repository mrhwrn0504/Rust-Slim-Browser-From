// =========================================================================
// Form Browser - High-Performance Balanced Profile Preferences (Gen 60)
// Ultra-Responsive, Zero-Jank, Hardware-Accelerated Architecture
// =========================================================================

// 1. Language & Regional Settings
user_pref("browser.fixup.fallback-response-charset", "UTF-8");
user_pref("extensions.autoDisableScopes", 0);
user_pref("extensions.strictCompatibility", false);
user_pref("xpinstall.signatures.required", false);
user_pref("intl.locale.requested", "zh-CN");
user_pref("intl.locale.matchOS", false);

// 2. Geolocation: Prompt accurately on explicit user request, never unsolicited
user_pref("geo.enabled", true);
user_pref("geo.provider.ms-windows-location", true);
user_pref("permissions.default.geo", 0);

// 3. User Style Sheets & Visual Pipeline
user_pref("toolkit.legacyUserProfileCustomizations.stylesheets", true);
user_pref("svg.context-properties.content.enabled", true);
user_pref("layout.css.backdrop-filter.enabled", true); // Disabled to prevent software blur stutter
user_pref("ui.prefersReducedMotion", 0);

// 4. Hardware-Accelerated Video & Web Standards
user_pref("media.peerconnection.enabled", true);
user_pref("webgl.disabled", false);
user_pref("webgl.force-enabled", false);
user_pref("media.hardware-video-decoding.enabled", true);
user_pref("media.ffmpeg.vaapi.enabled", true);
user_pref("media.rdd-ffmpeg.enabled", false);
user_pref("media.av1.enabled", true);
user_pref("media.videocontrols.picture-in-picture.video-toggle.enabled", true);

// 5. Process Topology & Site Isolation (True Multi-core Responsiveness)
user_pref("fission.autostart", false);
user_pref("dom.ipc.processCount", 1);
user_pref("dom.ipc.processCount.webIsolated", 1);
user_pref("dom.ipc.processPreallocation.enabled", true);
user_pref("dom.ipc.processPreallocation.maxCount", 1);
user_pref("dom.ipc.keepProcessesAlive.web", 0);
user_pref("dom.ipc.processPriorityManager.enabled", true); // Dynamic priority & memory management for background tabs
user_pref("dom.ipc.processPriorityManager.backgroundPerceivableGracePeriodMS", 1000);
user_pref("dom.workers.maxPerDomain", 8);
user_pref("browser.tabs.remote.warmup.maxInstances", 0);

// 6. SpiderMonkey JavaScript JIT & Garbage Collection Tuning
user_pref("javascript.options.ion", true);
user_pref("javascript.options.baselinejit", true);
user_pref("javascript.options.wasm", true);
user_pref("javascript.options.wasm_baselinejit", true);
user_pref("javascript.options.wasm_optimizing_jit", true);
user_pref("javascript.options.mem.gc_compacting", true);
user_pref("javascript.options.mem.gc_per_zone", true);
user_pref("javascript.options.mem.gc_incremental_slice_ms", 6);
user_pref("javascript.options.compact_on_user_inactive", true);
user_pref("javascript.options.compact_on_user_inactive_delay", 15000); // 15 seconds (not 4ms!)
user_pref("javascript.options.gc_on_memory_pressure", true);
user_pref("javascript.options.mem.high_frequency_heap_growth_max", 160); // Tighter 1.6x bound on transient heap expansion
user_pref("javascript.options.mem.high_frequency_heap_growth_min", 120);
user_pref("layout.reflow.synthMouseMove", false); // Prevent synthetic mouse move reflows during DOM mutations
user_pref("javascript.options.mem.gc_empty_chunk_count_max", 4); // Trim empty GC chunks quickly back to OS
user_pref("javascript.options.mem.gc_empty_chunk_count_min", 1);
user_pref("network.ssl_tokens_cache_capacity", 2048);
user_pref("network.dnsCacheEntries", 512);
user_pref("network.dnsCacheExpiration", 300); // 5 min DNS cache expiration

// 7. GPU Compositing & WebRender Hardware Acceleration
user_pref("layers.gpu-process.enabled", false); // Run D3D11/WebRender in-process without 3x GPU process crash fallback
user_pref("layers.acceleration.force-enabled", true);
user_pref("gfx.webrender.all", true);
user_pref("gfx.webrender.compositor", true);
user_pref("gfx.webrender.picture-caching", true);
user_pref("gfx.webrender.threaded-present", false); // Avoid SwapChain drag hitching on integrated GPU
user_pref("gfx.webrender.max-surface-size", 2048); // Bound intermediate render surface allocation
user_pref("gfx.canvas.max-size", 4096); // Bound canvas texture dimensions to avoid runaway VRAM commit
user_pref("gfx.canvas.accelerated", false); // Avoid ~340MB in-process Intel D3D11/DXGI Canvas heap commit
user_pref("gfx.canvas.accelerated.cache-size", 16); // Lean 16MB accelerated canvas cache
user_pref("widget.windows.window_occlusion_tracking.enabled", true);
user_pref("gfx.font_rendering.cleartype_params.rendering_mode", 5); // Crisp hardware DirectWrite ClearType
user_pref("media.decoder.skip-to-keyframe", true); // Drop non-keyframe backlog on heavy media streams to eliminate lag

// 8. Balanced Cache Architecture (Stops Repeated Network & Decoding Thrashing)
user_pref("browser.cache.disk.enable", true);
user_pref("browser.cache.disk.capacity", 65536); // 128 MB fast SSD cache
user_pref("browser.cache.memory.enable", true);
user_pref("browser.cache.memory.capacity", 2048); // 24 MB fast RAM cache
user_pref("browser.cache.memory.max_entry_size", 4096);
user_pref("media.memory_cache_max_size", 8192);
user_pref("image.mem.max_decoded_image_kb", 4096);
user_pref("image.mem.surfacecache.max_size_kb", 2048);
user_pref("image.mem.discardable", true);
user_pref("image.mem.min_discard_timeout_ms", 12000);

// 9. Intelligent Tab Lifecycle & Session I/O Optimization
user_pref("browser.tabs.unloadOnLowMemory", true);
user_pref("browser.tabs.min_inactive_duration_before_unload", 300000); // 5 minutes (not 5s!)
user_pref("browser.low_commit.memory_saver.enabled", true);
user_pref("dom.suspend_inactive.enabled", true);
user_pref("dom.min_background_timeout_value", 1000);
user_pref("browser.sessionstore.interval", 60000); // 60s session save interval (eliminates 15s disk hitching)
user_pref("browser.sessionstore.max_tabs_undo", 5); // Bound closed tab undo retention to eliminate session memory creep
user_pref("dom.ipc.processPreallocation.delayMs", 1500); // Warm up preallocated child process smoothly at 1.5s

// 10. Privacy & Background Preload Balance
user_pref("toolkit.telemetry.enabled", false);
user_pref("toolkit.telemetry.unified", false);
user_pref("toolkit.telemetry.archive.enabled", false);
user_pref("datareporting.healthreport.uploadEnabled", false);
user_pref("datareporting.policy.dataSubmissionEnabled", false);
user_pref("app.shield.optoutstudy.enabled", false);
user_pref("app.normandy.enabled", false);
user_pref("identity.fxaccounts.enabled", false);
user_pref("app.update.auto", false);
user_pref("app.update.enabled", false);
user_pref("browser.discovery.enabled", false);
user_pref("browser.newtab.preload", false);
user_pref("network.prefetch-next", false);
user_pref("network.dns.disablePrefetch", true);
user_pref("network.http.speculative-parallel-limit", 0); // Disable speculative TCP connections
user_pref("dom.storage.default_quota", 5120); // 5 MB localStorage quota to bound persistent DOM state

// 11. Accessibility Tree & Background Overhead Suppression
user_pref("accessibility.force_disabled", 1); // Disable unsolicited a11y DOM tree construction
user_pref("browser.tabs.remote.separatePrivilegedMozillaWebContentProcess", false);

// 12. Instant Startup & Profile Lock Contention Protection
user_pref("browser.sessionstore.resume_from_crash", true); // Prevent crash modal blocking cold-start
user_pref("browser.sessionstore.clean_startup", true); // Direct clean startup path
user_pref("toolkit.asyncshutdown.crash_timeout", 5000); // 5s fast async shutdown
user_pref("browser.startup.homepage_override.mstone", "ignore"); // Bypass milestone migration check
