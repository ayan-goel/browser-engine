// Media, tables and everything else with a name.
const Frame = kind(["iframe"], "HTMLIFrameElement", {
  get contentWindow() {
    return null;
  },
  get contentDocument() {
    return null;
  },
});
links(Frame, "src");
reflect(Frame, ["name", "srcdoc", "allow", "sandbox", "loading", "title", "width", "height"]);
const media = {
  play() {
    return Promise.reject(new DOMException("Playback is not available", "NotAllowedError"));
  },
  pause() {},
  load() {},
  canPlayType() {
    return "";
  },
  get paused() {
    return true;
  },
  get duration() {
    return NaN;
  },
  currentTime: 0,
  volume: 1,
  get readyState() {
    return 0;
  },
  get networkState() {
    return 0;
  },
  get error() {
    return null;
  },
  get textTracks() {
    return [];
  },
  get buffered() {
    return { length: 0 };
  },
};
const Media = kind([], "HTMLMediaElement", media);
links(Media, "src");
reflect(
  Media,
  ["preload", "crossOrigin"],
  ["autoplay", "loop", "controls", "muted", "playsInline"],
);
links(kind(["video"], "HTMLVideoElement", {}, Media), "poster");
kind(["audio"], "HTMLAudioElement", {}, Media);
const Source = kind(["source"], "HTMLSourceElement");
links(Source, "src");
reflect(Source, ["srcset", "sizes", "type", "media"]);
kind(["canvas"], "HTMLCanvasElement", {
  getContext() {
    return null;
  },
  toDataURL() {
    return "data:,";
  },
  get width() {
    return +this._a.get("width") || 300;
  },
  set width(v) {
    this.setAttribute("width", v);
  },
  get height() {
    return +this._a.get("height") || 150;
  },
  set height(v) {
    this.setAttribute("height", v);
  },
});
kind(["table"], "HTMLTableElement", {
  get rows() {
    return this.getElementsByTagName("tr");
  },
  get tBodies() {
    return listOf(
      [...this.children].filter((n) => n.localName === "tbody"),
      HTMLCollection,
    );
  },
  insertRow() {
    const r = make("tr");
    insert(this.tBodies[0] || this, r, null);
    return r;
  },
});
kind(["tr"], "HTMLTableRowElement", {
  get cells() {
    return this.children;
  },
  insertCell() {
    const c = make("td");
    insert(this, c, null);
    return c;
  },
});
const dialog = {
  show() {
    this.open = true;
  },
  showModal() {
    this.open = true;
  },
  close() {
    this.open = false;
  },
};
reflect(kind(["dialog"], "HTMLDialogElement", dialog), [], ["open"]);
reflect(kind(["details"], "HTMLDetailsElement"), [], ["open"]);
for (const [names, title] of [
  ["html", "Html"],
  ["head", "Head"],
  ["body", "Body"],
  ["div", "Div"],
  ["span", "Span"],
  ["p", "Paragraph"],
  ["ul", "UList"],
  ["ol", "OList"],
  ["li", "LI"],
  ["h1 h2 h3 h4 h5 h6", "Heading"],
  ["picture", "Picture"],
  ["title", "Title"],
  ["pre", "Pre"],
  ["br", "BR"],
  ["hr", "HR"],
  ["td th", "TableCell"],
  ["thead tbody tfoot", "TableSection"],
  ["fieldset", "FieldSet"],
  ["legend", "Legend"],
  ["progress", "Progress"],
  ["meter", "Meter"],
  ["output", "Output"],
  ["object", "Object"],
  ["embed", "Embed"],
  ["time", "Time"],
  ["data", "Data"],
  ["blockquote q", "Quote"],
  ["del ins", "Mod"],
  ["dl", "DList"],
  ["optgroup", "OptGroup"],
  ["datalist", "DataList"],
  ["map", "Map"],
  ["track", "Track"],
  ["param", "Param"],
])
  kind(names.split(" "), `HTML${title}Element`);
Object.defineProperty(tags.get("title").prototype, "text", {
  get() {
    return this.textContent;
  },
  set(v) {
    this.textContent = v;
  },
});
const HTMLUnknownElement = kind([], "HTMLUnknownElement");
const SVGGraphicsElement = { SVGGraphicsElement: class extends SVGElement {} }.SVGGraphicsElement;
const SVGSVGElement = { SVGSVGElement: class extends SVGGraphicsElement {} }.SVGSVGElement;

function make(name, space = HTML, bare = false) {
  const Kind =
    space === SVG
      ? name === "svg"
        ? SVGSVGElement
        : SVGGraphicsElement
      : space !== HTML
        ? Element
        : tags.get(name) ||
          (name.includes("-")
            ? HTMLElement
            : /^(section|article|nav|header|footer|main|aside|figure|figcaption|b|i|em|strong|small|code|sub|sup|u|s|mark|abbr|cite|dfn|kbd|samp|var|address|hgroup|noscript|ruby|rt|rp|bdi|bdo|wbr|dd|dt|summary|center|tt|strike|big|nobr|search)$/.test(
                  name,
                )
              ? HTMLElement
              : HTMLUnknownElement);
  const el = Object.create(Kind.prototype);
  init(el, ELEMENT, space === HTML ? name.toUpperCase() : name);
  el.localName = name;
  el.namespaceURI = space;
  el.prefix = null;
  el._a = new Map();
  if (name === "template" && space === HTML) el._content = new DocumentFragment();
  if (!bare && space === HTML && hooked.has(name)) upgrade(el);
  return el;
}
