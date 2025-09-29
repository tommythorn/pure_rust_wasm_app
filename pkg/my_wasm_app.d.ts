/* tslint:disable */
/* eslint-disable */
export function main(): void;
export class App {
  free(): void;
  [Symbol.dispose](): void;
  remove_todo(index: number): void;
  handle_add_todo(): void;
  handle_fetch_data(): void;
  constructor();
  reset(): void;
  start(): void;
  decrement(): void;
  increment(): void;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
  readonly memory: WebAssembly.Memory;
  readonly __wbg_app_free: (a: number, b: number) => void;
  readonly app_decrement: (a: number) => void;
  readonly app_handle_add_todo: (a: number) => void;
  readonly app_handle_fetch_data: (a: number) => void;
  readonly app_increment: (a: number) => void;
  readonly app_new: () => [number, number, number];
  readonly app_remove_todo: (a: number, b: number) => void;
  readonly app_reset: (a: number) => void;
  readonly app_start: (a: number) => [number, number];
  readonly main: () => void;
  readonly __wbindgen_exn_store: (a: number) => void;
  readonly __externref_table_alloc: () => number;
  readonly __wbindgen_export_2: WebAssembly.Table;
  readonly __wbindgen_free: (a: number, b: number, c: number) => void;
  readonly __wbindgen_malloc: (a: number, b: number) => number;
  readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
  readonly __wbindgen_export_6: WebAssembly.Table;
  readonly __externref_table_dealloc: (a: number) => void;
  readonly wasm_bindgen__convert__closures_____invoke__h238a2881b47d4486: (a: number, b: number) => void;
  readonly closure42_externref_shim: (a: number, b: number, c: any) => void;
  readonly closure30_externref_shim: (a: number, b: number, c: any) => void;
  readonly closure69_externref_shim: (a: number, b: number, c: any, d: any) => void;
  readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;
/**
* Instantiates the given `module`, which can either be bytes or
* a precompiled `WebAssembly.Module`.
*
* @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
*
* @returns {InitOutput}
*/
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
* If `module_or_path` is {RequestInfo} or {URL}, makes a request and
* for everything else, calls `WebAssembly.instantiate` directly.
*
* @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
*
* @returns {Promise<InitOutput>}
*/
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
