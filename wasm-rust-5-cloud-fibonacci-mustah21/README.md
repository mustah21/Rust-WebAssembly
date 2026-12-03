# Assignment - Cloud Function Fibonacci Calculator with WASI Support

This is a cloud function that calculates Fibonacci sequence numbers, designed to be deployed to cloud services using WebAssembly (WASM) with WASI runtime. This assignment teaches about WASI versions and cross-runtime compatibility.

⚠️ **Do not modify files in the `.github/` folder. This will result in 0 points.**

**Key Resources:**

- [Cloudflare Workers Docs](https://developers.cloudflare.com/workers/)
- [Google Cloud Run Docs](https://cloud.google.com/run/docs)
- [Node.js WASI API](https://nodejs.org/api/wasi.html)
- [WASI Official](https://wasi.dev/)
- [Wasmtime Runtime](https://wasmtime.dev/)
- [WebAssembly Component Model](https://component-model.bytecodealliance.org/)

## API Specification

### Endpoint

- **Method**: POST
- **Content-Type**: application/json

### Request and Response Format

**Request:**

```json
{ "count": 10 }
```

**Success Response (HTTP 200):**

```json
{ "result": 55 }
```

**Error Response (HTTP 500):**

```json
{ "error": "Error message description" }
```

Parameter count must be between 1 and 100.

## Files

- src/lib.rs: Fibonacci logic and request processing
- src/main.rs: WASI entry point, minimal code here
- Cargo.toml: Package configuration
- .cargo/config.toml: Target configuration

## Automated Grading (GitHub Classroom)

| Test Name           | Command/Check                 | Points | Description                                         |
| ------------------- | ----------------------------- | ------ | --------------------------------------------------- |
| Code formatting     | `cargo fmt -- --check`        | 1      | Code follows Rust formatting standards              |
| Linting             | `cargo clippy -- -D warnings` | 1      | No Clippy warnings                                  |
| Unit test coverage  | `cargo tarpaulin`             | 2      | 100% code coverage (excluding main)                 |
| Documentation tests | `cargo test --doc`            | 2      | All doc tests pass and there are atleast 11 of them |
| Build WASM for WASI | `cargo build --release`       | 1      | Successful WASM build for WASI                      |
| Wasmtime tests      | `node test-wasmtime.mjs`      | 2      | Fibonacci calculation tests with wasmtime           |
| Node.js tests       | `node test-node.mjs`          | 1      | WASM binary load validation                         |
| **Total**           |                               | **10** | Maximum score                                       |
