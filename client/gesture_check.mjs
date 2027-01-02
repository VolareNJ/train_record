import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const html = readFileSync(new URL("./index.html", import.meta.url), "utf8");
const source = html.match(/<script>([\s\S]*?)<\/script>/)[1];

class FakeEvent {
  constructor(type, init = {}, trusted = false) {
    Object.assign(this, {
      type, bubbles: false, cancelable: false, defaultPrevented: false,
      propagationStopped: false, isTrusted: trusted
    }, init);
    this.type = type;
    this.isTrusted = trusted;
  }
  preventDefault() { if (this.cancelable) this.defaultPrevented = true; }
  stopPropagation() { this.propagationStopped = true; }
}

const makeEnv = (options = {}) => {
  let clock = 0;
  let nextFrame = 0;
  const frames = new Map();
  const docListeners = [];
  const windowListeners = [];
  const events = [];
  const stats = { focus: 0 };
  const reduced = { matches: Boolean(options.reduced) };
  const storage = new Map(Object.entries(options.storage ?? {}));

  class HTMLCanvasElement {
    constructor() {
      this.style = { cursor: "" };
      this.isConnected = true;
    }
    setAttribute() {}
    getBoundingClientRect() { return { top: 0, left: 0, width: 400, height: 800 }; }
    focus() {}
    dispatchEvent(event) { return !dispatchCanvas(event).defaultPrevented; }
  }
  const element = () => ({
    style: {}, classList: { toggle() {} },
    querySelector: () => element(), animate: () => ({ cancel() {} })
  });
  const canvas = new HTMLCanvasElement();
  const input = {
    style: {}, value: "", addEventListener() {}, focus() { stats.focus++; }
  };
  const documentTarget = {
    documentElement: { style: {} },
    body: { appendChild() {} },
    hidden: false,
    activeElement: null,
    getElementById() { return element(); },
    querySelector(selector) { return selector === "canvas" ? canvas : null; },
    createElement() { return input; },
    addEventListener(type, fn, opts) {
      docListeners.push({ type, fn, capture: typeof opts === "boolean" ? opts : Boolean(opts?.capture) });
    }
  };
  const windowTarget = {
    innerHeight: 800,
    devicePixelRatio: options.dpr ?? 1,
    matchMedia: query => query.includes("prefers-reduced-motion") ? reduced : { matches: false },
    visualViewport: { height: 800, scale: 1, addEventListener() {} },
    localStorage: {
      getItem: key => storage.get(key) ?? null,
      setItem: (key, value) => storage.set(key, String(value))
    },
    addEventListener(type, fn) { windowListeners.push({ type, fn }); }
  };

  const deliver = (list, event, capture) => {
    for (const entry of [...list]) {
      if (entry.type !== event.type) continue;
      if (capture !== undefined && entry.capture !== capture) continue;
      entry.fn(event);
      if (event.propagationStopped) return true;
    }
    return false;
  };
  const prepare = (event, target) => {
    event.target = target;
    if (event.timeStamp === undefined) event.timeStamp = clock;
    events.push(event);
  };
  function dispatchCanvas(event) {
    prepare(event, canvas);
    if (!deliver(docListeners, event, true)) deliver(docListeners, event, false);
    return event;
  }
  function dispatchDocument(event) {
    prepare(event, documentTarget);
    deliver(docListeners, event);
    return event;
  }
  function dispatchWindow(event) {
    prepare(event, windowTarget);
    deliver(windowListeners, event);
    return event;
  }
  const trusted = (type, init = {}) =>
    new FakeEvent(type, { bubbles: true, cancelable: true, ...init }, true);

  vm.runInNewContext(source, {
    window: windowTarget, document: documentTarget,
    localStorage: windowTarget.localStorage, navigator: {},
    performance: { now: () => clock },
    requestAnimationFrame(callback) {
      const id = ++nextFrame;
      frames.set(id, callback);
      return id;
    },
    cancelAnimationFrame(id) { frames.delete(id); },
    setTimeout: () => 1, clearTimeout() {}, AbortController,
    PointerEvent: FakeEvent, WheelEvent: FakeEvent, KeyboardEvent: FakeEvent,
    HTMLCanvasElement
  }, { filename: "client/index.html#script" });

  return {
    window: windowTarget, document: documentTarget, canvas, events, stats,
    setTime(ms) { clock = ms; },
    frame(dt) {
      clock += dt;
      const pending = [...frames.entries()];
      frames.clear();
      for (const [, callback] of pending) callback(clock);
    },
    pending() { return frames.size; },
    pointer(type, init = {}) {
      return trusted(type, { pointerType: "touch", pointerId: 1, isPrimary: true, clientX: 200, clientY: 500, ...init });
    },
    touch(type = "touchend", init = {}) {
      return trusted(type, { touches: [{}, {}], cancelable: true, ...init });
    },
    dispatchCanvas, dispatchDocument, dispatchWindow
  };
};

const wheel = (env, from = 0) => env.events.slice(from).filter(event => event.type === "wheel");
const clicks = (env, from = 0) => env.events.slice(from)
  .filter(event => event.type === "pointerdown" && !event.isTrusted).length;
const total = events => events.reduce((sum, event) => sum + event.deltaY, 0);
const drag = (env, points, pointerId = 1) => {
  const start = env.events.length;
  points.forEach(([t, y], index) => {
    env.setTime(t);
    env.dispatchCanvas(env.pointer(index === 0 ? "pointerdown" : "pointermove", { clientY: y, pointerId }));
  });
  return start;
};
const gesture = (env, points, { releaseAt, releaseY, pointerId = 1 } = {}) => {
  const start = drag(env, points, pointerId);
  const direct = wheel(env, start);
  const last = points.at(-1);
  env.setTime(releaseAt ?? last[0] + 2);
  env.dispatchCanvas(env.pointer("pointerup", { clientY: releaseY ?? last[1], pointerId }));
  return { direct, after: env.events.length };
};
const run = (env, dt = 16.6667, limit = 100) => {
  let frames = 0;
  while (env.pending() > 0 && frames < limit) {
    env.frame(dt);
    frames++;
  }
  return frames;
};
const tap = (env, time, y = 300) => {
  env.setTime(time);
  env.dispatchCanvas(env.pointer("pointerdown", { clientY: y }));
  env.setTime(time + 12);
  env.dispatchCanvas(env.pointer("pointerup", { clientY: y }));
  env.setTime(time + 14);
  env.dispatchCanvas(env.touch());
};
const stopVia = (env, kind, restore = false) => {
  if (kind === "cancel") env.dispatchCanvas(env.pointer("pointercancel"));
  else if (kind === "multi") env.dispatchCanvas(env.touch("touchstart"));
  else if (kind === "blur") env.dispatchWindow(new FakeEvent("blur", {}, true));
  else if (kind === "pagehide") env.dispatchWindow(new FakeEvent("pagehide", {}, true));
  else if (kind === "hidden") {
    env.document.hidden = true;
    env.dispatchDocument(new FakeEvent("visibilitychange", {}, true));
    if (restore) {
      env.document.hidden = false;
      env.dispatchDocument(new FakeEvent("visibilitychange", {}, true));
    }
  } else env.window.trainRecordClearInput();
};

const tests = [];
const test = (name, fn) => tests.push({ name, fn });
const fastPoints = [[0, 500], [16, 460], [32, 420], [48, 380]];

test("fast swipe flings and decays within bounds; slow or paused drags stop", () => {
  const env = makeEnv({ dpr: 2 });
  const swipe = gesture(env, fastPoints);
  assert.equal(total(swipe.direct) * 2, 120);
  assert.equal(env.pending(), 1);
  const frames = run(env);
  const momentum = wheel(env, swipe.after);
  assert.ok(frames > 10 && frames < 80);
  assert.ok(total(momentum) * 2 > 150 && total(momentum) * 2 < 620);
  assert.ok(momentum.every(event => event.deltaY > 0 && Math.abs(event.deltaY * 2) <= 120.001));
  assert.equal(env.pending(), 0);
  const count = env.events.length;
  env.frame(1000);
  assert.equal(env.events.length, count);
  const slow = makeEnv();
  const slowSwipe = gesture(slow, [[0, 500], [200, 480], [400, 460], [600, 440], [800, 420], [1000, 400]], { releaseAt: 1002 });
  run(slow);
  assert.equal(slow.pending(), 0);
  assert.equal(wheel(slow, slowSwipe.after).length, 0);
  const paused = makeEnv();
  const pausedSwipe = gesture(paused, fastPoints, { releaseAt: 200 });
  run(paused);
  assert.equal(paused.pending(), 0);
  assert.equal(wheel(paused, pausedSwipe.after).length, 0);
});

test("reversal uses latest direction; long frame and speed are bounded", () => {
  const reverse = makeEnv();
  const swipe = gesture(reverse, [
    [0, 500], [16, 460], [32, 420], [48, 380], [64, 400], [80, 420], [96, 440]
  ], { releaseAt: 98 });
  run(reverse);
  assert.ok(wheel(reverse, swipe.after).every(event => event.deltaY < 0));
  const fast = makeEnv();
  const fastSwipe = gesture(fast, [[0, 500], [8, 0]]);
  fast.frame(500);
  const jump = wheel(fast, fastSwipe.after);
  assert.ok(jump.length === 1 && Math.abs(jump[0].deltaY) <= 120.001);
  run(fast);
  assert.ok(total(wheel(fast, fastSwipe.after)) <= 620);
  assert.equal(fast.pending(), 0);
});

test("tap interrupts inertia without click/focus; stop triggers and reduced motion", () => {
  const env = makeEnv();
  env.canvas.style.cursor = "text";
  const swipe = gesture(env, fastPoints);
  env.frame(16.6667);
  const before = env.events.length;
  tap(env, 1000);
  assert.equal(env.pending(), 0);
  assert.equal(clicks(env, before), 0);
  assert.equal(env.stats.focus, 0);
  assert.equal(wheel(env, swipe.after).filter(event => event.timeStamp > 1000).length, 0);
  tap(env, 1100);
  assert.equal(clicks(env, before), 1);
  assert.equal(env.stats.focus, 1);
  for (const stopper of ["cancel", "multi", "blur", "hidden", "pagehide"]) {
    const stopped = makeEnv();
    const swipeStop = gesture(stopped, fastPoints);
    stopped.frame(16.6667);
    const mark = stopped.events.length;
    stopVia(stopped, stopper);
    assert.equal(stopped.pending(), 0, stopper);
    stopped.frame(16.6667);
    assert.equal(wheel(stopped, mark).length, 0, stopper);
    assert.ok(wheel(stopped, swipeStop.after).length > 0);
  }
  for (const options of [{ reduced: true }, { storage: { "train_record.reduce_motion": "1" } }]) {
    const reduced = makeEnv(options);
    const swipeReduced = gesture(reduced, fastPoints);
    assert.equal(reduced.pending(), 0);
    assert.equal(wheel(reduced, swipeReduced.after).length, 0);
  }
});

test("blur/hide/route clear cancel late pointerup; wrong pointer neither flings nor clicks", () => {
  for (const mode of ["blur", "hidden", "route"]) {
    for (const kind of ["scroll", "tap"]) {
      const env = makeEnv();
      env.canvas.style.cursor = "text";
      env.window.trainRecordFocusInput(2);
      const points = kind === "scroll" ? [[0, 300], [16, 260], [32, 220], [48, 180]] : [[0, 300]];
      const before = drag(env, points);
      const mark = env.events.length;
      stopVia(env, mode, true);
      env.setTime(60);
      env.dispatchCanvas(env.pointer("pointerup", { clientY: kind === "scroll" ? 180 : 300 }));
      env.setTime(62);
      env.dispatchCanvas(env.touch());
      assert.equal(env.pending(), 0, `${mode}/${kind}`);
      assert.equal(wheel(env, mark).length, 0, `${mode}/${kind}`);
      assert.equal(clicks(env, before), 0, `${mode}/${kind}`);
      assert.equal(env.stats.focus, 0, `${mode}/${kind}`);
    }
  }
  const active = makeEnv();
  const activeSwipe = gesture(active, fastPoints);
  active.frame(16.6667);
  const activeMark = active.events.length;
  active.window.trainRecordClearInput();
  assert.equal(active.pending(), 0);
  active.frame(16.6667);
  assert.equal(wheel(active, activeMark).length, 0);
  assert.ok(wheel(active, activeSwipe.after).length > 0);
  const wrong = makeEnv();
  const wrongStart = drag(wrong, fastPoints);
  const wrongMark = wrong.events.length;
  wrong.setTime(50);
  wrong.dispatchCanvas(wrong.pointer("pointerup", { clientY: 380, pointerId: 2 }));
  assert.equal(wrong.pending(), 0);
  assert.equal(wheel(wrong, wrongMark).length, 0);
  assert.equal(clicks(wrong, wrongStart), 0);
  wrong.setTime(52);
  wrong.dispatchCanvas(wrong.pointer("pointerup", { clientY: 380 }));
  assert.equal(wrong.pending(), 1);
});

let failed = 0;
for (const { name, fn } of tests) {
  try {
    fn();
    console.log(`ok - ${name}`);
  } catch (error) {
    failed++;
    console.error(`FAIL - ${name}`);
    console.error(error);
  }
}
if (failed) process.exitCode = 1;
