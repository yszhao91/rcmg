# RCMG — Rust Common Math & Geometry

[中文](README.md) · **English**

RCMG is a reusable Rust mathematics and geometry kernel, combining **data structures, numerical computation and geometric operations** for modeling, CAD, simulation, robotics and games. Each capability has one owning crate; native and WASM consumers share its Rust implementation.

[Documentation](https://yszhao91.github.io/rcmg/) · [Categorized examples](https://yszhao91.github.io/rcmg/examples.html) · [Rust API](https://yszhao91.github.io/rcmg/api/rcmg/index.html) · [Module directory](docs/modules/README.md) · [Capabilities and gaps](docs/architecture/mainstream-audit.md) · [Security](https://github.com/yszhao91/rcmg/security/policy)

**Quick start**　 [Rust / Cargo](#rust-quick-start) · [npm / Node / browser TypeScript](#npm)

## See the algorithms

### [Twin duct · Four synchronized views](https://yszhao91.github.io/rcmg/demos/sweep-comparison/)

[![Twin duct · Four synchronized views](docs/gallery/sweep.png)](https://yszhao91.github.io/rcmg/demos/sweep-comparison/)

Drag to orbit all four views. Change the bend radius from 5 m to 4 m and watch the tangent points move in Fillet and Mixed. Round keeps the original corner and uses the profile offset as its outer radius. The transparency control reveals both ducts.

### Engineering and modeling · Select an image to run

| [Flange Boolean](https://yszhao91.github.io/rcmg/examples/showcase-boolean-flange/difference.html) | [Railway pier](https://yszhao91.github.io/rcmg/examples/showcase-civil-railway/streamlined.html) | [Tunnel portal](https://yszhao91.github.io/rcmg/examples/showcase-civil-portal.html) |
| :---: | :---: | :---: |
| [![Flange Boolean](docs/gallery/flange.png)](https://yszhao91.github.io/rcmg/examples/showcase-boolean-flange/difference.html) | [![Railway pier](docs/gallery/railway.png)](https://yszhao91.github.io/rcmg/examples/showcase-civil-railway/streamlined.html) | [![Tunnel portal](docs/gallery/portal.png)](https://yszhao91.github.io/rcmg/examples/showcase-civil-portal.html) |

| Topic | Run an example |
| --- | --- |
| Spatial corners | [Round Join](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/round.html) · [Fillet Sweep](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/fillet.html) · [Mixed](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/mixed.html) · [Square](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/square.html) · [Bevel](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/bevel.html) · [Miter](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/miter.html) |
| Parametric modeling | [Pile group](https://yszhao91.github.io/rcmg/examples/showcase-civil-railway/pile-group.html) · [Viaduct](https://yszhao91.github.io/rcmg/examples/showcase-civil-viaduct.html) · [Hole array](https://yszhao91.github.io/rcmg/examples/showcase-boolean-copy-array/nine.html) · [BIM quantities](https://yszhao91.github.io/rcmg/examples/showcase-bim-quantities/wall.html) |
| Arcs and linkages | [Major arc sagitta](https://yszhao91.github.io/rcmg/examples/showcase-constraint-arc-sagitta-points/reflex.html) · [Chord and sagitta](https://yszhao91.github.io/rcmg/examples/showcase-constraint-system-chord-sagitta.html) · [Four-bar linkage](https://yszhao91.github.io/rcmg/examples/showcase-constraint-system-four-bar/raised.html) · [Robot arm IK](https://yszhao91.github.io/rcmg/examples/showcase-robot-position-ik/reach-diagonal.html) |
| Terrain and roads | [Benched cut and fill](https://yszhao91.github.io/rcmg/examples/showcase-terrain-earthwork/benched-hillside.html) · [Variable roadbed](https://yszhao91.github.io/rcmg/examples/showcase-terrain-earthwork/variable-formation.html) · [Route clipping](https://yszhao91.github.io/rcmg/examples/showcase-terrain-vector-clip/mountain-bend.html) |
| Planet tiles | [Lunar descent](https://yszhao91.github.io/rcmg/examples/showcase-planet-tiles/lunar-descent.html) · [Parent fallback](https://yszhao91.github.io/rcmg/examples/showcase-planet-tiles/parent-fallback.html) · [Polar coverage](https://yszhao91.github.io/rcmg/examples/showcase-planet-tiles/polar-cap.html) |

Web demos track main. Check the [release notes](docs/releases/0.4.0.md) for the API in a published package.

<details>
<summary>More examples of Booleans, offsets, curves and precision</summary>

| What to inspect | Independent demo | Editable inputs |
| --- | --- | --- |
| Union, intersection, difference, XOR, holes and self-intersections | [2D material Boolean](https://yszhao91.github.io/rcmg/examples/showcase-polygon-material.html) | Contours, operation, fill rule and seed |
| Expansion, contraction, splitting and caps | [Contour offset and stroke](https://yszhao91.github.io/rcmg/examples/showcase-polygon-offset.html) | Distance, joins/caps, contours and budgets |
| Native curve split and trim | [Split](https://yszhao91.github.io/rcmg/examples/showcase-curve-split.html) · [Trim](https://yszhao91.github.io/rcmg/examples/showcase-curve-trim.html) | Native parameters, family, rational weights and small features at large coordinates |
| Editable Bezier offset segments | [Cubic offset fitting](https://yszhao91.github.io/rcmg/examples/showcase-cubic-offset-fit.html) | Native intervals, fit tolerance, control polygons and cumulative budgets |
| Curve offsets and sampling deviation | [Planar](https://yszhao91.github.io/rcmg/examples/showcase-curve-offset-planar.html) · [Spatial](https://yszhao91.github.io/rcmg/examples/showcase-curve-offset-spatial.html) · [Variable distance](https://yszhao91.github.io/rcmg/examples/showcase-curve-offset-variable.html) | Controls, distance, strategy, tolerance and budgets |
| Planar intersections and coverage | [Segments](https://yszhao91.github.io/rcmg/examples/showcase-planar-line-query.html) · [Bezier](https://yszhao91.github.io/rcmg/examples/showcase-planar-bezier-query.html) | Scale, shallow crossings, overlaps, multiple candidates and unresolved domains; native f32 XY queries |
| Self-intersection of one curve | [Native parameters and coverage](https://yszhao91.github.io/rcmg/examples/showcase-planar-self-query.html) | Fold, monotone proof, XY projection and closed endpoints; bounded public acceptance; uncertified regions remain explicit |
| Offsets preserving Line / Circle / Arc | [Line](https://yszhao91.github.io/rcmg/examples/showcase-analytic-line-offset.html) · [Circle and arc](https://yszhao91.github.io/rcmg/examples/showcase-analytic-circular-offset.html) | Left-side orientation, precision, scale, support-curve picking and radius collapse |
| Wide native domains and periodic endpoints | [Native parameter preservation](https://yszhao91.github.io/rcmg/examples/showcase-native-domain-mapping.html) | f32/f64, native parameter, control value and periodicity |
| Curve crossings, tangency and unresolved search | [Curve–plane search](https://yszhao91.github.io/rcmg/examples/showcase-curve-plane-search.html) | Plane height, family, tolerance and region budgets |
| Full-interval identity and XY degeneracy | [Identity proof](https://yszhao91.github.io/rcmg/examples/showcase-curve-coincidence-proof.html) · [XY degeneracy](https://yszhao91.github.io/rcmg/examples/showcase-curve-planar-degeneracy.html) | Both native intervals, scale, tolerance and rounded-point aliasing |
| Angle derivatives at extreme scales | [Angle autodiff](https://yszhao91.github.io/rcmg/examples/showcase-atan2-differentiation.html) | Direction, decimal scale, derivative variables and order |
| Interacting geometric constraints | [Rectangle constraint system](https://yszhao91.github.io/rcmg/examples/showcase-constraint-system-rectangle.html) | Target dimensions and initial geometry; more constraints in the sidebar |
| Repeated cuts and periodic surfaces | [3D copy array](https://yszhao91.github.io/rcmg/examples/showcase-boolean-copy-array.html) | Count, spacing, size and operation steps |
| Thin intersections and representation limits | [3D Boolean precision](https://yszhao91.github.io/rcmg/examples/showcase-boolean-precision.html) | Scale, thin intersections and storage-precision scenarios |

Demos call the native Rust/WASM kernel; Three.js only displays its output. Edit parameters, select presets or replay generated inputs by seed; inspect original receipts and Rust source, or copy and execute JS/TS. Budget rejection, empty results and valid geometry remain distinct. The [example catalog](docs/examples/README.md) records coverage and verification separately; one successful example does not certify its entire algorithm family.

</details>

<details>
<summary>Release and distribution notes</summary>

> **[0.4.0 · Release 3 + 4](docs/releases/0.4.0.md)** adds directed arc editing, face history, 57 geometric relations, parametric engineering models and native MCP. Use the installation commands below once 0.4.0 is available on both registries.

> **Previous release 0.2.0.** This version added formal f64 material Booleans, offsets/strokes, ordinary 2D Delaunay and its same-graph Voronoi dual with concave/holed clipping. Rust and npm/TypeScript call the same Owners; original u64 identities, duplicate cohorts, adjacency and atomic edits are preserved. The npm surface has 10 functions, 11 classes and 5 enums, not 26 algorithms.
> Source/CI/Pages, registry installation and GitHub Release are separate gates. Current channel status and limitations are recorded in [the release ledger](docs/releases/0.2.0.md); check each distribution channel in that ledger. [Contracts and integration](docs/WEB_AND_RUST_USAGE.md).

</details>

## Capability map

All crate short names below have the `rcmg-` prefix. Consult each crate README and Rustdoc for exact types, signatures and limits.

| Category | Data structures and representative capabilities | Crates |
| --- | --- | --- |
| Foundation | Generic vectors/matrices/quaternions, graphs, disjoint sets, generational handles, revision DAGs and cache relationships | `core`, `traits` |
| Numerics | Outward-rounded intervals, expansion signs, dense/sparse algebra, integration, automatic differentiation, optimization, statistics and tensors | `scalar`, `linalg`, `calculus`, `optim`, `stats`, `tensor` |
| Geometry, curves and surfaces | Primitives, distances/projections/intersections, Bézier/B-spline/NURBS, native-parameter evaluation and derivatives | `geometry`, `curve`, `surface` |
| Mesh and topology | Polygon-with-holes and constrained triangulation, subdivision/attribute transfer, simplification, B-Rep, material Boolean and offsets | `mesh`, `topo`, `algo` |
| Spatial and collision | BVH, KD/Octree and related indices, candidate queries, collision and contact | `spatial`, `collision` |
| Constraints and domains | Constraint solving, CAD features/exchange, rigid bodies, robotics, BIM, games and autonomous calculations | `constraints`, `cad`, `physics`, `robot`, `bim`, `game`, `ai`, `autonomous` |
| Platforms and exchange | SIMD/scalar paths, GPU interfaces, DXF and explicit language bindings | `simd`, `gpu`, `dxf`, `ffi` |

The root `rcmg` assembles these crates through features; consumers may depend directly on an owner. The [module directory](docs/modules/README.md) locates public APIs; the [mainstream audit](docs/architecture/mainstream-audit.md) distinguishes implemented, partial, candidate and unlocated capabilities. Names, registered interfaces and test counts are not evidence of completeness or production maturity.

## Rust quick start

Requires **Rust 1.94+**. This is the crates.io declaration for this version. First-time registration proceeds in dependency order; the package version must be present on crates.io before installing. A fixed-source alternative follows below:

```toml
[dependencies]
rcmg = { version = "=0.4.0", default-features = false, features = ["algorithm"] }
```

Alternatively, run this inside your Cargo project:

```sh
cargo add rcmg@0.4.0 --no-default-features --features algorithm
```

For a fixed Git source, replace the dependency with `rcmg = { git = "https://github.com/yszhao91/rcmg", tag = "v0.4.0", default-features = false, features = ["algorithm"] }`. Use one consistent source/revision for shared RCMG types; a registry package and a Git package have distinct identities.

Save this complete program as `src/main.rs` and run `cargo run`. It finds closest points and a squared-distance interval for two parallel segments:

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
    println!("squared distance interval = [{}, {}]", squared.lower(), squared.upper());
    Ok(())
}
```

Coordinates and absolute length tolerance must share a unit; squared distance uses its square, and angles use radians. The library does not infer metres or millimetres. Generic APIs preserve the selected `f32`/`f64` type; this does not establish equivalent precision throughout every CAD author, storage and automatic-differentiation path.

The same `ParametricCurve<T>` / `Curve<T>` supports primitive f32/f64 and forward AD, including analytic jets, controls and fallible fixed-rule length. `rcmg-traits` owns the shared scalar contract. CAD projects variables into those owners while retaining f32 author storage. See the [curve contract and migration](crates/rcmg-curve/PARAMETRIC_CONTRACT.md); f64 split, trim and editable offsets use that same type. Sampled offset error is not a continuous certificate; branch differentiability and representable-range limits remain explicit.

Commit your application's `Cargo.lock`. When combining with `xor-render`/`xor-ui`, use their validated complete `rev` consistently for all `rcmg-*` dependencies to avoid distinct public type identities. The root defaults to `full`; selective features and optional FFT are documented in [Cargo.toml](Cargo.toml) and the [integration guide](docs/WEB_AND_RUST_USAGE.md).

## npm

```sh
npm install @xort/rcmg@0.4.0
```

The `0.4.0` package includes `.d.ts`, Node and browser entries. Node imports from `@xort/rcmg` and initializes synchronously. Browsers import from `@xort/rcmg/web` and first `await init()`. Their initialization paths differ.

**Node.js:** save as `demo.mjs` and run `node demo.mjs`. The root entry does not call `init()`.

```js
import { triangulatePolygon } from '@xort/rcmg';

const indices = triangulatePolygon(
  new Float64Array([0, 0, 1, 0, 0, 1]),
  new Uint32Array([3]), 1e-9, 100000,
);
console.log(indices.length / 3); // 1
```

**Browser + TypeScript (Vite project):** put this in `src/main.ts`. `?url` makes the bundler deploy the actual WASM asset rather than guessing an adjacent path.

```ts
import init, { triangulatePolygon } from '@xort/rcmg/web';
import wasmUrl from '@xort/rcmg/web/rcmg_ffi_bg.wasm?url';

async function main() {
  await init({ module_or_path: wasmUrl });
  const indices: Uint32Array = triangulatePolygon(
    new Float64Array([0, 0, 1, 0, 0, 1]),
    new Uint32Array([3]), 1e-9, 100000,
  );
  console.log(indices.length / 3); // 1
}
void main();
```

The Vite TS project must include `vite/client` types. The package includes `.d.ts`; no `@types/rcmg` is required. Use TypeScript `moduleResolution: "Bundler"`, or `"NodeNext"` for Node TS projects. A bare browser cannot resolve npm package names: provide an import map/deployed module URL and host the WASM file. See [Web integration](docs/WEB_AND_RUST_USAGE.md) and the [package README](https://www.npmjs.com/package/@xort/rcmg).

| Call surface | Current contract |
| --- | --- |
| Native Rust | Structures and algorithms selected by crate/feature; platform and input domains verified individually |
| Rust compiled to WASM | The Rust APIs remain available; files, threads, Python and GPU integration require host support, beyond compilation |
| npm 0.4.0 | Fourteen functions plus owned result/options/graph classes and enums; the seven existing functions remain: `segmentClosestPair`, `triangulatePolygon`, `transformPoints4`, `sampleBezier3`, `queryBvh`, `isolatePolynomialRoots`, `samplePolynomial` |
| Web example consumers | Independent `runExample` demonstration ABI using the same kernels; not additional stable general-purpose npm APIs |

Arrays incur copies across the WASM boundary. Budgets usually count work items or points, rather than milliseconds or process peak memory. Hosts should put large computations in Workers. Stable bindings, example ABIs, target compilation and runtime acceptance are recorded separately.

## Boundaries and Release status

- Material Boolean, contour offset and sampled curve offset have different contracts. Sampled deviation is not a continuous certificate for arbitrary curves.
- Strict PSLGs require noncrossing atomic constraints prepared by the caller. Candidates are not exact hits; rejection, unknown, nonconvergence and empty results are distinct states.
- The legacy point-translation offset entry is retired. Material, curve and solid offsets have distinct input contracts. Unimplemented CUDA/CANN backends explicitly reject operations rather than acknowledging fake success; GPU interfaces do not certify acceleration.
- The specified native f64/Curve/AD contracts have bounded acceptance. BRep authors still use f32; complete nonlinear certificates, general surface relationships and production-scale acceptance for every algorithm remain open. Eight-hole and Curve timings apply only to the recorded CPU, optimization settings and corpus. Package availability, executable consumer evidence and release tags are separate checks; consult the corresponding channel records. See the [audit and implementation order](docs/architecture/mainstream-audit.md).

[Changes and API migrations](docs/CHANGELOG.md) track current work. GitHub, CI, Pages, Cargo archive verification and registry publication have separate acceptance checks. A preview is not a non-preview Release; successful packaging is not installation from crates.io.

## Documentation and contribution

[Reading route](docs/START_HERE.md) · [Module directory](docs/modules/README.md) · [API reference](docs/RCMG-API-REFERENCE.md) · [Example source](examples/showcase/README.md) · [Contribution guide](docs/CONTRIBUTING.md) · [Architecture and ownership](ARCHITECTURE.md) · [Documentation index](docs/README.md)

Changes must preserve canonical data, units, error/budget contracts and one algorithm owner, with independent references, native/WASM checks and adjustable examples. Both READMEs cover the same scope; shared lab pages do not imply a fully translated website.

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Third-party sources and data retain their notices. Distribution `SOURCES.json`, license attachments and package provenance records provide traceability.
