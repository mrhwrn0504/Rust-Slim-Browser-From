// =========================================================================
// Form Browser - High-Performance Balanced Profile Preferences (Gen 92)
// Ultra-Responsive (<150ms Launch), Zero-Jank, Borderless Lean Architecture
// =========================================================================

// 1. Language & Regional Settings
user_pref("browser.fixup.fallback-response-charset", "UTF-8");
user_pref("extensions.autoDisableScopes", 0);
user_pref("extensions.strictCompatibility", false);
user_pref("xpinstall.signatures.required", true);
user_pref("intl.locale.requested", "zh-CN");
user_pref("intl.locale.matchOS", false);

// 2. Geolocation: Prompt accurately on explicit user request, never unsolicited
user_pref("geo.enabled", true);
user_pref("geo.provider.ms-windows-location", true);
user_pref("permissions.default.geo", 0);

// 3. User Style Sheets & Visual Pipeline
user_pref("toolkit.legacyUserProfileCustomizations.stylesheets", true);
user_pref("svg.context-properties.content.enabled", true);
user_pref("layout.css.backdrop-filter.enabled", true);
user_pref("ui.prefersReducedMotion", 0);
user_pref("widget.windows.overlay-scrollbars.enabled", true);
user_pref("widget.non-native-theme.win.scrollbar.use-system-size", false);
user_pref("widget.non-native-theme.win11.scrollbar.force-overlay-style", true);
user_pref("widget.non-native-theme.win11.scrollbar.round-track", true);
user_pref("widget.non-native-theme.scrollbar.style", 5);
user_pref("widget.non-native-theme.scrollbar.size.override", 16);
user_pref("ui.systemUsesDarkTheme", 0);
user_pref("browser.theme.toolbar-theme", 1);
user_pref("browser.theme.content-theme", 1);
user_pref("layout.css.prefers-color-scheme.content-override", 1);

// 4. Hardware-Accelerated Video & Web Standards
user_pref("media.peerconnection.enabled", true);
user_pref("webgl.disabled", false);
user_pref("webgl.force-enabled", false); // Load ANGLE/WebGL lazily on demand instead of pre-allocating ~200MB at startup
user_pref("media.hardware-video-decoding.enabled", true);
user_pref("media.ffmpeg.vaapi.enabled", true);
user_pref("media.av1.enabled", true);
user_pref("media.videocontrols.picture-in-picture.video-toggle.enabled", true);

// 5. Process Topology & Site Isolation (Extreme Lean Multi-Process Architecture)
user_pref("dom.ipc.processCount", 1); // 1 shared content process keeps multi-tab RAM minimal
user_pref("dom.ipc.processCount.webIsolated", 1);
user_pref("dom.ipc.processCount.privilegedabout", 1);
user_pref("dom.ipc.processCount.extension", 1);
user_pref("dom.ipc.processCount.file", 1);
user_pref("dom.ipc.processPreallocation.enabled", false); // Do not pre-spawn idle tab process before visiting a site
user_pref("dom.ipc.processPreallocation.maxCount", 0);
user_pref("dom.ipc.processPrelaunch.enabled", false);
user_pref("dom.ipc.processPrelaunch.fission.number", 0);
user_pref("fission.autostart", false); // Single content process across tabs keeps multi-tab RAM minimal
user_pref("network.process.enabled", false); // Run networking in-process, saving standalone Socket process
user_pref("media.rdd-process.enabled", false); // Decode media in-process, eliminating standalone RDD process
user_pref("media.rdd-ffmpeg.enabled", false);
user_pref("media.utility-process.enabled", false); // Decode audio in-process without extra utility daemon
user_pref("media.allow-audio-non-utility", true); // Gecko 140+ opt-out of mandatory utility audio decoder process (~9MB)
user_pref("media.utility-ffmpeg.enabled", false);
user_pref("media.utility-wmf.enabled", false);
user_pref("media.utility-mfmediaengine.enabled", false);
user_pref("media.wmf.media-engine.enabled", 0); // Disable standalone mfMediaEngineCDM utility process (~7MB)
user_pref("dom.ipc.keepProcessesAlive.web", 0); // Immediately retire empty content processes
user_pref("dom.ipc.keepProcessesAlive.privilegedabout", 0); // Do not pin extra privilegedabout process in RAM
user_pref("dom.ipc.keepProcessesAlive.privilegedmozilla", 0);
user_pref("dom.ipc.keepProcessesAlive.extension", 0);
user_pref("dom.ipc.processPriorityManager.enabled", true); // Dynamic priority & memory management for background tabs
user_pref("dom.ipc.processPriorityManager.backgroundPerceivableGracePeriodMS", 1000);
user_pref("dom.workers.maxPerDomain", 4); // Bound max worker threads per origin
user_pref("browser.tabs.remote.warmup.enabled", true); // Use the built-in bounded tab warmup for responsive switching

user_pref("toolkit.crashreporter.enabled", false); // Disable crash helper and reporter processes
user_pref("browser.tabs.crashReporting.sendReport", false);
user_pref("browser.crashReports.unsubmittedCheck.enabled", false);
user_pref("browser.crashReports.unsubmittedCheck.autoSubmit2", false);

// 6. SpiderMonkey JavaScript JIT, WarpBuilder & 6ms GC Pacing
user_pref("javascript.options.ion", true);
user_pref("javascript.options.baselinejit", true);
user_pref("javascript.options.wasm", true);
user_pref("javascript.options.wasm_baselinejit", true);
user_pref("javascript.options.wasm_optimizing_jit", true);
user_pref("javascript.options.bytecode_cache", true); // Cache precompiled bytecode for web scripts
user_pref("dom.script_loader.bytecode_cache.enabled", true); // Zero-cost instant script execution on revisit
user_pref("javascript.options.discardSystemSource", true); // Free compiled chrome/system JS source strings from RAM
user_pref("javascript.options.mem.gc_compacting", true);
user_pref("javascript.options.mem.gc_per_zone", true);
user_pref("javascript.options.mem.gc_incremental_slice_ms", 6); // 6ms slice fits 144Hz/120Hz/60Hz frame budgets
user_pref("javascript.options.mem.gc_on_tab_switch", true); // Reclaim detached JS objects on tab switch
user_pref("dom.timeout.enable_budget_timer_throttling", true); // Budget JS timer execution for background tabs
user_pref("dom.timeout.background_throttling_max_budget", 20); // 20ms execution budget for dormant tabs
user_pref("dom.timeout.background_budget_regenerate_rate", 1); // 1ms regeneration per second
user_pref("dom.cycle_collector.incremental", true); // Incremental Cycle Collection for DOM lifecycle
user_pref("dom.cycle_collector.max_slice_time", 5); // 5ms max CC slice for 0-jank frame pacing
user_pref("javascript.options.compact_on_user_inactive", true);
user_pref("javascript.options.compact_on_user_inactive_delay", 5000); // Compact inactive JS zones after 5s idle
user_pref("javascript.options.gc_on_memory_pressure", true);
user_pref("javascript.options.mem.gc_balanced_heap_limits", true);
user_pref("javascript.options.mem.gc_allocation_threshold_mb", 2); // Trigger GC sooner without startup GC thrash
user_pref("javascript.options.mem.gc_malloc_threshold_base_mb", 4);
user_pref("javascript.options.mem.gc_urgent_threshold_mb", 2);
user_pref("javascript.options.mem.gc_low_frequency_heap_growth", 105);
user_pref("javascript.options.mem.gc_high_frequency_large_heap_growth", 110);
user_pref("javascript.options.mem.gc_high_frequency_small_heap_growth", 110);
user_pref("javascript.options.mem.high_frequency_heap_growth_max", 110); // Tighter heap growth bound
user_pref("javascript.options.mem.high_frequency_heap_growth_min", 102);
user_pref("javascript.options.mem.gc_small_heap_size_max_mb", 32);
user_pref("javascript.options.mem.gc_high_frequency_time_limit_ms", 500);
user_pref("javascript.options.mem.nursery.max_kb", 512); // 512KB ultra-lean nursery minimizes 2MB GC buffer retention
user_pref("javascript.options.mem.nursery.min_kb", 128);
user_pref("javascript.options.mem.nursery_eager_collection_timeout_ms", 400);
user_pref("javascript.options.mem.gc_max_helper_threads", 1);
user_pref("javascript.options.mem.gc_max_parallel_marking_threads", 1);
user_pref("layout.reflow.synthMouseMove", false); // Prevent synthetic mouse move reflows during DOM mutations
user_pref("javascript.options.mem.gc_min_empty_chunk_count", 0);
user_pref("memory.free_dirty_pages", true);
user_pref("memory.lazypurge.enable", false); // Return freed dirty jemalloc pages to Windows immediately
user_pref("memory.lazypurge.reuse_grace_period", 0);
user_pref("memory.phc.enabled", false); // Eliminate Probabilistic Heap Checker background overhead
user_pref("memory.ghost_window_timeout_seconds", 10); // Purge detached ghost windows 6x faster
user_pref("memory.memory_pressure_on_background", true);
user_pref("config.trim_on_minimize", true); // Immediately trim OS working set when minimized

// 7. Network & Search Pipeline Optimization (Fast China DNS/TLS, Zero Hang)
user_pref("network.ssl_tokens_cache_capacity", 512);
user_pref("network.dnsCacheEntries", 256);
user_pref("network.dnsCacheExpiration", 1800); // 30 min fast DNS cache
user_pref("network.dns.disablePrefetch", false); // Keep fast DNS pre-resolution for search
user_pref("network.dns.disableIPv6", true); // Prevent 5-10s IPv6 DNS fallback stalls on dual-stack CN sites
user_pref("network.trr.mode", 5); // Use local system DNS immediately (no remote DoH roundtrip stall)
user_pref("security.OCSP.enabled", 0); // Eliminate 5-15s TLS OCSP handshake stalls per domain
user_pref("security.OCSP.require", false);
user_pref("network.http.keep-alive.timeout", 115); // Keep persistent HTTPS/HTTP2 sockets warm for instant loads
user_pref("network.http.http3.enabled", false); // Bypass QUIC/UDP firewall/ISP timeout fallback on CN sites
user_pref("network.http.pipelining", false);
user_pref("nglayout.initialpaint.delay", 0); // Render incoming page bytes immediately without 250ms hold
user_pref("nglayout.initialpaint.delay_in_oopif", 0);
user_pref("content.interrupt.parsing", true); // Keep UI & scroll responsive during heavy HTML parse
user_pref("content.notify.interval", 50000); // 50ms progressive layout flush renders pages visibly faster
user_pref("network.buffer.cache.count", 16);
user_pref("network.buffer.cache.size", 16384);
user_pref("network.http.speculative-parallel-limit", 12); // Fast parallel resource fetches
user_pref("network.prefetch-next", false); // Disable heavy predictive background page prefetching
user_pref("network.predictor.enabled", false); // Disable CPU/RAM predicting engine
user_pref("network.http.max-connections", 160);
user_pref("network.http.max-persistent-connections-per-server", 10);
user_pref("image.mem.decode_bytes_at_a_time", 65536); // Fast progressive decode chunks

// 8. Retained Display Lists & Parallel Stylo Multi-Core CSS Matching
user_pref("layout.display-list.retain", true); // RDL: Only rebuild mutated display items
user_pref("layout.display-list.retain.chrome", true);
user_pref("layout.css.servo.parallel-element-styling", true); // Parallel multi-threaded CSS restyling
user_pref("layout.css.stylesheet-cache.timeout_ms", 3000); // Release shared CSS stylesheet cache after 3s instead of 15s

// 9. GPU Compositing, WebRender & APZ Momentum Scrolling (In-Process Hardware D3D11 WR: -150MB & Faster Cold Boot)
user_pref("layers.gpu-process.enabled", false); // Avoid 240-300MB duplicate GPU process while retaining hardware WR
user_pref("layers.acceleration.force-enabled", true);
user_pref("layers.acceleration.disabled", false);
user_pref("gfx.webrender.all", true);
user_pref("gfx.webrender.software", false);
user_pref("webgl.out-of-process", false);
user_pref("gfx.webrender.compositor", false);
user_pref("gfx.webrender.compositor.force-enabled", false);
user_pref("gfx.webrender.compositor.surface-pool-size", 4);
user_pref("gfx.webrender.triple-buffering.enabled", false); // Double-buffer instead of triple-buffer saves swapchain/target RAM
user_pref("gfx.webrender.picture-caching", true);
user_pref("gfx.webrender.threaded-present", false);
user_pref("gfx.webrender.render-backend-thread-count", 1);
user_pref("gfx.webrender.worker-thread-local-arena", false);
user_pref("widget.windows.high-priority-compositor", false);
user_pref("gfx.webrender.max-shared-surface-size", 1024);
user_pref("gfx.content.skia-font-cache-size", 2); // Bound Skia glyph cache to 2MB per process
user_pref("gfx.canvas.max-size", 2048);
user_pref("gfx.webrender.max-cached-texture-bytes", 524288);
user_pref("gfx.canvas.accelerated", false); // Avoid ~340MB in-process Intel D3D11/DXGI Canvas heap commit
user_pref("gfx.canvas.accelerated.cache-size", 2);
user_pref("widget.windows.window_occlusion_tracking.enabled", true);
user_pref("gfx.font_rendering.cleartype_params.rendering_mode", 5); // Crisp hardware DirectWrite ClearType
user_pref("gfx.font_rendering.directwrite.use_gdi_table_loading", false); // Pure DirectWrite table loading
user_pref("layout.frame_rate", -1); // Auto-sync with display refresh rate (60Hz/120Hz/144Hz/240Hz)
user_pref("media.decoder.skip-to-keyframe", true); // Drop non-keyframe backlog on heavy media streams
user_pref("media.suspend-bkgnd-video.enabled", true); // Auto-suspend background tab video decode
user_pref("gfx.webrender.precache-shaders", false); // Faster cold startup without upfront shader-cache stall

user_pref("general.smoothScroll", true);
user_pref("general.smoothScroll.msdPhysics.enabled", true);
user_pref("general.smoothScroll.msdPhysics.continuousAccelerationMaxMS", 400);
user_pref("general.smoothScroll.msdPhysics.motionBeginSpringConstant", 400);
user_pref("general.smoothScroll.msdPhysics.regularSpringConstant", 350);
user_pref("general.smoothScroll.mouseWheel.durationMinMS", 100);
user_pref("general.smoothScroll.mouseWheel.durationMaxMS", 260);
user_pref("apz.overscroll.enabled", true); // Fluid elastic overscroll bounce
user_pref("apz.frame_delay.enabled", false); // 0-frame input dispatch latency
user_pref("apz.paint_skipping.enabled", true); // Compositor pans immediately without waiting for content paint
user_pref("apz.wr.combined_scroll_transforms", true); // Fuse WebRender scroll transforms for zero-lag GPU execution
user_pref("layout.css.scroll-anchoring.enabled", true); // Eliminate layout shifts during dynamic DOM loading
user_pref("layout.css.scroll-behavior.spring-constant", 250);

// 10. Fast-Load Lean Cache Bounds (Eliminates re-decode & thrash during page load)
user_pref("browser.cache.disk.enable", true);
user_pref("browser.cache.offline.enable", false);
user_pref("network.http.rcwn.enabled", false);
user_pref("dom.push.enabled", false); // Disable persistent background WebPush service & socket
user_pref("browser.cache.disk.smart_size.enabled", false); // Enforce exact 32 MB SSD cache for lean index in RAM
user_pref("browser.cache.disk.capacity", 32768); // 32 MB SSD disk cache (minimal index in RAM)
user_pref("browser.cache.disk.max_chunks_memory_usage", 1024); // Bound SSD cache chunk index in RAM to 1MB
user_pref("browser.cache.disk.metadata_memory_limit", 64); // 64KB metadata index cap
user_pref("browser.cache.disk.preload_chunk_count", 1);
user_pref("browser.cache.memory.enable", true);
user_pref("browser.cache.memory.capacity", 512); // 512KB ultra-lean RAM cache (backed by 32 MB SSD disk cache)
user_pref("browser.cache.memory.max_entry_size", 512);
user_pref("browser.sessionhistory.max_total_viewers", 0); // Do not pin full prior DOM trees in bfcache RAM
user_pref("browser.sessionhistory.max_entries", 2);
user_pref("media.memory_cache_max_size", 512);
user_pref("media.memory_caches_combined_limit_kb", 1024);
user_pref("media.cache_readahead_limit", 8);
user_pref("media.cache_resume_threshold", 4);
user_pref("image.mem.max_decoded_image_kb", 1024); // 1 MB ultra-lean decoded-image cache
user_pref("image.mem.surfacecache.max_size_kb", 512);
user_pref("image.mem.surfacecache.min_expiration_ms", 2000);
user_pref("image.mem.shared.unmap.force-enabled", true); // Unmap idle shared decoded image surfaces promptly
user_pref("image.mem.shared.unmap.min_expiration_ms", 2000);
user_pref("image.mem.shared.unmap.min_threshold_kb", 128);
user_pref("image.mem.discardable", true);
user_pref("image.mem.animated.discardable", true);
user_pref("image.mem.min_discard_timeout_ms", 1500);
user_pref("dom.storage.default_quota", 5120);
user_pref("places.history.expiration.max_pages", 1000);

// 11. Intelligent Tab Lifecycle & Session I/O Optimization
user_pref("browser.tabs.unloadOnLowMemory", true);
user_pref("browser.tabs.remote.unloadOnLowMemory", true);
user_pref("browser.tabs.lowMemoryPercentThreshold", 55); // Proactive background tab hibernation
user_pref("browser.tabs.min_inactive_duration_before_unload", 15000); // Hibernate idle background tabs after 15s on low memory
user_pref("browser.tabs.loadInBackground", true);
user_pref("browser.tabs.loadBookmarksInBackground", true);
user_pref("browser.tabs.remote.cooperativeStreamedProcessing", true);
user_pref("browser.sessionstore.restore_on_demand", true);
user_pref("browser.sessionstore.restore_pinned_tabs_on_demand", true);
user_pref("browser.tabs.warnOnClose", false);
user_pref("browser.tabs.warnOnCloseOtherTabs", false);
user_pref("browser.tabs.closeWindowWithLastTab", false);
user_pref("browser.warnOnQuit", false);
user_pref("browser.warnOnQuitShortcut", false);
user_pref("browser.download.autohideButton", false);
user_pref("extensions.unifiedExtensions.button.always_show", true);
user_pref("pdfjs.disabled", false);
user_pref("pdfjs.enableScripting", false);
user_pref("reader.parse-on-load.enabled", true);
user_pref("extensions.formautofill.addresses.enabled", false);
user_pref("extensions.formautofill.creditCards.enabled", false);
user_pref("signon.rememberSignons", true);
user_pref("browser.low_commit.memory_saver.enabled", true);
user_pref("browser.low_commit.memory_saver.threshold_mb", 512);
user_pref("browser.low_commit_space_threshold_mb", 4096);
user_pref("dom.suspend_inactive.enabled", true);
user_pref("dom.min_background_timeout_value", 10000); // Throttle inactive background tab JS timers to 10s intervals to prevent page-fault rebound
user_pref("browser.sessionstore.interval", 60000); // 60s session save interval
user_pref("browser.sessionstore.dom_storage_saving_interval", 30000);
user_pref("browser.sessionstore.max_tabs_undo", 3);
user_pref("browser.sessionstore.max_windows_undo", 1);
user_pref("browser.sessionstore.max_serialize_back", 3);
user_pref("browser.sessionstore.max_serialize_forward", 1);
user_pref("browser.urlbar.maxRichResults", 6); // Faster address bar dropdown & lower Places RAM
user_pref("browser.urlbar.speculativeConnect.enabled", false); // Avoid speculative TCP sockets on urlbar typing
user_pref("dom.serviceWorkers.idle_timeout", 10000); // Retire idle service workers after 10s
user_pref("browser.places.interactions.enabled", false); // Stop background Places interaction SQLite writes
user_pref("browser.pagethumbnails.capturing_disabled", true); // Disable thumbnail screenshot captures

// 12. Telemetry, Unused ML/AI & Background Overhead Suppression
user_pref("toolkit.telemetry.enabled", false);
user_pref("toolkit.telemetry.unified", false);
user_pref("toolkit.telemetry.archive.enabled", false);
user_pref("datareporting.healthreport.uploadEnabled", false);
user_pref("datareporting.policy.dataSubmissionEnabled", false);
user_pref("app.shield.optoutstudy.enabled", false);
user_pref("app.normandy.enabled", false);
user_pref("identity.fxaccounts.enabled", false);
user_pref("services.sync.enabled", false);
user_pref("extensions.pocket.enabled", false);
user_pref("browser.ml.enable", false); // Disable background local ML inference runtime
user_pref("browser.ml.chat.enabled", false);
user_pref("browser.ml.chat.menu", false);
user_pref("browser.ml.chat.page", false);
user_pref("browser.ml.chat.shortcuts", false);
user_pref("browser.ml.chat.sidebar", false);
user_pref("browser.ml.linkPreview.enabled", false);
user_pref("browser.tabs.groups.smart.enabled", false);
user_pref("browser.tabs.groups.smart.userEnabled", false);
user_pref("browser.aiwindow.enabled", false);
user_pref("browser.smartwindow.enabled", false);
user_pref("browser.smartwindow.autoTabGrouping.enabled", false);
user_pref("browser.smartwindow.autoTabGrouping.preloadModels", false);
user_pref("browser.smartwindow.agent.enabled", false);
user_pref("browser.smartwindow.agent.toolbar.enabled", false);
user_pref("browser.smartwindow.smartformfill.enabled", false);
user_pref("browser.smartwindow.resumeActivity.enabled", false);
user_pref("browser.smartwindow.resumeCards.enabled", false);
user_pref("browser.smartwindow.sidebar.openByDefault", false);
user_pref("browser.backup.enabled", false);
user_pref("browser.backup.archive.enabled", false);
user_pref("browser.backup.restore.enabled", false);
user_pref("browser.promo.relay.enabled", false);
user_pref("browser.urlbar.quicksuggest.enabled", false);
user_pref("browser.urlbar.quicksuggest.online.enabled", false);
user_pref("browser.urlbar.quicksuggest.rustEnabled", false);
user_pref("browser.urlbar.quicksuggest.mlEnabled", false);
user_pref("browser.urlbar.suggest.trending", false);
user_pref("browser.urlbar.suggest.weather", false);
user_pref("browser.urlbar.suggest.sports", false);
user_pref("browser.urlbar.suggest.yelp", false);
user_pref("browser.urlbar.suggest.amp", false);
user_pref("browser.urlbar.suggest.mdn", false);
user_pref("browser.urlbar.suggest.addons", false);
user_pref("browser.urlbar.suggest.wikipedia", false);
user_pref("browser.translations.enable", false); // Disable redundant heavy WASM offline translator (user has translate extension)
user_pref("browser.translations.automaticallyPopup", false);
user_pref("browser.translations.select.enable", false);
user_pref("browser.translations.quickAction.enabled", false);
user_pref("browser.ipProtection.enabled", false); // Disable background Mozilla VPN/IPProtection module tree
user_pref("browser.ipProtection.features.autoStart", false);
user_pref("browser.ipProtection.autoStartEnabled", false);
user_pref("browser.ipProtection.autoRestoreEnabled", false);
user_pref("app.update.auto", false);
user_pref("app.update.enabled", false);
user_pref("extensions.update.enabled", false);
user_pref("browser.search.update", false);
user_pref("browser.safebrowsing.malware.enabled", false);
user_pref("browser.safebrowsing.phishing.enabled", false);
user_pref("browser.safebrowsing.downloads.enabled", false);
user_pref("privacy.trackingprotection.enabled", false);
user_pref("privacy.trackingprotection.pbmode.enabled", false);
user_pref("urlclassifier.malwareTable", "");
user_pref("urlclassifier.phishTable", "");
user_pref("urlclassifier.trackingTable", "");
user_pref("urlclassifier.trackingAnnotationTable", "");
user_pref("urlclassifier.trackingWhitelistTable", "");
user_pref("urlclassifier.trackingAnnotationWhitelistTable", "");
user_pref("browser.discovery.enabled", false);
user_pref("network.captive-portal-service.enabled", false); // Eliminate unsolicited captive portal HTTP pings on startup
user_pref("network.connectivity-service.enabled", false); // Eliminate background connectivity HTTP probes
user_pref("browser.region.network.url", ""); // Disable unsolicited regional JSON HTTP fetch at boot
user_pref("extensions.getAddons.cache.enabled", false); // Disable startup AMO metadata fetch
user_pref("services.settings.server", ""); // Prevent 16MB remote-settings IDB bloat & startup stall
user_pref("services.settings.poll_interval", 31536000);
user_pref("services.blocklist.update_enabled", false);
user_pref("extensions.blocklist.enabled", false);
user_pref("security.remote_settings.crlite_filters.enabled", false);
user_pref("security.remote_settings.intermediates.enabled", false);
user_pref("accessibility.force_disabled", 1); // Disable unsolicited a11y DOM tree construction
user_pref("browser.tabs.remote.separatePrivilegedMozillaWebContentProcess", false); // Fold static start page into shared process to save ~67MB
user_pref("browser.tabs.remote.separatePrivilegedContentProcess", false);

// 13. Instant Win32 Startup (<150ms Pop-up) & Search Engine Homepage
user_pref("browser.startup.page", 1); // 1 = Load clean Form start page (about:home)
user_pref("browser.startup.homepage", "about:home"); // Built-in fast dark start page with Bing China & shortcuts
user_pref("browser.newtabpage.enabled", true); // Enable clean search new tab page
user_pref("browser.newtabpage.disableNewTabAsAddon", true); // Custom blanktab/startpage needs no newtab WebExtension background page
user_pref("browser.startup.homepage.abouthome_cache.enabled", false);
user_pref("browser.newtab.preload", false); // Static startpage (<5KB) opens instantly without holding a spare preloaded DOM
user_pref("browser.newtabpage.activity-stream.aboutHome.enabled", true);
user_pref("browser.newtabpage.activity-stream.showSearch", true);
user_pref("browser.newtabpage.activity-stream.feeds.topsites", false); // Static startpage renders 6 shortcuts natively; kills RankShortcuts worker
user_pref("browser.newtabpage.activity-stream.feeds.system.topsites", false);
user_pref("browser.newtabpage.activity-stream.feeds.system.telemetry", false);
user_pref("browser.newtabpage.activity-stream.feeds.favicon", false);
user_pref("browser.topsites.useRemoteSetting", false);
user_pref("browser.topsites.contile.enabled", false);
user_pref("browser.newtabpage.activity-stream.topSitesRows", 1);
user_pref("browser.newtabpage.activity-stream.includeBookmarks", false);
user_pref("browser.newtabpage.activity-stream.feeds.section.highlights", false);
user_pref("browser.newtabpage.activity-stream.discoverystream.enabled", false);
user_pref("browser.newtabpage.activity-stream.feeds.snippets", false);
user_pref("browser.newtabpage.activity-stream.feeds.section.topstories", false);
user_pref("browser.newtabpage.activity-stream.feeds.weatherfeed", false);
user_pref("browser.newtabpage.activity-stream.feeds.telemetry", false);
user_pref("browser.newtabpage.activity-stream.showSponsored", false);
user_pref("browser.newtabpage.activity-stream.showSponsoredTopSites", false);
user_pref("browser.toolbars.bookmarks.visibility", "never");
user_pref("extensions.langpacks.signatures.required", false);
user_pref("browser.urlbar.placeholderName", "Bing");
user_pref("browser.urlbar.placeholderName.private", "Bing");
user_pref("browser.search.defaultenginename", "Bing");
user_pref("browser.search.order.1", "Bing");
user_pref("browser.search.suggest.enabled", true);
user_pref("browser.urlbar.suggest.searches", true);
user_pref("browser.urlbar.suggest.engines", true);
user_pref("browser.urlbar.showSearchSuggestionsFirst", true);
user_pref("browser.sessionstore.resume_from_crash", true); // Preserve session recovery after a crash
user_pref("browser.sessionstore.clean_startup", true); // Direct clean startup path
user_pref("toolkit.asyncshutdown.crash_timeout", 5000); // 5s fast async shutdown
user_pref("browser.startup.homepage_override.mstone", "ignore"); // Bypass milestone migration check
user_pref("browser.startup.blankWindow", true); // Instant Native Win32 ShowWindow (<150ms)
user_pref("browser.startup.preXulSkeletonUI.enabled", false); // Eliminate skeleton UI handoff stall

user_pref("browser.shell.checkDefaultBrowser", false);
