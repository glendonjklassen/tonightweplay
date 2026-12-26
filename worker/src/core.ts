import engineModule from "./tonight_ffi.wasm";

interface Exports {
  memory: WebAssembly.Memory;
  tonight_alloc(len: number): number;
  tonight_free(at: number, len: number): void;
  tonight_open(at: number, len: number): number;
  tonight_call(engine: number, at: number, len: number): number;
  tonight_string_free(at: number): void;
}

export interface Stored {
  doc: string;
  changed: boolean;
  tags: string[];
}

export interface Tagged {
  tag: string;
}

interface Answers {
  shareStore: Stored;
  shareImage: Tagged;
}

interface Asks {
  shareStore: { stored: string; incoming: string; now: number };
  shareImage: { image: string };
}

export class CoreRefusal extends Error {
  constructor(
    readonly code: string,
    readonly field: string,
  ) {
    super(field ? `${code}: ${field}` : code);
  }
}

const encoder = new TextEncoder();
const decoder = new TextDecoder();
const x = new WebAssembly.Instance(engineModule, {}).exports as unknown as Exports;

function lend<T>(text: string, use: (at: number, len: number) => T): T {
  const bytes = encoder.encode(text);
  const at = x.tonight_alloc(bytes.length);
  new Uint8Array(x.memory.buffer, at, bytes.length).set(bytes);
  try {
    return use(at, bytes.length);
  } finally {
    x.tonight_free(at, bytes.length);
  }
}

const engine = lend("", (at, len) => x.tonight_open(at, len));

export function ask<K extends keyof Asks>(op: K, request: Asks[K]): Answers[K] {
  const out = lend(JSON.stringify({ op, ...request }), (at, len) => x.tonight_call(engine, at, len));
  if (!out) throw new Error("The engine did not answer");
  const memory = new Uint8Array(x.memory.buffer, out);
  const text = decoder.decode(memory.subarray(0, memory.indexOf(0)));
  x.tonight_string_free(out);
  const envelope = JSON.parse(text) as { ok?: Answers[K]; error?: { code: string; field: string } };
  if (envelope.error) throw new CoreRefusal(envelope.error.code, envelope.error.field);
  if (envelope.ok === undefined) throw new Error("The engine answered nothing");
  return envelope.ok;
}
