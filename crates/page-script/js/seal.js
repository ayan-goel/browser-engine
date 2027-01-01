// Runs before everything else. No text becomes code except the files of the
// page, which the host runs itself.
const Callable = Function.prototype;
const refuse = function Function() {
  throw new EvalError("Code from strings is not allowed here");
};
Object.defineProperty(refuse, "prototype", { value: Callable });
// Each kind of function inherits a path to its own constructor.
for (const kind of [function () {}, function* () {}, async function () {}, async function* () {}]) {
  Object.defineProperty(Object.getPrototypeOf(kind), "constructor", { value: refuse });
}
Object.defineProperty(globalThis, "Function", {
  value: refuse,
  writable: true,
  configurable: true,
});
for (const name of ["eval", "SharedArrayBuffer", "Atomics", "FinalizationRegistry"]) {
  delete globalThis[name];
}
// Stack hooks would hand pages the functions of this model.
delete Error.prepareStackTrace;
delete Error.stackTraceLimit;
delete Error.captureStackTrace;
