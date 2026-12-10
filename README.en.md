# RCMG — Rust Common Math & Geometry

[中文](README.md) · **English**

RCMG is a Rust library of mathematics, computational geometry and reusable domain kernels: vectors, matrices, spatial indexes, curves, surfaces, meshes, topology, physics simulation and other domain computations. Each capability has one classified owner crate; Rust callers and language bindings share that kernel.

[Documentation and live labs](https://yszhao91.github.io/rcmg/) · [Rust API](https://yszhao91.github.io/rcmg/api/rcmg/index.html) · [Module directory](docs/modules/README.md) · [Examples and verification](docs/examples/README.md) · [GitHub](https://github.com/yszhao91/rcmg)

**Algorithm architecture gate: classify the capability, layer, unique owner, shared contract and domain adapter in RCMG before adding, migrating or filling an implementation.** Xor and other consumers must not create parallel general-purpose algorithms. If the taxonomy does not fit, review and revise the RCMG architecture first. See the [module and ownership rules](ARCHITECTURE.md#goal).

This is a **0.1 development release**. Source, GitHub Pages and the npm WASM preview are public; Rust crates.io packages are still being prepared. Rust consumers can use Git or a local path. Having a module does not certify every algorithm, platform or production workload.

## Find a capability by problem

| What you need | Data structures and algorithms | Crates | Example |
| --- | --- | --- | --- |
| Represent, transform and organize data | Vectors, matrices, quaternions, graphs, disjoint sets, generational handles and revision relationships | `core`, `traits` | [Homogeneous transforms](https://yszhao91.github.io/rcmg/labs.html#transform) |
| Measure distance, project and intersect | Primitives, checked closest points/distance intervals, certified orientation predicates with explicit numerical-range errors | [`geometry`](crates/rcmg-geometry/src/lib.rs) | [Closest segment pair](https://yszhao91.github.io/rcmg/labs.html#segments) |
| Process planar regions and meshes | Polygons with holes, strict atomic PSLGs, provenance/material regions, budgeted Loop/Catmull–Clark subdivision and attributes | [`mesh`](crates/rcmg-mesh/src/lib.rs) | [Polygon triangulation](https://yszhao91.github.io/rcmg/labs.html#polygons) |
| Represent and evaluate curves/surfaces | Bézier/B-splines/NURBS, analytic second-order surface jets, normals and principal curvature in native parameter domains | [`curve`](crates/rcmg-curve/src/lib.rs), [`surface`](crates/rcmg-surface/src/lib.rs) | [Cubic curve](https://yszhao91.github.io/rcmg/labs.html#bezier) |
| Modify geometry and preserve topology | B-Rep edges/faces/shells, parameter boundaries, Boolean operations and topology validation | `topo`, `algo` | [3D Boolean](https://yszhao91.github.io/rcmg/labs.html#showcase-solid-boolean); arbitrary surfaces and full topology workflows require separate acceptance |
| Accelerate spatial and collision queries | BVH, KD/Octree, ray/box candidates, budgeted traversal, collision and contact; candidates are not exact hits | [`spatial`](crates/rcmg-spatial/src/lib.rs), `collision` | [BVH](https://yszhao91.github.io/rcmg/labs.html#bvh), [collision](examples/collision_detection.rs) |
| Solve numerical and constraint problems | Outward intervals, expansion signs/root isolation, checked SVD/eigensolvers with convergence diagnostics, integration, statistics, tensors and constraints | `scalar`, `linalg`, `calculus`, `stats`, `tensor`, `optim`, `constraints` | [Polynomial roots](https://yszhao91.github.io/rcmg/labs.html#roots), [linear algebra](examples/math_advanced.rs) |
| Compose domain calculations | CAD features/exchange, rigid bodies, robotics, BIM, games and autonomous-system adapters | `cad`, `physics`, `robot`, `bim`, `game`, `ai`, `autonomous` | [CAD](examples/cad_features.rs), [rigid body](examples/physics_simple.rs), [robotics](examples/robot_ik.rs) |
| Use platform and language interfaces | SIMD/scalar fallbacks, GPU interfaces, C/Python/JavaScript bindings | `simd`, `gpu`, `ffi` | [Integration contracts](docs/WEB_AND_RUST_USAGE.md) |

All short crate names have the `rcmg-` prefix. The [complete 27-crate directory](docs/modules/README.md) links source and design documents; design goals are not completion evidence. The root `rcmg` facade assembles capabilities rather than providing a second set of algorithms.

Existing reusable Rust entry points include `Interval64`, `Expansion64`, `SVD3::decompose_checked`, `triangulate_planar_constraints_with_work`, `subdivide_catmull_clark_with_attributes`, `BVH::traverse_ray` and `evaluate_nurbs_surface_jet`. Missing JS/Web demos do not mean these algorithms are unimplemented. Strict PSLGs require noncrossing atomic constraints prepared by the caller, preserving provenance and material regions; they do not automatically repair arbitrary crossing input. Certified numerics also have explicit exponent-domain, output-range or budget gates.

**Specific limits:** `rcmg-algo::offset_curve` currently translates a point sequence along a constant normal. It is not a general contour offset/stroke implementation with joins, caps, self-intersection resolution and topology handling. `rcmg-gpu` contains placeholder backends and is not evidence of validated GPU acceleration. General surface intersections, Boolean/offset completeness and scaling performance require per-interface validation. Domain crates are not complete CAD, BIM or game applications.

## Rust: installation and a first query

Requires **Rust 1.94+**. Use the public Git source:

```toml
[dependencies]
rcmg = { git = "https://github.com/yszhao91/rcmg", default-features = false, features = ["algorithm"] }
```

For a sibling checkout, replace `git` with `path = "../rcmg"`. Commit your application's `Cargo.lock`; production releases can also pin a full Git `rev` that you have validated. No installation command for an unpublished crates.io version is implied here.

When combining with `xor-render` / `xor-ui`, use their validated full Git `rev` for every `rcmg-*` dependency. Different revisions create different public type identities in Cargo. A documentation update does not imply a runtime dependency upgrade; consult those libraries' actual dependency declarations.

The root defaults to `full`. For selective integration, `math` includes `core`, `geometry` includes `math`, and `algorithm` includes `geometry`. See [Cargo.toml](Cargo.toml) for domain/platform features, or depend directly on the required child crate.

Find the closest points and a squared-distance interval for two parallel segments:

```rust
use rcmg::{
    core::XYZ,
    geometry::primitives::segment_pair::closest_segment_pair_checked,
    numerics::scalar::Tolerance,
};

fn main() -> Result<(), String> {
    let tolerance = Tolerance::new(1e-6, 1e-12, 1e-8, 1e-10)
        .map_err(|error| format!("{error:?}"))?;
    let pair = closest_segment_pair_checked(
        XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 2.0, 0.0), XYZ::new(1.0, 2.0, 0.0), tolerance,
    ).map_err(|error| error.to_string())?;
    let squared = pair.minimum_squared_distance;
    assert!(squared.lower() <= 4.0 && squared.upper() >= 4.0);
    Ok(())
}
```

Coordinates and absolute length tolerance share the caller's unit; squared distance uses its square. The library does not infer metres or millimetres. Angular tolerance is in radians; relative and parameter tolerances are dimensionless.

The [independent Rust consumer](https://github.com/yszhao91/rcmg/blob/HEAD/examples/oss-rcmg-rust/README.md) also triangulates a polygon with a hole, checking area, winding and original vertex indices. Run from the **standalone RCMG repository root**:

```sh
cargo run --manifest-path examples/oss-rcmg-rust/Cargo.toml
cargo test --manifest-path examples/oss-rcmg-rust/Cargo.toml
cargo check --no-default-features --features algorithm --lib
```

In the Xor source tree, the library lives in `rcmg/` and consumers in Xor's root `examples/`. Add `--manifest-path rcmg/Cargo.toml` to root-library commands.

## WASM and JavaScript / TypeScript

| Call surface | Current scope | What it does not establish |
| --- | --- | --- |
| Native Rust | Public data structures and algorithms selected by crate/feature | Certification of all input domains, platforms or performance |
| Rust → WASM | The original Rust API; checked `geometry`, `algorithm` and `cad` combinations are recorded in the catalog | Browser runtime support for every `full` feature |
| JavaScript / TypeScript | **7 explicit array APIs** in `rcmg-ffi`, with generated type declarations | JS exports for every type in all 27 Rust crates |
| Web labs | Production FFI pages and independent Rust/WASM consumer pages; consult the single catalog for current counts and coverage | Bindings or visualization for every algorithm and Rust type |

| JS API | Input/output contract | Live demo |
| --- | --- | --- |
| `segmentClosestPair` | Four XYZ endpoints and four tolerances → closest parameters/points and squared-distance bounds | [Segments](https://yszhao91.github.io/rcmg/labs.html#segments) |
| `triangulatePolygon` | Flat XY, cumulative ring ends, tolerance and budget → triangles of original vertex indices | [Polygons](https://yszhao91.github.io/rcmg/labs.html#polygons) |
| `transformPoints4` | Column-major 4×4 matrix and flat XYZW → homogeneous results, without division by w | [Transforms](https://yszhao91.github.io/rcmg/labs.html#transform) |
| `sampleBezier3` | Four XYZ control points and [0,1] parameters → cubic samples from the original f64 NURBS kernel | [Curve](https://yszhao91.github.io/rcmg/labs.html#bezier) |
| `queryBvh` | Bounds exactly representable as f32, a query box and budgets → original tree nodes and input IDs | [BVH](https://yszhao91.github.io/rcmg/labs.html#bvh) |
| `isolatePolynomialRoots` | Ascending coefficients, closed interval, three tolerances and depth → root intervals, residuals and termination | [Roots](https://yszhao91.github.io/rcmg/labs.html#roots) |
| `samplePolynomial` | Ascending coefficients, parameters and budget → polynomial samples | [Function plot](https://yszhao91.github.io/rcmg/labs.html#roots) |

Build the local Web package from the standalone repository root:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.118 --locked
cargo build -p rcmg-ffi --features javascript --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/debug/rcmg_ffi.wasm --target web --out-dir examples/oss-rcmg-web/pkg
node examples/oss-rcmg-web/serve.mjs
```

The `wasm-bindgen` CLI must match the locked version. Adjust artifact paths for a custom target directory. From the Xor root, add `--layout xor` to the server command. Use the HTTP address, not `file://`. See the [Web example guide](https://github.com/yszhao91/rcmg/blob/HEAD/examples/oss-rcmg-web/README.md).

A page module or TypeScript project can call the generated package:

```ts
import init, { triangulatePolygon } from "./pkg/rcmg_ffi.js";
await init();

const indices: Uint32Array = triangulatePolygon(
  new Float64Array([0,0, 4,0, 4,4, 0,4, 1,1, 1,3, 3,3, 3,1]),
  new Uint32Array([4, 8]), 1e-9, 100000,
);
console.log(indices.length / 3); // 8 triangles; material area = 16 - 4 = 12
```

The npm preview [`@xort/rcmg@0.1.0-preview.1`](https://www.npmjs.com/package/@xort/rcmg) is published. Install it with `npm install @xort/rcmg@next`. In browsers, import from `@xort/rcmg/web` and `await init()`. In Node, import from `@xort/rcmg`; initialization is synchronous and there is no Web `init` call. The published package has packaging, Node, TypeScript and HTTP consumption checks; its `PROVENANCE.json` records source and build identities. Its README and `.d.ts` document all seven APIs and array layouts.

Arrays are copied across the WASM boundary. Budgets count algorithm work items, not milliseconds or total memory. Put large synchronous jobs in a host-managed Worker. Invalid inputs throw; reaching a root-isolation depth limit is not convergence. Native files, threads, Python and GPU functionality do not acquire browser support merely by compiling to WASM.

## Example coverage and remaining work

Start with the [complete example directory](https://yszhao91.github.io/rcmg/examples.html), organized by capability. The [documentation map](https://yszhao91.github.io/rcmg/start.html) separates getting started, interactive exploration, module references and verification records.

The [single catalog](docs/examples/catalog.json) maintains native, Web and workflow entries by category; this page does not duplicate changing counts. It tracks source, compilation, execution, interaction and online availability separately. Tests are not counted as examples.

| Scope | Evidence / remaining work |
| --- | --- |
| Six production FFI Web cases | Segments, polygons, transforms, curves, BVH and roots use the seven production bindings; consult the catalog for verification inputs and artifact identities |
| Independent example consumer | Linear solve, integration, statistics, tensor, optimization, LCP, SAT, 3D Boolean, noise, shortest path, subdivision, NURBS surface, SIMD, point-cloud normals, robotics, physics, PID, CAD extrusion, BIM quantities, union/rollback sets, dependency graphs, generational handles, interval schedules, dynamic connectivity, sparse storage and interval arithmetic; [source and integration](examples/showcase/README.md) |
| Independent Rust consumer | Native calls and WASM target checks; not a substitute for consumers of every module |
| Six domain Rust examples | Compilation checked; execution and interactive Web adaptations are not complete |
| Six measurement programs | Consult the catalog for each compilation/execution status; microbenchmarks do not establish production performance |
| Modules without direct examples | `gpu` and `traits`. `topo` now has material Boolean/offset and original inner-boundary assignment examples, which do not certify every topology workflow. Missing examples and missing implementations are different issues |

The documentation homepage provides a persistent categorized example sidebar with search and direct links to individual input scenarios. The same menu remains available in examples and other documents. Preview, copyable JS/TS and original Rust source have separate tabs. Parameters sit on the right on desktop and before the result on narrow screens. Numbers/sliders, choices and point/matrix fields directly update the original WASM result, with input and metric changes shown together. Ordinary edits preserve the view and display scale; “Fit view” reframes it. Presets, seeds, JSON and diagnostics remain available in separate layers. The new cases use the independent consumer's `runExample` ABI; they do not add APIs to the published npm package. Expand the capability table to inspect the registered Rust ownership families and example gaps. Registration is not implementation certification, and one example does not demonstrate every algorithm in its family.

The Web cases demonstrate their explicitly scoped usage; **examples for all algorithms and structures are not complete**. The explorer also provides searchable concrete structure backends and compiler-documented public types/functions, with implementation bindings, registry states and related-usage gaps. Public paths include aliases, errors and helpers and are not an algorithm count. Every interactive case supports fresh random inputs, seed replay and editable JSON; replay requires the same case, seed and generator version.

Priorities are real visual consumers of existing public data structures/algorithms, followed by broader bindings. Constant-width straight-edge planar material offsets/strokes have dedicated examples. Variable-width/surface/3D offsets, fillets, complex surface intersections, Boolean topology completeness, GPU backends and large workloads need their own acceptance evidence. A successful case does not establish general completeness.

The geometry focus includes all 50 current constraint variants, eight composite solver systems, six staged modeling/scene-scope cases and five exact solid Boolean groups. Topic filters separate dimensions, point/line relations, circles/arcs, parametric curves, composite systems, modeling and Boolean operations. Native snapshots use one display extent. See [workflow contracts](examples/showcase/README.md#几何重点案例--geometry-workflows); WASM interaction and Pages deployment retain separate catalog statuses.

## Documentation, contribution and licensing

- [Module directory](docs/modules/README.md): locate data structures, algorithms and their source owners.
- [API quick reference](docs/RCMG-API-REFERENCE.md) and [Rustdoc](https://yszhao91.github.io/rcmg/api/rcmg/index.html): common calls and exact public signatures.
- [Integration guide](docs/WEB_AND_RUST_USAGE.md): Rust/WASM/language-binding platform contracts.
- [Contribution guide](docs/CONTRIBUTING.md) and [current architecture](ARCHITECTURE.md) and [source capability registry](src/architecture.rs): one kernel, numerical contracts, budgets, independent references and acceptance requirements.
- [Documentation index](docs/README.md): current guidance versus historical designs. Both READMEs cover the same scope; shared API/lab pages do not imply that the entire site is translated.

The standalone repository builds/deploys Pages through `.github/workflows/pages.yml`; pull requests build without deployment. Content comes from the source Markdown, status from the catalog. Site assembly requires actual WASM, Rustdoc and license files. After generating the actual WASM package above, run from the standalone root:

```sh
cargo doc --no-deps -p rcmg
python scripts/build_site.py --output _site
npm ci --prefix docs
npm --prefix docs run docs:build -- --assets-root _site --ffi-root examples/oss-rcmg-web/pkg --showcase-root examples/showcase/pkg
node docs/node_modules/vitepress/bin/vitepress.js preview docs
```

Asset assembly does not invoke Cargo. `_site` must not already exist; missing WASM, API documentation or licenses cause failure. Set the repository Pages source to GitHub Actions.

Code is licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Third-party sources, vendor code and numerical data retain their original notices. Distribution `SOURCES.json`, license attachments and package provenance records allow source verification. Repository licenses do not grant rights to external private project assets.
