# JavaScript Runtime and Extension Architecture Evaluation

Status: architectural evaluation only. No JavaScript engine dependency or application code has been added.

## Product decision

JavaScript is a first-class extension and automation language in Animcraft. It will support:
- User-authored scripts and reusable scripts.
- Plugins that add tools and workflows.
- Animation scripting for timeline tracks, keyframes, transforms, and supported SVG element properties.
- Effect definitions and effect-parameter automation.
- Extension APIs for project assets and editor capabilities.
- Declarative extension UI contributions rendered by the native Kotlin editor.

JavaScript is not the owner of the renderer, project file format, GPU device, or core timeline state. Rust remains the authoritative application core; Kotlin remains the Android UI/platform layer.

## Candidate engines

### QuickJS-NG through rquickjs — first prototype candidate

- QuickJS-NG is a small embeddable engine and is MIT-licensed.
- rquickjs is a high-level Rust binding for QuickJS-NG and documents Runtime/Context abstractions.
- Important Android caveat: the published pre-generated binding targets listed by rquickjs do not include Android. Its documentation says other targets need the bindgen feature. Android NDK, clang/libclang, cross-compilation, ARM64, and ARM32 therefore need a real CI prototype before adoption.
- Do not assume that the upstream engine's language feature claims automatically apply to a particular rquickjs release. Pin exact engine/binding versions and run a defined ECMAScript conformance suite.
- QuickJS-NG is a good fit for a compact embedded scripting runtime, but it is an interpreter and should not execute heavy per-pixel or per-frame workloads.

### Boa — Rust-native comparison candidate

- Boa is an embeddable ECMAScript engine written in Rust.
- It avoids embedding a separate C engine, which may simplify Rust integration and some cross-build concerns.
- Boa describes itself as experimental and reports more than 90% Test262 conformance; this means feature gaps and runtime performance must be measured for the specific Animcraft scripts.
- Build and test it for Android ARM64 and ARM32, then compare startup time, memory, execution speed, compatibility, and binary size with QuickJS-NG.

### Duktape — not preferred for the primary runtime

Duktape is a compact embeddable engine but its older ECMAScript compatibility profile makes it less attractive for a new extension ecosystem that expects modern JavaScript syntax and modules.

### V8 / Hermes — reserve for a changed requirement

These engines may be worth reconsidering if Animcraft later needs a browser/React-Native-like JavaScript environment or substantially higher execution throughput. They introduce a different native integration and binary-size profile. The initial goal is a compact Rust-integrated scripting runtime, not a web browser runtime.

## Canvas-compatible JavaScript drawing API

Animcraft will expose a documented HTML5 Canvas 2D-compatible subset to JavaScript extensions. This is an API compatibility layer, not a requirement to embed a browser or use WebView.

Initial API scope:
- Drawing state: save/restore, transforms, alpha, line width/cap/join, fill/stroke styles.
- Paths: moveTo, lineTo, bezierCurveTo, quadraticCurveTo, arc, rect, closePath.
- Painting: fill, stroke, clearRect, fillRect, strokeRect, clipping, gradients, and image drawing.
- Text and compositing: introduce a documented subset after font/resource and blend-mode behavior are defined.

The host adapter converts Canvas calls into validated, serializable Rust drawing commands. Rust owns document/layer/history state and schedules rendering through the renderer interface; Skia is the target backend. The API must document unsupported browser behavior and must not claim full Canvas/Web compatibility.

Avoid full-surface pixel readback or bitmap copies for each JavaScript operation. Prefer command/path batches and explicit image-resource transfer. Plugin calls must not run on the render thread, and must obey execution, memory, and capability limits.

## Recommended application architecture

```text
Kotlin / Jetpack Compose
  └── Editor UI and Android lifecycle
        |
        v
Rust Animcraft Core
  ├── Project / Scene / Timeline / Asset model
  ├── Stable Extension API (versioned)
  ├── Plugin Manager and Permission Manager
  ├── Script Scheduler / Job Queue
  │     └── JavaScript Runtime Adapter
  │            ├── QuickJS-NG + rquickjs (prototype A)
  │            └── Boa (prototype B)
  ├── Renderer API (Skia target / GLES2 active fallback)\n  ├── Canvas 2D-compatible JavaScript drawing adapter
  ├── SVG document + animation model
  └── Media pipeline (FFmpeg for audio/video decode and export)
```

The runtime adapter isolates engine-specific types. Plugin code must not depend directly on QuickJS/Boa internals. This allows a future engine change without rewriting the public Animcraft Extension API.

## Extension API design

Expose narrow, versioned, documented capabilities rather than raw native pointers:
- `animcraft.project`: read/write approved project metadata and assets through validated commands.
- `animcraft.timeline`: create/update tracks and keyframes; schedule work on the core timeline.
- `animcraft.scene`: query and edit approved scene properties.
- `animcraft.svg`: inspect element IDs/hierarchy and animate supported properties through the canonical Animcraft timeline.
- `animcraft.tools`: register tool metadata, settings schemas, and tool actions.
- `animcraft.effects`: register effect metadata, parameter schemas, and effect graph nodes.
- `animcraft.ui`: contribute declarative panels, menus, commands, and settings schemas that Kotlin renders. Do not allow plugins to inject arbitrary native UI code.
- `animcraft.events`: subscribe to documented lifecycle and project events.

API calls should cross the Rust boundary as validated, serializable commands/results. Do not expose raw EGL, Vulkan, OpenGL, Skia, filesystem, JNI, or Rust pointers to JavaScript.

## Performance model

- JavaScript is for orchestration, tool logic, procedural setup, automation, and keyframe/property generation.
- Rust remains responsible for the real-time render loop, timeline evaluation, geometry processing, and performance-critical algorithms.
- Effects should register declarative parameters/nodes. Heavy pixel processing belongs in native Rust/GPU implementations or a separately validated shader pipeline, not interpreted JavaScript loops.
- JavaScript callbacks must not run synchronously on the render thread. Use bounded queues and explicit scheduling.
- Async work should be dispatched through a controlled host job queue; do not assume browser APIs or Node.js APIs exist.

## Plugin isolation and safety requirements

Treat third-party scripts as untrusted:
1. One isolated runtime/context per plugin or trust domain; no shared mutable globals between unrelated plugins.
2. No implicit filesystem, network, process, dynamic-library, or unrestricted Android API access.
3. Capability-based permissions declared in a plugin manifest; prompt/deny access at the host boundary.
4. Enforce execution interruption/time budgets, memory limits, stack limits, recursion limits, and bounded pending jobs where the selected engine supports them.
5. Validate every host API argument and result; reject stale project/object handles.
6. Catch script exceptions and report plugin-scoped diagnostics without crashing the editor.
7. Provide disable/restart controls for a misbehaving plugin.
8. Do not execute scripts embedded in imported SVG documents. SVG animation import is a separate declarative importer with a documented supported subset.
9. Plugin install/update should use a manifest, version compatibility declaration, permissions, and integrity checks.
10. Do not promise that an in-process JavaScript sandbox is a security boundary against native memory corruption. Keep the exposed surface minimal and evaluate stronger process isolation if the threat model requires it.

## TypeScript and developer experience

- Support JavaScript as the runtime language.
- Support TypeScript as an authoring option by compiling it to JavaScript before execution; no TypeScript VM is required.
- Define TypeScript declaration files for the public `animcraft.*` API.
- Provide plugin templates, API docs, examples, API versioning, and compatibility checks.
- Consider source maps and structured logs for developer diagnostics.

## Prototype acceptance gates

Before choosing the production engine:
- Build and run a minimal script on Android ARM64 and ARM32.
- Verify NDK/clang/bindgen integration for rquickjs; verify Boa's Android target support.
- Run a curated Test262 subset plus Animcraft API tests.
- Measure cold start, script execution, memory use, and native binary/APK size on representative devices.
- Test interrupt/timeout behavior, memory limits, exceptions, repeated plugin create/destroy, and concurrent plugin scheduling.
- Verify no plugin can access ungranted host capabilities.
- Confirm Kotlin and current GLES native renderer remain unchanged during the prototype.

## Recommendation

Prototype QuickJS-NG through rquickjs first because it offers a compact embedded runtime with a Rust binding. Prototype Boa as a comparison because it is Rust-native and may simplify the native dependency chain. Do not commit to either as production engine until Android ARM64/ARM32 builds, conformance, performance, binary size, and isolation gates pass.

Keep JavaScript as an extension/control plane. Keep Rust as the deterministic application and rendering core. Keep Kotlin as the native Android UI and lifecycle layer.

## Upstream references

- QuickJS-NG: https://github.com/quickjs-ng/quickjs
- QuickJS-NG ECMAScript feature status: https://quickjs-ng.github.io/quickjs/es_features/
- rquickjs documentation: https://docs.rs/rquickjs/latest/rquickjs/
- rquickjs source and Android-target binding notes: https://github.com/DelSkayn/rquickjs
- Boa documentation: https://boajs.dev/docs/intro
- Boa source and conformance status: https://github.com/boa-dev/boa
- ECMAScript Test262: https://github.com/tc39/test262
