import wasmUrl from "./tonight_ffi.wasm?url";
import type * as W from "./wire.generated";

interface Exports {
  memory: WebAssembly.Memory;
  tonight_alloc(len: number): number;
  tonight_free(at: number, len: number): void;
  tonight_open(at: number, len: number): number;
  tonight_close(engine: number): void;
  tonight_call(engine: number, at: number, len: number): number;
  tonight_string_free(at: number): void;
}

export interface Answers {
  catalog: W.Catalog;
  themes: W.ThemeList;
  theme: W.WireTheme;
  vocab: W.Vocab;
  shelf: W.ShelfView;
  game: W.GameDetail;
  images: W.Images;
  saveGame: W.Saved;
  deleteGame: W.Saved;
  buyGame: W.Saved;
  logPlay: W.Saved;
  deletePlay: W.Saved;
  tonight: W.Tonight;
  export: W.Exported;
  restore: W.Restored;
  qrCode: W.QrPicture;
  nameShared: W.Named;
  shareImage: W.Tagged;
  shareStore: W.Stored;
  sharePlan: W.SharePlan;
  shareMerge: W.ShareMerged;
}

export type Op = W.Request["op"];
export type Ask<K extends Op> = Extract<W.Request, { op: K }>;

export class EngineError extends Error {
  constructor(
    readonly code: string,
    readonly field: string,
  ) {
    super(field ? `${code}: ${field}` : code);
  }
}

const encoder = new TextEncoder();
const decoder = new TextDecoder();

export class Engine {
  #x: Exports;
  #handle = 0;

  constructor(exports: Exports) {
    this.#x = exports;
  }

  #lend<T>(text: string, use: (at: number, len: number) => T): T {
    const bytes = encoder.encode(text);
    const at = this.#x.tonight_alloc(bytes.length);
    new Uint8Array(this.#x.memory.buffer, at, bytes.length).set(bytes);
    try {
      return use(at, bytes.length);
    } finally {
      this.#x.tonight_free(at, bytes.length);
    }
  }

  open(doc: string): boolean {
    const handle = this.#lend(doc, (at, len) => this.#x.tonight_open(at, len));
    if (!handle) return false;
    if (this.#handle) this.#x.tonight_close(this.#handle);
    this.#handle = handle;
    return true;
  }

  call<K extends Op>(request: Ask<K>): Answers[K] {
    const out = this.#lend(JSON.stringify(request), (at, len) => this.#x.tonight_call(this.#handle, at, len));
    if (!out) throw new Error("The engine did not answer");
    const memory = new Uint8Array(this.#x.memory.buffer, out);
    const text = decoder.decode(memory.subarray(0, memory.indexOf(0)));
    this.#x.tonight_string_free(out);
    const envelope = JSON.parse(text) as { ok?: Answers[K]; error?: W.WireError };
    if (envelope.error) throw new EngineError(envelope.error.code, envelope.error.field);
    if (envelope.ok === undefined) throw new Error("The engine answered nothing");
    return envelope.ok;
  }
}

export async function loadEngine(): Promise<Engine> {
  const response = await fetch(wasmUrl);
  if (!response.ok) throw new Error(`The engine could not be fetched (${response.status})`);
  const { instance } = await WebAssembly.instantiate(await response.arrayBuffer(), {});
  return new Engine(instance.exports as unknown as Exports);
}
