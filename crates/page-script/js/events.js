// Events and the base of every node. Listeners live on the object itself.
const reports = [];
// Without memory for one more object, whatever a page built is incomplete.
let spent = false;
function report(error) {
  // The engine throws null when not even the error fits.
  if (error === null || (error && error.message === "out of memory")) spent = true;
  const text = error && error.stack ? `${error}\n${error.stack}` : String(error);
  if (reports.length < 64) reports.push(text.slice(0, 600));
}
function guarded(call, self, ...args) {
  try {
    return call.apply(self, args);
  } catch (error) {
    report(error);
    return undefined;
  }
}

class Event {
  constructor(type, init = {}) {
    init = init || {};
    this.type = String(type);
    this.bubbles = !!init.bubbles;
    this.cancelable = !!init.cancelable;
    this.composed = !!init.composed;
    this.defaultPrevented = false;
    this.target = this.currentTarget = this.srcElement = null;
    this.eventPhase = 0;
    this.timeStamp = clock.now;
    this.isTrusted = false;
    this._stop = this._halt = false;
  }
  preventDefault() {
    if (this.cancelable && !this._passive) this.defaultPrevented = true;
  }
  stopPropagation() {
    this._stop = true;
  }
  stopImmediatePropagation() {
    this._stop = this._halt = true;
  }
  get cancelBubble() {
    return this._stop;
  }
  set cancelBubble(v) {
    if (v) this._stop = true;
  }
  get returnValue() {
    return !this.defaultPrevented;
  }
  set returnValue(v) {
    if (!v) this.preventDefault();
  }
  composedPath() {
    return this._path ? this._path.slice() : [];
  }
  initEvent(type, bubbles, cancelable) {
    this.type = String(type);
    this.bubbles = !!bubbles;
    this.cancelable = !!cancelable;
  }
}
Object.assign(Event, { NONE: 0, CAPTURING_PHASE: 1, AT_TARGET: 2, BUBBLING_PHASE: 3 });
Object.assign(Event.prototype, { NONE: 0, CAPTURING_PHASE: 1, AT_TARGET: 2, BUBBLING_PHASE: 3 });

const eventKinds = { Event };
function eventKind(name, parent, defaults) {
  const kind = {
    [name]: class extends parent {
      constructor(type, init) {
        super(type, init);
        for (const key in defaults)
          this[key] = init && init[key] !== undefined ? init[key] : defaults[key];
      }
    },
  }[name];
  return (eventKinds[name] = kind);
}
const CustomEvent = eventKind("CustomEvent", Event, { detail: null });
CustomEvent.prototype.initCustomEvent = function (type, bubbles, cancelable, detail) {
  this.initEvent(type, bubbles, cancelable);
  this.detail = detail;
};
const UIEvent = eventKind("UIEvent", Event, { view: null, detail: 0, which: 0 });
const keys = { ctrlKey: false, shiftKey: false, altKey: false, metaKey: false };
const MouseEvent = eventKind("MouseEvent", UIEvent, {
  ...keys,
  screenX: 0,
  screenY: 0,
  clientX: 0,
  clientY: 0,
  pageX: 0,
  pageY: 0,
  offsetX: 0,
  offsetY: 0,
  x: 0,
  y: 0,
  button: 0,
  buttons: 0,
  relatedTarget: null,
  movementX: 0,
  movementY: 0,
});
eventKind("PointerEvent", MouseEvent, { pointerId: 1, pointerType: "mouse", isPrimary: true });
eventKind("WheelEvent", MouseEvent, { deltaX: 0, deltaY: 0, deltaMode: 0 });
eventKind("KeyboardEvent", UIEvent, { ...keys, key: "", code: "", keyCode: 0, repeat: false });
eventKind("FocusEvent", UIEvent, { relatedTarget: null });
eventKind("InputEvent", UIEvent, { data: null, inputType: "" });
eventKind("TouchEvent", UIEvent, { ...keys, touches: [], targetTouches: [], changedTouches: [] });
eventKind("ErrorEvent", Event, { message: "", filename: "", lineno: 0, colno: 0, error: null });
eventKind("PromiseRejectionEvent", Event, { promise: null, reason: null });
const MessageEvent = eventKind("MessageEvent", Event, {
  data: null,
  origin: "",
  source: null,
  ports: [],
});
eventKind("PopStateEvent", Event, { state: null });
eventKind("HashChangeEvent", Event, { oldURL: "", newURL: "" });
eventKind("StorageEvent", Event, { key: null, oldValue: null, newValue: null, url: "" });
const ProgressEvent = eventKind("ProgressEvent", Event, {
  loaded: 0,
  total: 0,
  lengthComputable: false,
});
eventKind("TransitionEvent", Event, { propertyName: "", elapsedTime: 0 });
eventKind("AnimationEvent", Event, { animationName: "", elapsedTime: 0 });
eventKind("SubmitEvent", Event, { submitter: null });
eventKind("PageTransitionEvent", Event, { persisted: false });
eventKind("ClipboardEvent", Event, { clipboardData: null });
eventKind("MediaQueryListEvent", Event, { matches: false, media: "" });

class EventTarget {
  addEventListener(type, listener, options) {
    if (!listener) return;
    const capture = typeof options === "object" && options ? !!options.capture : !!options;
    const all = this._on || (this._on = new Map());
    type = String(type);
    let list = all.get(type);
    if (!list) all.set(type, (list = []));
    if (list.some((e) => e.listener === listener && e.capture === capture)) return;
    const entry = {
      listener,
      capture,
      once: !!(options && options.once),
      passive: !!(options && options.passive),
    };
    const signal = options && options.signal;
    if (signal) {
      if (signal.aborted) return;
      signal.addEventListener("abort", () => this.removeEventListener(type, listener, capture));
    }
    list.push(entry);
  }
  removeEventListener(type, listener, options) {
    const capture = typeof options === "object" && options ? !!options.capture : !!options;
    const list = this._on && this._on.get(String(type));
    if (!list) return;
    const at = list.findIndex((e) => e.listener === listener && e.capture === capture);
    if (at >= 0) {
      list[at].gone = true;
      list.splice(at, 1);
    }
  }
  dispatchEvent(event) {
    if (!(event instanceof Event)) throw new TypeError("parameter 1 is not of type 'Event'");
    return fire(this, event);
  }
}

function invoke(target, event, phase) {
  event.currentTarget = target;
  event.eventPhase = phase;
  const list = target._on && target._on.get(event.type);
  if (list) {
    for (const entry of list.slice()) {
      if (entry.gone || event._halt) continue;
      if ((phase === 1 && !entry.capture) || (phase === 3 && entry.capture)) continue;
      if (entry.once) target.removeEventListener(event.type, entry.listener, entry.capture);
      event._passive = entry.passive;
      const { listener } = entry;
      if (typeof listener === "function") guarded(listener, target, event);
      else if (listener && typeof listener.handleEvent === "function")
        guarded(listener.handleEvent, listener, event);
      event._passive = false;
    }
  }
  if (phase !== 1 && !event._halt) {
    const handler = target["on" + event.type];
    if (typeof handler === "function" && guarded(handler, target, event) === false)
      event.preventDefault();
  }
}

function fire(target, event) {
  event.target = event.srcElement = target;
  event._stop = event._halt = false;
  const path = [target];
  for (let node = target; ;) {
    node =
      node._host || node.parentNode || (node === document && event.type !== "load" ? window : null);
    if (!node) break;
    path.push(node);
  }
  event._path = path;
  for (let i = path.length - 1; i > 0 && !event._stop; i--) invoke(path[i], event, 1);
  if (!event._stop) invoke(target, event, 2);
  if (event.bubbles)
    for (let i = 1; i < path.length && !event._stop; i++) invoke(path[i], event, 3);
  event.eventPhase = 0;
  event.currentTarget = null;
  return !event.defaultPrevented;
}
