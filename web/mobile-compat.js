/* Browser-only helpers shared by the web shell and its Node regression tests. */
(() => {
  "use strict";

  const positive = (value) => Number.isFinite(value) && value > 0;
  const firstPositive = (...values) => values.find(positive) || 1;

  function visibleViewport(win) {
    const vv = win.visualViewport;
    const doc = win.document?.documentElement;
    // Android's keyboard usually shrinks visualViewport, not the layout
    // viewport. Taking the maximum of the two hides the editor behind it.
    return {
      width: firstPositive(vv?.width, win.innerWidth, doc?.clientWidth),
      height: firstPositive(vv?.height, win.innerHeight, doc?.clientHeight),
      left: positive(vv?.offsetLeft) ? vv.offsetLeft : 0,
      top: positive(vv?.offsetTop) ? vv.offsetTop : 0,
    };
  }

  function supportsModule(wasm, body) {
    try {
      // One () -> () function; the body includes its local-declaration count.
      return wasm.validate(new Uint8Array([
        0, 97, 115, 109, 1, 0, 0, 0,
        1, 4, 1, 96, 0, 0,
        3, 2, 1, 0,
        10, body.length + 2, 1, body.length, ...body,
      ]));
    } catch {
      return false;
    }
  }

  function browserSupport(win) {
    const wasm = win.WebAssembly;
    const webassembly = typeof wasm?.validate === "function";
    // Match .cargo/config.toml SIMD and Luau's standard Wasm EH/try_table
    // requirement. Checking WebAssembly.Tag alone accepts legacy-EH browsers.
    const simd = webassembly && supportsModule(wasm, [
      0, 0xfd, 0x0c, ...Array(16).fill(0), 0x1a, 0x0b,
    ]);
    const exceptions = webassembly && supportsModule(wasm, [
      0, 0x1f, 0x40, 0, 0x0b, 0x0b,
    ]);
    let webgl2 = false;
    try {
      const gl = win.document.createElement("canvas").getContext("webgl2");
      webgl2 = !!gl;
      // A temporary probe must not consume a mobile GPU context indefinitely.
      gl?.getExtension("WEBGL_lose_context")?.loseContext();
    } catch { /* GPU access can be disabled by browser policy. */ }
    // Presence is not proof of a usable adapter; eframe verifies that at boot.
    const webgpu = !!(win.isSecureContext && win.navigator?.gpu);
    const missing = [];
    if (!webassembly) missing.push("WebAssembly");
    else {
      if (!simd) missing.push("WebAssembly SIMD");
      if (!exceptions) missing.push("standard WebAssembly exceptions (try_table)");
    }
    if (!webgl2 && !webgpu) missing.push("WebGL2 or WebGPU graphics");
    return { supported: missing.length === 0, webassembly, simd, exceptions, webgl2, webgpu, missing };
  }

  function showStartupFailure(win, title, detail) {
    const doc = win.document;
    const overlay = doc.getElementById("loading_overlay");
    if (!overlay) return;
    const box = doc.createElement("section");
    box.className = "error-box";
    box.setAttribute("role", "alert");
    const heading = doc.createElement("h2");
    heading.textContent = title;
    const text = doc.createElement("p");
    text.textContent = detail;
    const help = doc.createElement("p");
    help.textContent = "On Android, open this page in an up-to-date Chrome browser rather than an in-app browser. Update Android System WebView if you must use an embedded browser. If graphics remain unavailable, try another device. Experimental browser flags are not required.";
    const secure = doc.createElement("p");
    secure.textContent = win.isSecureContext
      ? "This page is using a secure browser context."
      : "Use an HTTPS address for WebGPU. WebGL2 may still work over HTTP on a trusted local network.";
    box.append(heading, text, help, secure);
    overlay.replaceChildren(box);
  }

  globalThis.__rswMobileCompat = { visibleViewport, browserSupport, showStartupFailure };
  if (typeof window === "undefined" || !window.document) return;

  // Compute this before Trunk's deferred module runs. Rust can then stop
  // before loading assets on unsupported devices, while DOM rendering waits
  // until the loading overlay exists.
  const support = browserSupport(window);
  window.__rswBrowserSupport = support;
  const preflightFailed = !support.supported;
  window.addEventListener("DOMContentLoaded", () => {
    if (preflightFailed) {
      showStartupFailure(window, "This browser cannot start Nyxstudio", `Missing support: ${support.missing.join(", ")}.`);
    }
  }, { once: true });

  // Trunk's loader can fail before Rust's panic hook is installed (e.g. a
  // stale WASM download or an older embedded Android WebView). Never leave a
  // permanent spinner, and never treat unrelated runtime promises as boot errors.
  const onStartupError = (error) => {
    if (preflightFailed || !window.document.getElementById("loading_overlay")) return;
    const name = error?.name || "";
    const message = String(error?.message || error || "");
    if (name === "CompileError" || name === "LinkError" || /(?:wasm|webassembly).*(?:fetch|compile|instantiate|load)|(?:fetch|compile|instantiate|load).*\bwasm\b/i.test(message)) {
      showStartupFailure(window, "Nyxstudio could not load", "The WebAssembly editor could not be loaded. Check your connection and refresh the page. If it keeps failing, update your browser or try another device.");
    }
  };
  window.addEventListener("unhandledrejection", (event) => onStartupError(event.reason));
  // Rejected top-level await in Trunk's module is an ErrorEvent, not
  // necessarily an unhandled promise rejection.
  window.addEventListener("error", (event) => onStartupError(event.error));
})();
