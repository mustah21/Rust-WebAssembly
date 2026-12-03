# Assignment 1 – Fundamental WASM

Your first hands-on experience with WebAssembly. You'll write Rust code, compile it to WASM using `wasm-pack`, and integrate it into a browser-based application. This assignment validates your development environment setup and demonstrates the fundamental workflow for Rust-to-WASM compilation.

## Learning Outcomes

By completing this assignment, you will:

- Understand the Rust → WASM compilation pipeline using `wasm-pack`
- Export Rust functions as callable JavaScript APIs using `#[wasm_bindgen]`
- Build a working HTML/JavaScript interface that consumes WASM modules
- Write testable Rust code with comprehensive coverage
- Follow Rust community standards for code quality and style

## Requirements

### Functional

- Implement at least **2 public functions** annotated with `#[wasm_bindgen]` in `src/lib.rs`
- Each function must be callable from JavaScript with proper parameter and return type handling

### Code Quality

- **Formatting**: Code must pass `cargo fmt --check` without modifications
- **Linting**: Code must pass `cargo clippy -- -D warnings` with no warnings
- **Testing**: All exported functions must have unit tests achieving **100% code coverage** (verified via `cargo tarpaulin`)
- **Build**: Must successfully build with `wasm-pack build --release --target web`

## Automated Evaluation

Your submission is graded by GitHub Actions across **10 points**:

| Criterion               | Points | Condition                                                                                    |
| ----------------------- | ------ | -------------------------------------------------------------------------------------------- |
| **Exported Functions**  | 1      | At least 2 functions detected in compiled WASM module                                        |
| **Code Formatting**     | 1      | `cargo fmt --check` passes without changes                                                   |
| **Linting**             | 1      | `cargo clippy -- -D warnings` produces no warnings or errors                                 |
| **Build Success**       | 2      | `wasm-pack build --release --target web` completes with "Your wasm pkg is ready to publish"  |
| **Unit Test Coverage**  | 2      | `cargo tarpaulin` reports 100% coverage                                                      |
| **Browser Integration** | 3      | Playwright tests confirm WASM functions execute correctly in the browser and display results |
| **TOTAL**               | **10** |                                                                                              |

## Implementation Checklist

- [ ] Create 2+ public functions with `#[wasm_bindgen]` attribute
- [ ] Write unit tests for each function (all branches covered)
- [ ] Run `cargo tarpaulin` locally and verify 100% coverage
- [ ] Run `cargo fmt` and `cargo clippy` with no errors
- [ ] Create `index.html` with form inputs that call your WASM functions
- [X] Display results clearly on the page (not just in console)
- [ ] Test locally with `wasm-pack build --release --target web`
- [ ] Serve locally with `python -m http.server` and verify functionality
- [ ] Commit and push to GitHub
