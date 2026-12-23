// Toolchain smoke test only. No application code loads this JavaScript.
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const bytes = readFileSync("target/wasm32-unknown-unknown/release/render_module.wasm");
const module = new WebAssembly.Module(bytes);
assert.deepEqual(WebAssembly.Module.imports(module), []);
const fresh = () => new WebAssembly.Instance(module, {}).exports;
const ids = [12n, 34n, 56n];
const request = (version, tag, html) => {
    const input = Buffer.from(html);
    const data = Buffer.alloc(32 + (version === 1 ? 2 : 6) + input.length);
    data.set([66, 69, version, tag]);
    ids.forEach((id, i) => data.writeBigUInt64LE(id, 4 + 8 * i));
    data.writeUInt32LE(data.length - 32, 28);
    data.writeUInt16LE(320, 32);
    if (version !== 1) {
        data.writeUInt16LE(240, 34);
        data.writeUInt16LE(input.length, 36);
    }
    input.copy(data, data.length - input.length);
    return data;
};

function execute(mode, packet, operation = ids) {
    const worker = fresh();
    assert.equal(worker.memory.buffer instanceof SharedArrayBuffer, false);
    const offset = worker.reserve(packet.length);
    assert.ok(offset > 0);
    new Uint8Array(worker.memory.buffer, offset, packet.length).set(packet);
    const answer = BigInt.asUintN(64, worker.run(mode, ...operation));
    const checkRetired = () => {
        assert.equal(worker.run(mode, ...operation), 0n);
        assert.equal(worker.reserve(packet.length), 0);
    };
    if (answer === 0n) {
        checkRetired();
        return null;
    }
    const begin = Number(answer >> 32n);
    const length = Number(answer & 0xffffffffn);
    assert.ok(length >= 32 && length <= 32 + 4 + 16 * 1024 * 1024 + 65536);
    assert.ok(begin + length <= worker.memory.buffer.byteLength);
    // Copy before any other call. Borrowing a view after retirement could
    // accidentally read bytes from an already released guest allocation.
    const frame = Buffer.from(new Uint8Array(worker.memory.buffer, begin, length));
    checkRetired();
    assert.deepEqual(frame.subarray(4, 28), packet.subarray(4, 28));
    assert.equal(frame.readUInt32LE(28), frame.length - 32);
    return frame;
}

const first = fresh();
const second = fresh();
const marker = Buffer.from("synthetic worker A");
const address = first.reserve(256);
new Uint8Array(first.memory.buffer, address, marker.length).set(marker);
assert.equal(Buffer.from(second.memory.buffer).includes(marker), false);
assert.throws(() => second.memory.grow(3072), RangeError);
assert.equal(fresh().reserve(1048609), 0);
const text = request(1, 1, "<p>Hello</p>");
assert.equal(execute(1, text).subarray(-5).toString(), "Hello");
assert.equal(execute(1, text, [12n, 35n, 56n]), null);
assert.equal(execute(2, text), null);
const html = "<link rel=stylesheet href=theme.css><img src=badge.png>";
assert.equal(execute(3, request(3, 1, html)).subarray(34).toString(), "theme.css");
assert.equal(execute(4, request(3, 2, html)).subarray(34).toString(), "badge.png");
const raster = execute(2, request(2, 1,
    "<body style='margin:0;background:#174e56'><a href='next'>Hello</a></body>"));
assert.equal(raster.readUInt16LE(32), 320);
assert.equal(raster.readUInt16LE(34), 240);
assert.equal(raster.readUInt32BE(36 + 300 * 4), 0x174e56ff);
assert.equal(raster.subarray(-4).toString(), "next");

// Boxless wrappers still consume DOM depth. The implied html and body
// leave room for 254 nested elements before a document error.
const styled = source => execute(2, request(2, 1,
    "<style>div{display:contents;background:red;padding:4px}</style><body>" + source));
const direct = styled("A");
assert.equal(direct[3], 2);
for (const depth of [253, 254, 255]) {
    const reply = styled("<div>".repeat(depth) + "A");
    if (depth <= 254) assert.ok(reply.equals(direct));
    else assert.deepEqual([reply.length, reply[3]], [32, 3]);
}

// Removing an edge can join two text nodes into one run. The font
// ceiling applies to the joined text, with no partial frame on failure.
for (const size of [4095, 4096, 4097]) {
    const word = "i".repeat(size);
    const reply = styled(word.slice(0, 2000) + "<div>" + word.slice(2000));
    assert.ok(reply.equals(styled(word)));
    if (size <= 4096) assert.equal(reply[3], 2);
    else assert.deepEqual([reply.length, reply[3]], [32, 4]);
}

console.log("No imports. Single-use layout, raster and both discovery modes passed.");
