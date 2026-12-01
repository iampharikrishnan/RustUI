/* tslint:disable */
/* eslint-disable */

export function bench_batch(n: number): string;

export function bench_direct(n: number): string;

/**
 * Event listener cleanup through fastui-browser `events::Listener`.
 */
export function event_cleanup(): number;

export function fetch_abort(url: string): Promise<string>;

export function fetch_error(url: string): Promise<string>;

export function fetch_ok(url: string): Promise<string>;

export function fetch_report(url: string): Promise<string>;

export function get_count(): number;

export function keyed_clear(): void;

export function keyed_count(): number;

export function keyed_insert(key: string, value: string): void;

export function keyed_remove(key: string): void;

export function keyed_reorder_reverse(): void;

export function main(): void;

/**
 * Observer cleanup through fastui-browser `events::observers`.
 */
export function observer_cleanup(): Promise<number>;

export function router_back(): void;

export function router_current(): string;

export function router_match(pattern: string, location: string): string;

export function router_push(path: string): void;

export function router_replace(path: string): void;

export function set_count(value: number): void;

export function set_enabled(value: boolean): void;

export function set_label(value: string): void;

export function set_style_value(value: string): void;

export function storage_roundtrip(): string;

export function worker_roundtrip(payload: string): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly bench_batch: (a: number) => [number, number];
    readonly bench_direct: (a: number) => [number, number];
    readonly event_cleanup: () => number;
    readonly fetch_abort: (a: number, b: number) => any;
    readonly fetch_error: (a: number, b: number) => any;
    readonly fetch_ok: (a: number, b: number) => any;
    readonly fetch_report: (a: number, b: number) => any;
    readonly get_count: () => number;
    readonly keyed_clear: () => void;
    readonly keyed_count: () => number;
    readonly keyed_insert: (a: number, b: number, c: number, d: number) => void;
    readonly keyed_remove: (a: number, b: number) => void;
    readonly keyed_reorder_reverse: () => void;
    readonly main: () => void;
    readonly observer_cleanup: () => any;
    readonly router_back: () => void;
    readonly router_current: () => [number, number];
    readonly router_match: (a: number, b: number, c: number, d: number) => [number, number];
    readonly router_push: (a: number, b: number) => void;
    readonly router_replace: (a: number, b: number) => void;
    readonly set_count: (a: number) => void;
    readonly set_enabled: (a: number) => void;
    readonly set_label: (a: number, b: number) => void;
    readonly set_style_value: (a: number, b: number) => void;
    readonly storage_roundtrip: () => [number, number, number, number];
    readonly worker_roundtrip: (a: number, b: number) => [number, number];
    readonly wasm_bindgen_a8e1139daaf392c4___convert__closures_____invoke___alloc_e55a19737d9c830c___vec__Vec_web_sys_bfce5d1126d16802___features__gen_MutationRecord__MutationRecord___web_sys_bfce5d1126d16802___features__gen_MutationObserver__MutationObserver______true_: (a: number, b: number, c: number, d: number, e: any) => void;
    readonly wasm_bindgen_a8e1139daaf392c4___convert__closures_____invoke___js_sys_53ec88f4075166ca___Function_fn_wasm_bindgen_a8e1139daaf392c4___JsValue_____wasm_bindgen_a8e1139daaf392c4___sys__Undefined___js_sys_53ec88f4075166ca___Function_fn_wasm_bindgen_a8e1139daaf392c4___JsValue_____wasm_bindgen_a8e1139daaf392c4___sys__Undefined_______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_a8e1139daaf392c4___convert__closures_____invoke___wasm_bindgen_a8e1139daaf392c4___JsValue__core_6a51abefd5362b2___result__Result_____wasm_bindgen_a8e1139daaf392c4___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_a8e1139daaf392c4___convert__closures_____invoke___web_sys_bfce5d1126d16802___features__gen_ErrorEvent__ErrorEvent______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_a8e1139daaf392c4___convert__closures_____invoke___web_sys_bfce5d1126d16802___features__gen_ErrorEvent__ErrorEvent______true__29: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_a8e1139daaf392c4___convert__closures_____invoke___web_sys_bfce5d1126d16802___features__gen_ErrorEvent__ErrorEvent______true__30: (a: number, b: number, c: any) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __externref_drop_slice: (a: number, b: number) => void;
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
