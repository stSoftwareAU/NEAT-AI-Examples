// Warms the cache the OSS Scanner image needs offline
// (https://github.com/anthropics/oss-scanner). Run from the repository root
// during the image build, while the network is still available.
//
// Activates a creature once, so NEAT-AI downloads its WASM activation bundle
// (and the dynamically imported glue module) into NEAT_AI_WASM_CACHE_DIR and
// DENO_DIR.

import { Creature } from "@stsoftware/neat-ai";

const output = new Creature(2, 1).activate(Float32Array.of(0, 1));
console.log(`WASM activation ok: ${output[0]}`);
