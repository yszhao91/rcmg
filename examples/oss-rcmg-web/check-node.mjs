import { createRequire } from "node:module";
import { verify } from "./contract.mjs";
const require = createRequire(import.meta.url);
const result = verify(require("./pkg-node/rcmg_ffi.js"));
console.log(JSON.stringify({ ...result, xy: [...result.xy], indices: [...result.indices] }));
