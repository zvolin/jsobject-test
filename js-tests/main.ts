import { print_abc } from "../crates/wasm/pkg/wasm.js";

let abc = {
  abcDef: 12345n,
};

print_abc(abc);
