// The rest of what a page expects to find on its window.
function matchMedia(query) {
  const list = new EventTarget();
  return Object.assign(list, {
    matches: host.media(String(query)),
    media: String(query),
    onchange: null,
    addListener() {},
    removeListener() {},
  });
}
const quiet = () => {};
const console = Object.fromEntries(
  "log info debug trace warn table dir group groupCollapsed groupEnd time timeEnd timeLog count assert clear timeStamp profile profileEnd"
    .split(" ")
    .map((k) => [k, quiet]),
);
console.error = (...a) =>
  report(
    "console.error " +
      a
        .map((v) => {
          try {
            return v instanceof Error ? v.message : String(v);
          } catch {
            return "?";
          }
        })
        .join(" "),
  );
const agent = host.agent;
const navigator = {
  userAgent: agent,
  appName: "Netscape",
  appVersion: agent.replace(/^Mozilla\//, ""),
  appCodeName: "Mozilla",
  product: "Gecko",
  platform: "MacIntel",
  vendor: "",
  language: "en-US",
  languages: ["en-US", "en"],
  onLine: true,
  cookieEnabled: true,
  hardwareConcurrency: 4,
  maxTouchPoints: 0,
  doNotTrack: "1",
  webdriver: false,
  plugins: [],
  mimeTypes: [],
  pdfViewerEnabled: false,
  sendBeacon: () => true,
  javaEnabled: () => false,
  vibrate: () => false,
  clipboard: {
    writeText: () => Promise.resolve(),
    readText: () => Promise.reject(new DOMException("", "NotAllowedError")),
  },
  permissions: { query: () => Promise.resolve({ state: "denied", addEventListener() {} }) },
  connection: {
    effectiveType: "4g",
    saveData: false,
    addEventListener() {},
    downlink: 10,
    rtt: 50,
  },
  locks: undefined,
};
const performance = {
  now: () => clock.now,
  timeOrigin: Date.now(),
  mark: () => ({}),
  measure: () => ({ duration: 0 }),
  clearMarks() {},
  clearMeasures() {},
  getEntries: () => [],
  getEntriesByName: () => [],
  getEntriesByType: () => [],
  setResourceTimingBufferSize() {},
  addEventListener() {},
  toJSON: () => ({}),
  timing: new Proxy({}, { get: () => Date.now() }),
  navigation: { type: 0, redirectCount: 0 },
};
