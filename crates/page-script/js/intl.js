// Dates and numbers the American way. No other locale data is here.
const months =
    "January February March April May June July August September October November December".split(
      " ",
    ),
  days = "Sunday Monday Tuesday Wednesday Thursday Friday Saturday".split(" ");
const Intl = {
  DateTimeFormat: class {
    constructor(_, o) {
      this._o = o || {};
    }
    resolvedOptions() {
      return { locale: "en-US", timeZone: "UTC", calendar: "gregory", numberingSystem: "latn" };
    }
    format(d) {
      d = d === undefined ? new Date() : new Date(d);
      const o = this._o,
        two = (n) => String(n).padStart(2, "0");
      let date = "",
        time = "";
      const month =
          o.month ||
          (/full|long/.test(o.dateStyle) ? "long" : o.dateStyle === "medium" ? "short" : ""),
        worded = month === "long" || month === "short";
      if (worded) {
        date =
          (month === "long" ? months[d.getMonth()] : months[d.getMonth()].slice(0, 3)) +
          (o.day || o.dateStyle ? " " + d.getDate() : "");
        if (o.year || o.dateStyle) date += (o.day || o.dateStyle ? ", " : " ") + d.getFullYear();
        if (o.weekday || o.dateStyle === "full")
          date =
            (o.weekday === "short" ? days[d.getDay()].slice(0, 3) : days[d.getDay()]) + ", " + date;
      } else if (
        o.year ||
        o.month ||
        o.day ||
        o.dateStyle ||
        !(o.hour || o.minute || o.timeStyle || o.weekday)
      )
        date = [
          o.month || !o.year
            ? o.month === "2-digit"
              ? two(d.getMonth() + 1)
              : d.getMonth() + 1
            : 0,
          o.day || (!o.month && !o.year)
            ? o.day === "2-digit"
              ? two(d.getDate())
              : d.getDate()
            : 0,
          o.year || (!o.month && !o.day) ? d.getFullYear() : 0,
        ]
          .filter(Boolean)
          .join("/");
      else if (o.weekday)
        date = o.weekday === "short" ? days[d.getDay()].slice(0, 3) : days[d.getDay()];
      if (o.hour || o.minute || o.timeStyle)
        time =
          o.hour12 === false
            ? `${two(d.getHours())}:${two(d.getMinutes())}`
            : `${d.getHours() % 12 || 12}:${two(d.getMinutes())} ${d.getHours() < 12 ? "AM" : "PM"}`;
      return [date, time].filter(Boolean).join(", ");
    }
    formatToParts(d) {
      return [{ type: "literal", value: this.format(d) }];
    }
    formatRange(a, b) {
      return `${this.format(a)} – ${this.format(b)}`;
    }
    static supportedLocalesOf() {
      return ["en-US"];
    }
  },
  NumberFormat: class {
    constructor(_, o) {
      this._o = o || {};
    }
    resolvedOptions() {
      return { locale: "en-US" };
    }
    static supportedLocalesOf() {
      return ["en-US"];
    }
    formatToParts(n) {
      return [{ type: "integer", value: this.format(n) }];
    }
    format(n) {
      const o = this._o;
      n = Number(n);
      if (!isFinite(n)) return String(n);
      let unit = "";
      if (o.style === "percent") {
        n *= 100;
        unit = "%";
      }
      if (o.notation === "compact")
        for (const [at, name] of [
          [1e12, "T"],
          [1e9, "B"],
          [1e6, "M"],
          [1e3, "K"],
        ])
          if (Math.abs(n) >= at) {
            n = Math.round((n / at) * 10) / 10;
            unit = name;
            break;
          }
      const money = o.style === "currency",
        most = o.maximumFractionDigits ?? (money ? 2 : o.style === "percent" ? 0 : 3),
        least = o.minimumFractionDigits ?? (money ? Math.min(2, most) : 0);
      let [whole, part = ""] = Math.abs(n)
        .toFixed(Math.min(20, Math.max(most, least)))
        .split(".");
      while (part.length > least && part.endsWith("0")) part = part.slice(0, -1);
      if (o.useGrouping !== false) whole = whole.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
      return (
        (n < 0 ? "-" : "") +
        (money ? { USD: "$", EUR: "€", GBP: "£", JPY: "¥" }[o.currency] || o.currency + " " : "") +
        whole +
        (part ? "." + part : "") +
        unit
      );
    }
  },
  PluralRules: class {
    select(n) {
      return n === 1 ? "one" : "other";
    }
    resolvedOptions() {
      return { locale: "en-US" };
    }
  },
  Collator: class {
    compare(a, b) {
      return a < b ? -1 : a > b ? 1 : 0;
    }
    resolvedOptions() {
      return { locale: "en-US" };
    }
  },
  RelativeTimeFormat: class {
    format(n, unit) {
      unit = String(unit).replace(/s$/, "");
      const m = Math.abs(n),
        name = m === 1 ? unit : unit + "s";
      return n < 0 ? `${m} ${name} ago` : `in ${m} ${name}`;
    }
  },
  ListFormat: class {
    format(l) {
      l = [...l];
      return l.length < 3
        ? l.join(" and ")
        : `${l.slice(0, -1).join(", ")}, and ${l[l.length - 1]}`;
    }
  },
  Segmenter: class {
    segment(s) {
      return [...s].map((segment, index) => ({ segment, index, isWordLike: /\w/.test(segment) }));
    }
  },
  Locale: class {
    constructor(t) {
      this.baseName = String(t);
      this.language = this.baseName.split("-")[0];
    }
    toString() {
      return this.baseName;
    }
  },
  DisplayNames: class {
    of(c) {
      return c;
    }
  },
  getCanonicalLocales: (l) => [].concat(l || []),
  supportedValuesOf: () => [],
};
Date.prototype.toLocaleDateString = function (l, o) {
  return new Intl.DateTimeFormat(
    l,
    o && (o.month || o.year || o.day || o.weekday || o.dateStyle)
      ? o
      : { ...o, year: "numeric", month: "numeric", day: "numeric" },
  ).format(this);
};
Date.prototype.toLocaleTimeString = function (l, o) {
  return new Intl.DateTimeFormat(l, { hour: "numeric", minute: "2-digit", ...o }).format(this);
};
Date.prototype.toLocaleString = function (l, o) {
  return o
    ? new Intl.DateTimeFormat(l, o).format(this)
    : this.toLocaleDateString() + ", " + this.toLocaleTimeString();
};
Number.prototype.toLocaleString = function (l, o) {
  return new Intl.NumberFormat(l, o).format(this);
};
String.prototype.localeCompare = function (b) {
  b = String(b);
  const a = String(this),
    x = a.toLowerCase(),
    y = b.toLowerCase();
  return x < y ? -1 : x > y ? 1 : a < b ? 1 : a > b ? -1 : 0;
};
