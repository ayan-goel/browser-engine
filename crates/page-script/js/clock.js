// The host answers with a list that is empty where an address is not valid.
const resolve_ = host.resolve;
const file_ = host.file;
host.file = (reference) => file_(document.baseURI, String(reference))[0] ?? null;
host.resolve = (base, reference) => resolve_(String(base), String(reference))[0] ?? null;

// Virtual time. Nothing waits: the next timer is due as soon as the last is done.
const clock = { now: 0, last: 0, timers: [] };
function schedule(call, delay, args, every) {
  if (typeof call !== "function") return 0;
  delay = Math.max(0, Number(delay) || 0);
  const timer = {
    id: ++clock.last,
    at: clock.now + Math.max(delay, 1),
    call,
    args,
    every: every ? Math.max(delay, 4) : 0,
    runs: 0,
  };
  const { timers } = clock;
  let i = timers.length;
  while (i > 0 && timers[i - 1].at > timer.at) i--;
  timers.splice(i, 0, timer);
  return timer.id;
}
function unschedule(id) {
  const at = clock.timers.findIndex((t) => t.id === id);
  if (at >= 0) clock.timers.splice(at, 1);
}
const later = (call) => schedule(call, 0, []);
// One timer, or false when nothing more is due before `until`.
function tick(until) {
  const timer = clock.timers[0];
  if (!timer || timer.at > until) return false;
  clock.timers.shift();
  clock.now = Math.max(clock.now, timer.at);
  if (timer.every && ++timer.runs < 50) {
    timer.at = clock.now + timer.every;
    let i = clock.timers.length;
    while (i > 0 && clock.timers[i - 1].at > timer.at) i--;
    clock.timers.splice(i, 0, timer);
  }
  guarded(timer.call, window, ...(timer.args || []));
  return true;
}
