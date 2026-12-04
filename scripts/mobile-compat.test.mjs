import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import vm from "node:vm";

const source = readFileSync(new URL("../web/mobile-compat.js", import.meta.url), "utf8");
const context = vm.createContext({});
vm.runInContext(source, context);
const { visibleViewport, browserSupport, showStartupFailure } = context.__rswMobileCompat;
const plain = (value) => JSON.parse(JSON.stringify(value));

function browser({ wasm = WebAssembly, gl = true, gpu = false, secure = true } = {}) {
  let released = false;
  return {
    WebAssembly: wasm,
    isSecureContext: secure,
    navigator: { gpu: gpu ? {} : undefined },
    document: {
      createElement: () => ({
        getContext: () => gl ? {
          getExtension: () => ({ loseContext() { released = true; } }),
        } : null,
      }),
    },
    get released() { return released; },
  };
}

test("Android keyboard uses the visible height, not the larger layout viewport", () => {
  assert.deepEqual(plain(visibleViewport({
    innerWidth: 412, innerHeight: 915,
    document: { documentElement: { clientWidth: 412, clientHeight: 915 } },
    visualViewport: { width: 412, height: 423, offsetLeft: 0, offsetTop: 0 },
  })), { width: 412, height: 423, left: 0, top: 0 });
});

test("rotation, browser toolbar expansion and keyboard dismissal follow the latest dimensions", () => {
  const win = { innerWidth: 412, innerHeight: 915,
    visualViewport: { width: 412, height: 823 } };
  assert.equal(visibleViewport(win).height, 823);
  win.visualViewport = { width: 915, height: 360 };
  assert.equal(visibleViewport(win).width, 915);
  assert.equal(visibleViewport(win).height, 360);
  win.visualViewport = { width: 412, height: 915 };
  assert.equal(visibleViewport(win).height, 915);
});

test("visual viewport offsets track keyboard-driven panning", () => {
  assert.deepEqual(plain(visibleViewport({
    visualViewport: { width: 393.25, height: 380.5, offsetLeft: 2, offsetTop: 190 },
  })), { width: 393.25, height: 380.5, left: 2, top: 190 });
});

test("missing or transiently invalid visualViewport falls back safely", () => {
  assert.deepEqual(plain(visibleViewport({ innerWidth: 800, innerHeight: 600 })),
    { width: 800, height: 600, left: 0, top: 0 });
  assert.equal(visibleViewport({ innerHeight: 600, visualViewport: { height: 0 } }).height, 600);
  assert.equal(visibleViewport({ innerHeight: 600, visualViewport: { height: NaN } }).height, 600);
  assert.equal(visibleViewport({ document: { documentElement: { clientHeight: 700 } } }).height, 700);
});

test("real WebAssembly validates SIMD and standard try_table probe modules", () => {
  const win = browser();
  const result = browserSupport(win);
  assert.equal(result.webassembly, true);
  assert.equal(result.simd, true);
  assert.equal(result.exceptions, true);
  assert.equal(result.supported, true);
  assert.equal(win.released, true, "temporary graphics context is released");
});

test("WebGL2 works without WebGPU, including HTTP local-network pages", () => {
  const result = browserSupport(browser({ secure: false }));
  assert.equal(result.supported, true);
  assert.equal(result.webgpu, false);
});

test("WebGPU API on HTTPS is a candidate, not a verified graphics adapter", () => {
  const result = browserSupport(browser({ gl: false, gpu: true }));
  assert.equal(result.supported, true);
  assert.equal(result.webgl2, false);
  assert.equal(result.webgpu, true);
});

test("an insecure page cannot count on WebGPU", () => {
  const result = browserSupport(browser({ gl: false, gpu: true, secure: false }));
  assert.equal(result.supported, false);
  assert.deepEqual(plain(result.missing), ["WebGL2 or WebGPU graphics"]);
});

test("missing WebAssembly and graphics produce explicit reasons", () => {
  const win = browser({ gl: false });
  delete win.WebAssembly;
  assert.deepEqual(plain(browserSupport(win).missing), ["WebAssembly", "WebGL2 or WebGPU graphics"]);
});

test("legacy EH without try_table is rejected even if WebAssembly.Tag exists", () => {
  const result = browserSupport(browser({ wasm: {
    Tag: class {},
    validate: (bytes) => !bytes.includes(0x1f),
  } }));
  assert.equal(result.supported, false);
  assert.deepEqual(plain(result.missing), ["standard WebAssembly exceptions (try_table)"]);
});

test("disabled GPU policies and broken feature probes cannot crash preflight", () => {
  const win = browser({ wasm: { validate() { throw new Error("disabled"); } } });
  win.document.createElement = () => { throw new Error("GPU blocked"); };
  const result = browserSupport(win);
  assert.equal(result.supported, false);
  assert.equal(result.webgl2, false);
});

test("failure feedback uses textContent, remains actionable, and has an alert role", () => {
  const nodes = [];
  const overlay = { replaceChildren(node) { this.child = node; } };
  const doc = {
    getElementById: () => overlay,
    createElement(tag) {
      const node = { tag, attrs: {}, children: [],
        setAttribute(key, value) { this.attrs[key] = value; },
        append(...children) { this.children.push(...children); } };
      nodes.push(node);
      return node;
    },
  };
  showStartupFailure({ document: doc, isSecureContext: true }, "Unsupported", "<script>unsafe</script>");
  assert.equal(overlay.child.attrs.role, "alert");
  assert.equal(nodes[2].textContent, "<script>unsafe</script>");
  assert.match(nodes[3].textContent, /up-to-date Chrome/);
  assert.match(nodes[4].textContent, /secure browser context/);
});

function bootBrowser(options) {
  const win = browser(options);
  const handlers = new Map();
  const overlay = { replaceChildren(node) { this.child = node; } };
  const createCanvas = win.document.createElement;
  win.document.getElementById = () => overlay;
  win.document.createElement = (tag) => tag === "canvas" ? createCanvas() : {
    attrs: {}, children: [],
    setAttribute(key, value) { this.attrs[key] = value; },
    append(...children) { this.children.push(...children); },
  };
  win.addEventListener = (name, handler) => handlers.set(name, handler);
  vm.runInNewContext(source, { window: win });
  return { win, handlers, overlay };
}

test("capability result is available before DOMContentLoaded and WASM startup", () => {
  const { win, handlers, overlay } = bootBrowser({ gl: false });
  assert.equal(win.__rswBrowserSupport.supported, false);
  assert.equal(overlay.child, undefined);
  handlers.get("DOMContentLoaded")();
  assert.equal(overlay.child.children[0].textContent, "This browser cannot start Nyxstudio");
});

test("top-level module errors and rejected WASM promises replace the spinner", () => {
  for (const name of ["error", "unhandledrejection"]) {
    const { handlers, overlay } = bootBrowser();
    const error = { name: "CompileError", message: "invalid binary" };
    handlers.get(name)(name === "error" ? { error } : { reason: error });
    assert.equal(overlay.child.children[0].textContent, "Nyxstudio could not load");
  }
});

test("unrelated errors do not overwrite boot UI or an existing preflight failure", () => {
  const { handlers, overlay } = bootBrowser();
  handlers.get("error")({ error: new Error("unrelated application error") });
  assert.equal(overlay.child, undefined);
  const failed = bootBrowser({ gl: false });
  failed.handlers.get("DOMContentLoaded")();
  const original = failed.overlay.child;
  failed.handlers.get("error")({ error: { name: "CompileError" } });
  assert.equal(failed.overlay.child, original);
});

test("the real shell loads copied helper and wires visible dimensions", () => {
  const html = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
  assert.match(html, /data-trunk rel="copy-file" href="mobile-compat\.js"/);
  assert.match(html, /<script src="\.\/mobile-compat\.js"><\/script>/);
  assert.match(html, /__rswMobileCompat\.visibleViewport\(window\)/);
  assert.match(html, /interactive-widget=resizes-content/);
  assert.match(html, /touch-action: pan-y/);
});
