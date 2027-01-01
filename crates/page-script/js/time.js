// A second run of the same page must ask for the same things, so time and
// chance repeat exactly.
const RealDate = Date,
  opened = host.opened;
const FakeDate = function Date(...args) {
  if (!new.target) return new RealDate(opened + clock.now).toString();
  const date = args.length ? new RealDate(...args) : new RealDate(opened + clock.now);
  if (new.target !== FakeDate) Object.setPrototypeOf(date, new.target.prototype);
  return date;
};
FakeDate.prototype = RealDate.prototype;
FakeDate.now = () => opened + clock.now;
FakeDate.parse = RealDate.parse;
FakeDate.UTC = RealDate.UTC;
Object.defineProperty(RealDate.prototype, "constructor", {
  value: FakeDate,
  writable: true,
  configurable: true,
});
Object.defineProperty(globalThis, "Date", { value: FakeDate, writable: true, configurable: true });
let chance = 0x2545f491;
Math.random = () => {
  chance ^= chance << 13;
  chance ^= chance >>> 17;
  chance ^= chance << 5;
  return (chance >>> 0) / 4294967296;
};
