import test from "node:test";
import assert from "node:assert/strict";
import {
  createSerial,
  openSerial,
  closeSerial,
  writeSerial,
  isSerialOpen,
} from "../web/serial-runtime.js";

test("Web Serial lowers RTS before accessing streams and again on disconnect", async () => {
  const events = [];
  const reader = {
    cancel: async () => events.push("cancel"),
    releaseLock: () => events.push("release reader"),
  };
  const writer = {
    write: async (data) => events.push([...data]),
    close: async () => events.push("close writer"),
    releaseLock: () => events.push("release writer"),
  };
  const port = {
    open: async (options) => {
      assert.deepEqual(options, {
        baudRate: 19200,
        dataBits: 8,
        stopBits: 1,
        parity: "none",
        flowControl: "none",
      });
    },
    readable: {
      getReader: () => {
        events.push("get reader");
        return reader;
      },
    },
    writable: {
      getWriter: () => {
        events.push("get writer");
        return writer;
      },
    },
    close: async () => events.push("close port"),
    setSignals: async (signals) => {
      assert.deepEqual(signals, { requestToSend: false });
      events.push("RTS receive");
    },
  };
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: {
      serial: {
        requestPort: async () => port,
        addEventListener() {},
        removeEventListener() {},
      },
    },
  });
  globalThis.isSecureContext = true;
  const session = createSerial();
  await openSerial(session, 19200);
  assert.deepEqual(events.slice(0, 3), [
    "RTS receive",
    "get reader",
    "get writer",
  ]);
  assert.ok(isSerialOpen(session));
  await writeSerial(
    session,
    new Uint8Array([0xfe, 0xfe, 0x5e, 0xe0, 0x03, 0xfd]),
  );
  await closeSerial(session);
  await closeSerial(session);
  assert.ok(!isSerialOpen(session));
  assert.equal(events.filter((e) => e === "RTS receive").length, 2);
  assert.equal(events.filter((e) => e === "close port").length, 1);
  assert.ok(events.indexOf("release reader") < events.indexOf("close port"));
  await assert.rejects(writeSerial(session, new Uint8Array()), /disconnected/);
});

test("failure to lower RTS prevents serial commands and closes the port", async () => {
  let closed = false;
  const signals = [];
  const port = {
    open: async () => {},
    readable: {
      getReader: () => assert.fail("Must not acquire input after RTS failure"),
    },
    writable: {
      getWriter: () => assert.fail("Must not acquire output after RTS failure"),
    },
    setSignals: async (value) => {
      signals.push(value);
      throw new Error("RTS unavailable");
    },
    close: async () => {
      closed = true;
    },
  };
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: { serial: { requestPort: async () => port } },
  });
  globalThis.isSecureContext = true;
  const session = createSerial();
  await assert.rejects(openSerial(session, 19200), /RTS unavailable/);
  assert.equal(isSerialOpen(session), false);
  assert.equal(closed, true);
  assert.deepEqual(signals, [
    { requestToSend: false },
    { requestToSend: false },
  ]);
  await assert.rejects(
    writeSerial(session, new Uint8Array([0xfe])),
    /disconnected/,
  );
});
